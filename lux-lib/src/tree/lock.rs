use std::{
    fs::{File, OpenOptions, TryLockError},
    io,
    path::{Path, PathBuf},
};

use super::Error;

#[derive(Debug)]
pub struct TreeLock {
    _file: File,
}

impl TreeLock {
    pub(crate) fn acquire(root: &Path, no_progress: bool) -> Result<Self, Error> {
        let lock_path = lock_path(root)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&lock_path)
            .map_err(|source| Error::Lock {
                path: lock_path.clone(),
                source,
            })?;

        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                if !no_progress {
                    tracing::warn!("waiting for tree lock at '{}'", lock_path.display());
                }

                file.lock().map_err(|source| Error::Lock {
                    path: lock_path,
                    source,
                })?;
            }
            Err(TryLockError::Error(source)) => {
                return Err(Error::Lock {
                    path: lock_path,
                    source,
                });
            }
        }

        Ok(Self { _file: file })
    }
}

fn lock_path(root: &Path) -> Result<PathBuf, Error> {
    let file_name = root.file_name().ok_or_else(|| Error::Lock {
        path: root.to_path_buf(),
        source: io::Error::new(io::ErrorKind::InvalidInput, "tree root has no file name"),
    })?;

    Ok(root.with_file_name(format!("{}.lock", file_name.to_string_lossy())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_is_exclusive() {
        let temp = assert_fs::TempDir::new().unwrap();
        let root = temp.path().join("tree");
        std::fs::create_dir_all(&root).unwrap();

        let lock = TreeLock::acquire(&root, true).unwrap();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(lock_path(&root).unwrap())
            .unwrap();

        assert!(matches!(file.try_lock(), Err(TryLockError::WouldBlock)));

        drop(lock);

        assert!(file.try_lock().is_ok());
    }

    #[test]
    fn root_without_a_file_name_is_rejected() {
        assert!(matches!(lock_path(Path::new("")), Err(Error::Lock { .. })));
    }
}
