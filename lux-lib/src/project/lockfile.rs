use crate::lockfile::locked_package;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, ErrorKind, Write},
    marker::PhantomData,
    ops::{Deref, DerefMut},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{
    fs,
    lockfile::{
        load_lockfile, Error, LockedPackage, LockedPackageLockType, LockfilePermissions,
        PackageLock, PackageSyncSpec, ReadOnly, ReadWrite, SyncStrategy, LOCKFILE_VERSION_STR,
    },
    rockspec::lua_dependency,
};

pub(crate) mod platform;

/// A lockfile for a Lua project
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lockfile<P: LockfilePermissions> {
    #[serde(skip)]
    filepath: PathBuf,
    #[serde(skip)]
    _marker: PhantomData<P>,
    version: String,
    #[serde(default, skip_serializing_if = "PackageLock::is_empty")]
    dependencies: PackageLock,
    #[serde(default, skip_serializing_if = "PackageLock::is_empty")]
    test_dependencies: PackageLock,
    #[serde(default, skip_serializing_if = "PackageLock::is_empty")]
    build_dependencies: PackageLock,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    platforms: Option<platform::Map>,
}

impl<P: LockfilePermissions> Lockfile<P> {
    pub(crate) fn rocks(
        &self,
        deps: &LockedPackageLockType,
    ) -> &BTreeMap<locked_package::ID, LockedPackage> {
        self.local_pkg_lock(deps).rocks()
    }

    pub(crate) fn get(
        &self,
        id: &locked_package::ID,
        deps: &LockedPackageLockType,
    ) -> Option<&LockedPackage> {
        self.local_pkg_lock(deps).get(id)
    }

    pub(crate) fn is_entrypoint(
        &self,
        package: &locked_package::ID,
        deps: &LockedPackageLockType,
    ) -> bool {
        self.local_pkg_lock(deps).is_entrypoint(package)
    }

    pub(crate) fn package_sync_spec(
        &self,
        packages: &[lua_dependency::Spec],
        deps: &LockedPackageLockType,
        strategy: &SyncStrategy<'_>,
    ) -> PackageSyncSpec {
        self.local_pkg_lock(deps)
            .package_sync_spec(packages, strategy)
    }

    fn flush(&self) -> io::Result<()> {
        let content = serde_json::to_string_pretty(&self)?;

        fs::sync::write_atomic(&self.filepath, content).map_err(io::Error::other)?;

        Ok(())
    }
}

impl Lockfile<ReadOnly> {
    /// Create a new `project::Lockfile`, writing an empty file if none exists.
    #[tracing::instrument(level = "trace")]
    pub fn new(filepath: PathBuf) -> Result<Lockfile<ReadOnly>, Error> {
        // Ensure that the lockfile exists
        match File::options().create_new(true).write(true).open(&filepath) {
            Ok(mut file) => {
                let empty_lockfile: Lockfile<ReadOnly> = Lockfile {
                    filepath: filepath.clone(),
                    _marker: PhantomData,
                    version: LOCKFILE_VERSION_STR.into(),
                    dependencies: PackageLock::default(),
                    test_dependencies: PackageLock::default(),
                    build_dependencies: PackageLock::default(),
                    platforms: None,
                };
                let json_str = serde_json::to_string(&empty_lockfile).map_err(Error::WriteJson)?;
                write!(file, "{json_str}").map_err(|source| fs::Error::Write {
                    path: filepath.to_path_buf(),
                    source,
                })?;
            }
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {}
            Err(source) => {
                return Err(Error::Fs(fs::Error::FileOpen {
                    path: filepath.to_path_buf(),
                    source,
                }));
            }
        }

        Self::load(filepath)
    }

    /// Load a `project::Lockfile`, failing if none exists.
    #[tracing::instrument(level = "trace")]
    pub fn load(filepath: PathBuf) -> Result<Lockfile<ReadOnly>, Error> {
        let content = fs::sync::read_to_string(&filepath)?;
        let mut lockfile: Lockfile<ReadOnly> = load_lockfile(
            &content,
            &filepath,
            "this lockfile was created by an incompatible version of Lux.
remove the `lux.lock` and run `lx sync` to regenerate it.",
        )?;

        lockfile.filepath = filepath;
        if let Some(map) = &mut lockfile.platforms {
            map.0.retain(|_, sections| !sections.is_empty());
            if map.0.is_empty() {
                lockfile.platforms = None;
            }
        }

        Ok(lockfile)
    }

    /// Creates a temporary, writeable project lockfile which can never flush.
    fn into_temporary(self) -> Lockfile<ReadWrite> {
        Lockfile::<ReadWrite> {
            _marker: PhantomData,
            filepath: self.filepath,
            version: self.version,
            dependencies: self.dependencies,
            test_dependencies: self.test_dependencies,
            build_dependencies: self.build_dependencies,
            platforms: self.platforms,
        }
    }

    /// Creates a project lockfile guard, flushing the lockfile automatically
    /// once the guard goes out of scope.
    pub fn write_guard(self) -> Guard {
        Guard(self.into_temporary())
    }
}

impl Lockfile<ReadWrite> {
    pub(crate) fn remove(&mut self, target: &LockedPackage, deps: &LockedPackageLockType) {
        let mut lock = self.local_pkg_lock(deps).clone();
        lock.remove(target);
        self.write_active_section(deps, lock);
    }

    pub(crate) fn sync(&mut self, lock: &PackageLock, deps: &LockedPackageLockType) {
        self.write_active_section(deps, lock.clone());
    }

    pub(crate) fn merge(&mut self, lock: &PackageLock, deps: &LockedPackageLockType) {
        let mut active = self.local_pkg_lock(deps).clone();
        active.merge(lock);
        self.write_active_section(deps, active);
    }
}

pub struct Guard(Lockfile<ReadWrite>);

impl Serialize for Guard {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Guard {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Guard(Lockfile::<ReadWrite>::deserialize(deserializer)?))
    }
}

impl Deref for Guard {
    type Target = Lockfile<ReadWrite>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Guard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn migrate_v1_workspace_lockfile() {
        let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/lockfile-v1/workspace.lock");

        let temp = assert_fs::TempDir::new().unwrap();
        let lockfile_path = temp.path().join("lux.lock");
        std::fs::copy(&sample, &lockfile_path).unwrap();

        let lockfile = Lockfile::load(lockfile_path.clone()).unwrap();

        let on_disk: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&lockfile_path).unwrap()).unwrap();
        assert_eq!(on_disk["version"], "1.0.0");
        assert!(on_disk["dependencies"]["entrypoints"].is_array());

        assert_eq!(lockfile.version, "2.0.0");
        assert_eq!(lockfile.dependencies.entrypoints.len(), 3);
    }
}
