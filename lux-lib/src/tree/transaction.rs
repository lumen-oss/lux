use std::path::{Path, PathBuf};

use crate::fs;

const BACKUP_SUFFIX: &str = ".tx";
const COMMITTED_SUFFIX: &str = ".tx-ok";

/// A transaction guard for a tree directory.
///
/// The tree is snapshotted by renaming it aside and recreating it with hard
/// links.
pub struct Transaction {
    live: PathBuf,
    backup: Option<PathBuf>,
    committed: bool,
}

impl Transaction {
    pub(crate) fn noop() -> Self {
        Self {
            live: PathBuf::new(),
            backup: None,
            committed: true,
        }
    }

    pub(crate) fn begin(live: impl AsRef<Path>) -> Result<Self, super::Error> {
        let live = live.as_ref().to_path_buf();
        let backup = sibling(&live, BACKUP_SUFFIX);
        let done = sibling(&live, COMMITTED_SUFFIX);

        // A leftover `.tx-ok` means a previous transaction committed but
        // crashed before removing its backup
        fs::sync::remove_tree(&done)?;

        // A leftover `.tx` means a previous transaction did not commit
        if backup.exists() {
            fs::sync::remove_tree(&live)?;
            fs::sync::rename(&backup, &live)?;
        }

        if !live.is_dir() {
            fs::sync::create_dir_all(&live)?;
            return Ok(Self {
                live,
                backup: None,
                committed: false,
            });
        }

        fs::sync::rename(&live, &backup)?;
        if let Err(err) = clone_tree(&backup, &live) {
            let _ = fs::sync::remove_tree(&live);
            let _ = fs::sync::rename(&backup, &live);
            return Err(err);
        }

        Ok(Self {
            live,
            backup: Some(backup),
            committed: false,
        })
    }

    pub(crate) fn commit(mut self) -> Result<(), super::Error> {
        let Some(backup) = self.backup.as_ref() else {
            self.committed = true;
            return Ok(());
        };

        let done = sibling(&self.live, COMMITTED_SUFFIX);
        fs::sync::rename(backup, &done)?;
        self.committed = true;
        self.backup = None;

        if let Err(err) = fs::sync::remove_tree(&done) {
            tracing::warn!(
                path = %done.display(),
                error = %err,
                "failed to remove transaction backup"
            );
        }

        Ok(())
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if self.committed {
            return;
        }

        if let Err(err) = fs::sync::remove_tree(&self.live) {
            tracing::error!(
                path = %self.live.display(),
                error = %err,
                "failed to remove partially installed tree"
            );
            return;
        }

        if let Some(backup) = &self.backup {
            if let Err(err) = fs::sync::rename(backup, &self.live) {
                tracing::error!(
                    from = %backup.display(),
                    to = %self.live.display(),
                    error = %err,
                    "failed to restore tree backup"
                );
            }
        }
    }
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut file_name = path.file_name().unwrap_or_default().to_os_string();
    file_name.push(suffix);
    path.with_file_name(file_name)
}

fn clone_tree(src: &Path, dst: &Path) -> Result<(), super::Error> {
    fs::sync::create_dir_all(dst)?;

    for entry in fs::sync::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());

        if from.is_symlink() {
            let target = fs::sync::read_link(&from)?;
            let is_dir = from.is_dir();
            let linked = if is_dir {
                fs::sync::symlink_dir(&target, &to)
            } else {
                fs::sync::symlink_file(&target, &to)
            };

            if linked.is_err() {
                if is_dir {
                    // Symlink creation may require privileges on Windows.
                    clone_tree(&from, &to)?;
                } else if fs::sync::hard_link(&from, &to).is_err() {
                    fs::sync::copy(&from, &to)?;
                }
            }
        } else if from.is_dir() {
            clone_tree(&from, &to)?;
        } else if fs::sync::hard_link(&from, &to).is_err() {
            fs::sync::copy(&from, &to)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use assert_fs::prelude::*;

    use super::*;

    fn tree(root: &assert_fs::fixture::ChildPath) {
        root.create_dir_all().unwrap();
        root.child("lux.lock").write_str("original").unwrap();
        root.child("rock")
            .child("lib")
            .child("rock.lua")
            .write_str("original")
            .unwrap();
    }

    #[test]
    fn drop_restores_tree() {
        let temp = assert_fs::TempDir::new().unwrap();
        let live = temp.child("5.1");
        tree(&live);

        {
            let _transaction = Transaction::begin(live.path()).unwrap();
            std::fs::remove_file(live.child("lux.lock").path()).unwrap();
            std::fs::remove_dir_all(live.child("rock").child("lib").path()).unwrap();
        }

        assert_eq!(
            std::fs::read_to_string(live.child("lux.lock").path()).unwrap(),
            "original"
        );
        assert_eq!(
            std::fs::read_to_string(live.child("rock").child("lib").child("rock.lua").path())
                .unwrap(),
            "original"
        );
    }

    #[test]
    fn commit_keeps_changes() {
        let temp = assert_fs::TempDir::new().unwrap();
        let live = temp.child("5.1");
        tree(&live);

        let transaction = Transaction::begin(live.path()).unwrap();
        live.child("lux.lock").write_str("changed").unwrap();
        transaction.commit().unwrap();

        assert_eq!(
            std::fs::read_to_string(live.child("lux.lock").path()).unwrap(),
            "changed"
        );
        assert!(!sibling(live.path(), BACKUP_SUFFIX).exists());
        assert!(!sibling(live.path(), COMMITTED_SUFFIX).exists());
    }

    #[test]
    fn begin_recovers_interrupted_transaction() {
        let temp = assert_fs::TempDir::new().unwrap();
        let live = temp.child("5.1");
        tree(&live);

        let backup = sibling(live.path(), BACKUP_SUFFIX);
        std::fs::rename(live.path(), &backup).unwrap();
        live.create_dir_all().unwrap();
        live.child("lux.lock").write_str("partial").unwrap();

        let transaction = Transaction::begin(live.path()).unwrap();
        assert_eq!(
            std::fs::read_to_string(live.child("lux.lock").path()).unwrap(),
            "original"
        );
        transaction.commit().unwrap();

        assert_eq!(
            std::fs::read_to_string(live.child("lux.lock").path()).unwrap(),
            "original"
        );
    }

    #[test]
    fn rollback_removes_read_only_files() {
        let temp = assert_fs::TempDir::new().unwrap();
        let live = temp.child("5.1");
        tree(&live);

        let file = live.child("rock").child("lib").child("rock.lua");
        let mut permissions = std::fs::metadata(file.path()).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(file.path(), permissions).unwrap();

        drop(Transaction::begin(live.path()).unwrap());

        assert_eq!(std::fs::read_to_string(file.path()).unwrap(), "original");
    }
}
