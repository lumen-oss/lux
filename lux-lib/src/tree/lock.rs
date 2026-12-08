use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, Weak},
};

use super::Error;

static LOCKS: OnceLock<Mutex<HashMap<PathBuf, Weak<LockInner>>>> = OnceLock::new();

/// An exclusive, advisory lock on a tree.
///
/// The lock is held until the last [`TreeLock`] for the same tree is dropped.
/// Acquiring the lock again in the same process is reentrant.
#[derive(Debug, Clone)]
pub struct TreeLock {
    _inner: Arc<LockInner>,
}

#[derive(Debug)]
struct LockInner {
    _file: File,
}

impl TreeLock {
    pub(crate) fn acquire(root: &Path) -> Result<Self, Error> {
        let lock_path = lock_path(root)?;
        let locks = LOCKS.get_or_init(|| Mutex::new(HashMap::new()));
        let mut locks = locks.lock().unwrap_or_else(|poison| poison.into_inner());

        if let Some(inner) = locks.get(&lock_path).and_then(Weak::upgrade) {
            return Ok(Self { _inner: inner });
        }
        locks.remove(&lock_path);

        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(&lock_path)
            .map_err(|source| Error::Lock {
                path: lock_path.clone(),
                source,
            })?;
        file.lock().map_err(|source| Error::Lock {
            path: lock_path.clone(),
            source,
        })?;

        let inner = Arc::new(LockInner { _file: file });
        locks.insert(lock_path, Arc::downgrade(&inner));

        Ok(Self { _inner: inner })
    }
}

fn lock_path(root: &Path) -> Result<PathBuf, Error> {
    let file_name = root.file_name().ok_or_else(|| {
        Error::Other(format!(
            "cannot lock tree root '{}' without a file name",
            root.display()
        ))
    })?;

    Ok(root.with_file_name(format!("{}.lock", file_name.to_string_lossy())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_path_is_a_sibling_of_the_tree_root() {
        assert_eq!(
            lock_path(Path::new("/tmp/work/.lux")).unwrap(),
            PathBuf::from("/tmp/work/.lux.lock")
        );
    }

    #[test]
    fn same_process_acquisition_is_reentrant() {
        let temp = assert_fs::TempDir::new().unwrap();
        let root = temp.path().join("tree");
        std::fs::create_dir_all(&root).unwrap();

        let first = TreeLock::acquire(&root).unwrap();
        let second = TreeLock::acquire(&root).unwrap();

        drop(first);
        drop(second);
    }

    #[test]
    fn root_without_a_file_name_is_rejected() {
        assert!(matches!(lock_path(Path::new("")), Err(Error::Other(_))));
    }
}
