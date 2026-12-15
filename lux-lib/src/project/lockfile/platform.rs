use std::collections::HashMap;

use nonempty::NonEmpty;
use serde::{ser::SerializeMap, Deserialize, Serialize};
use strum::IntoEnumIterator;

use super::Lockfile;
use crate::{
    config::Config,
    drivers::sync::{self, gather_dependencies, DependencyKind, TargetSet},
    lockfile::{LockedPackageLockType, LockfilePermissions, PackageLock, ReadWrite},
    package::{self, db::PackageDB},
    pipeline::{emit_lockfile::LockfileHandle, resolve::lock_sections, Artifacts},
    rockspec::platform::Identifier,
    tree::{self, InstallTree},
    workspace::Workspace,
};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Sections {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dependencies: Option<PackageLock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    test_dependencies: Option<PackageLock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build_dependencies: Option<PackageLock>,
}

impl Sections {
    pub(crate) fn get(&self, deps: &LockedPackageLockType) -> Option<&PackageLock> {
        match deps {
            LockedPackageLockType::Regular => self.dependencies.as_ref(),
            LockedPackageLockType::Test => self.test_dependencies.as_ref(),
            LockedPackageLockType::Build => self.build_dependencies.as_ref(),
        }
    }

    pub(crate) fn set(&mut self, deps: &LockedPackageLockType, lock: Option<PackageLock>) {
        match deps {
            LockedPackageLockType::Regular => self.dependencies = lock,
            LockedPackageLockType::Test => self.test_dependencies = lock,
            LockedPackageLockType::Build => self.build_dependencies = lock,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.dependencies.is_none()
            && self.test_dependencies.is_none()
            && self.build_dependencies.is_none()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(transparent)]
pub(crate) struct Map(pub(crate) HashMap<Identifier, Sections>);

impl Serialize for Map {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut entries = self.0.iter().collect::<Vec<_>>();
        entries.sort_by_key(|(identifier, _)| identifier.to_string());
        let mut map = serializer.serialize_map(Some(entries.len()))?;
        for (identifier, sections) in entries {
            map.serialize_entry(identifier, sections)?;
        }
        map.end()
    }
}

impl<P: LockfilePermissions> Lockfile<P> {
    pub(crate) fn effective_lock(
        &self,
        platform: &Identifier,
        deps: &LockedPackageLockType,
    ) -> &PackageLock {
        self.platform_lock(platform, deps)
            .unwrap_or_else(|| self.base_section(deps))
    }

    pub(crate) fn platform_lock(
        &self,
        platform: &Identifier,
        deps: &LockedPackageLockType,
    ) -> Option<&PackageLock> {
        self.platforms
            .as_ref()
            .and_then(|map| map.0.get(platform))
            .and_then(|sections| sections.get(deps))
    }

    pub(crate) fn base_section(&self, deps: &LockedPackageLockType) -> &PackageLock {
        match deps {
            LockedPackageLockType::Regular => &self.dependencies,
            LockedPackageLockType::Test => &self.test_dependencies,
            LockedPackageLockType::Build => &self.build_dependencies,
        }
    }

    fn set_base_section(&mut self, deps: &LockedPackageLockType, lock: PackageLock) {
        match deps {
            LockedPackageLockType::Regular => self.dependencies = lock,
            LockedPackageLockType::Test => self.test_dependencies = lock,
            LockedPackageLockType::Build => self.build_dependencies = lock,
        }
    }

    /// Writes the platform locks for `deps`.
    ///
    /// The Unix lock is stored at top level and other target platforms are stored only when they
    /// differ from Unix. This keeps the lockfile host-independent.
    pub(crate) fn set_section_locks(
        &mut self,
        deps: &LockedPackageLockType,
        locks: HashMap<Identifier, PackageLock>,
    ) {
        let base = match locks.get(&Identifier::Unix) {
            Some(lock) => lock.clone(),
            None => PackageLock::default(),
        };
        self.set_base_section(deps, base.clone());
        for platform in Identifier::iter().filter(Identifier::is_target) {
            let lock = match locks.get(&platform) {
                Some(lock) if platform != Identifier::Unix && lock != &base => Some(lock.clone()),
                _ => None,
            };
            self.set_platform_section(&platform, deps, lock);
        }
    }

    fn set_platform_section(
        &mut self,
        platform: &Identifier,
        deps: &LockedPackageLockType,
        lock: Option<PackageLock>,
    ) {
        match lock {
            Some(lock) => {
                self.platforms
                    .get_or_insert_with(Map::default)
                    .0
                    .entry(platform.clone())
                    .or_default()
                    .set(deps, Some(lock));
            }
            None => {
                if let Some(map) = &mut self.platforms {
                    if let Some(sections) = map.0.get_mut(platform) {
                        sections.set(deps, None);
                        if sections.is_empty() {
                            map.0.remove(platform);
                        }
                    }
                }
                if self.platforms.as_ref().is_some_and(|map| map.0.is_empty()) {
                    self.platforms = None;
                }
            }
        }
    }

    pub(super) fn write_active_section(&mut self, dep: &LockedPackageLockType, lock: PackageLock) {
        let platform = Identifier::default();
        let has_override = self.platform_lock(&platform, dep).is_some();
        let base = self.base_section(dep).clone();
        if lock == base {
            self.set_platform_section(&platform, dep, None);
        } else if !has_override && base.is_empty() {
            self.set_base_section(dep, lock);
        } else {
            self.set_platform_section(&platform, dep, Some(lock));
        }
    }

    pub(crate) fn local_pkg_lock(&self, deps: &LockedPackageLockType) -> &PackageLock {
        self.effective_lock(&Identifier::default(), deps)
    }

    pub(crate) fn local_pkg_locks(&self) -> Vec<PackageLock> {
        vec![
            self.local_pkg_lock(&LockedPackageLockType::Regular).clone(),
            self.local_pkg_lock(&LockedPackageLockType::Test).clone(),
            self.local_pkg_lock(&LockedPackageLockType::Build).clone(),
        ]
    }
}

pub(crate) async fn resolve_platform_locks(
    config: &Config,
    workspace: &Workspace,
    package_db: PackageDB,
    platforms: impl Iterator<Item = Identifier>,
    members: &NonEmpty<package::Name>,
    test_members: Option<&NonEmpty<package::Name>>,
) -> Result<Artifacts<HashMap<Identifier, PackageLock>>, sync::Error> {
    let mut sections = Artifacts::default();
    for platform in platforms {
        let regular_roots =
            gather_dependencies(workspace, DependencyKind::Regular, members, &platform)?;
        let build_roots =
            gather_dependencies(workspace, DependencyKind::Build, members, &platform)?;
        let test_roots = test_members
            .map(|members| gather_dependencies(workspace, DependencyKind::Test, members, &platform))
            .transpose()?;
        let locks = lock_sections(
            config,
            &platform,
            Artifacts {
                regular: Some(regular_roots),
                build: Some(build_roots),
                test: test_roots,
            },
            package_db.clone(),
        )
        .await?;
        for (section, lock) in locks {
            if let Some(lock) = lock {
                sections
                    .get_mut(section)
                    .get_or_insert_with(HashMap::new)
                    .insert(platform.clone(), lock);
            }
        }
    }
    Ok(sections)
}

impl Lockfile<ReadWrite> {
    pub(crate) async fn write_platform_locks(
        &mut self,
        config: &Config,
        workspace: &Workspace,
        package_db: PackageDB,
        active_lockfile: &LockfileHandle,
        test_tree: &tree::Tree,
        targets: &TargetSet,
    ) -> Result<(), sync::Error> {
        let active_platform = Identifier::default();
        active_lockfile.commit(self);
        if targets.test {
            self.sync(
                test_tree.lockfile()?.local_pkg_lock(),
                &LockedPackageLockType::Test,
            );
        }
        let members = workspace.member_names()?;
        let mut locks = resolve_platform_locks(
            config,
            workspace,
            package_db,
            Identifier::iter()
                .filter(|platform| platform.is_target() && platform != &active_platform),
            &members,
            targets.test.then_some(&targets.members),
        )
        .await?;
        let active_sections = [
            (LockedPackageLockType::Regular, true),
            (LockedPackageLockType::Build, true),
            (LockedPackageLockType::Test, targets.test),
        ];
        for (section, include) in active_sections {
            if !include {
                continue;
            }
            let lock = self.local_pkg_lock(&section).clone();
            locks
                .get_mut(section)
                .get_or_insert_with(Default::default)
                .insert(active_platform.clone(), lock);
        }
        for (section, locks) in locks {
            if let Some(locks) = locks {
                self.set_section_locks(&section, locks);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        lockfile::{
            load_lockfile, locked_package::Hashes, Constraint, LockedPackage, ReadOnly,
            LOCKFILE_VERSION_STR,
        },
        package, remote,
        tree::EntryType,
    };
    use std::{
        marker::PhantomData,
        path::{Path, PathBuf},
    };

    fn hashes() -> Hashes {
        Hashes {
            rockspec: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
            source: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
        }
    }

    fn locked_pkg(name: &str, version: &str, url: &str) -> LockedPackage {
        let spec = package::Spec::parse(name.into(), version.into()).unwrap();
        LockedPackage::from(
            &spec,
            Constraint::Unconstrained,
            remote::package::Source::LuarocksRockspec(url.parse().unwrap()),
            None,
            hashes(),
        )
    }

    fn lock_of(package: LockedPackage) -> PackageLock {
        PackageLock::from_packages(std::iter::once((package, EntryType::Entrypoint)))
    }

    fn lock_for_variant(variant: u8) -> PackageLock {
        match variant {
            0 => lock_of(locked_pkg("foo", "1.0.0-1", "https://unix.example/")),
            1 => lock_of(locked_pkg("foo", "2.0.0-1", "https://windows.example/")),
            _ => lock_of(locked_pkg("foo", "3.0.0-1", "https://macosx.example/")),
        }
    }

    fn target_identifiers() -> Vec<Identifier> {
        Identifier::iter()
            .filter(Identifier::is_target)
            .collect::<Vec<_>>()
    }

    fn empty_lockfile() -> Lockfile<ReadOnly> {
        Lockfile {
            filepath: PathBuf::new(),
            _marker: PhantomData,
            version: LOCKFILE_VERSION_STR.into(),
            dependencies: PackageLock::default(),
            test_dependencies: PackageLock::default(),
            build_dependencies: PackageLock::default(),
            platforms: None,
        }
    }

    #[test]
    fn platform_locks_roundtrip_and_active_writes_preserve_others() {
        let targets = target_identifiers();
        let locks = targets
            .iter()
            .map(|platform| {
                let variant = match platform {
                    Identifier::Windows | Identifier::FreeBSD => 1,
                    Identifier::MacOSX => 2,
                    _ => 0,
                };
                (platform.clone(), lock_for_variant(variant))
            })
            .collect::<HashMap<_, _>>();
        let unix_lock = locks[&Identifier::Unix].clone();
        let mut lockfile = empty_lockfile();
        lockfile.set_section_locks(&LockedPackageLockType::Regular, locks.clone());

        assert_eq!(
            lockfile.base_section(&LockedPackageLockType::Regular),
            &unix_lock
        );
        for platform in &targets {
            assert_eq!(
                lockfile.effective_lock(platform, &LockedPackageLockType::Regular),
                &locks[platform]
            );
        }
        assert_eq!(
            lockfile.platform_lock(&Identifier::Windows, &LockedPackageLockType::Regular),
            Some(&locks[&Identifier::Windows])
        );
        assert!(lockfile
            .platform_lock(&Identifier::Linux, &LockedPackageLockType::Regular)
            .is_none());

        let json = serde_json::to_string(&lockfile).unwrap();
        let parsed = load_lockfile::<Lockfile<ReadOnly>>(&json, Path::new("lux.lock"), "").unwrap();
        assert_eq!(parsed.platforms, lockfile.platforms);
        let keys = parsed.platforms.as_ref().unwrap();
        assert_eq!(keys.0.len(), 3);

        let mut lockfile = lockfile.into_temporary();
        let active = lock_for_variant(1);
        lockfile.sync(&active, &LockedPackageLockType::Regular);
        assert_eq!(
            lockfile.base_section(&LockedPackageLockType::Regular),
            &unix_lock
        );
        assert_eq!(
            lockfile.effective_lock(&Identifier::default(), &LockedPackageLockType::Regular),
            &active
        );
        assert_eq!(
            lockfile.platform_lock(&Identifier::Windows, &LockedPackageLockType::Regular),
            Some(&locks[&Identifier::Windows])
        );

        lockfile.sync(&unix_lock, &LockedPackageLockType::Regular);
        assert_eq!(
            lockfile.effective_lock(&Identifier::default(), &LockedPackageLockType::Regular),
            &unix_lock
        );
        assert!(lockfile
            .platform_lock(&Identifier::default(), &LockedPackageLockType::Regular)
            .is_none());

        let uniform = lock_for_variant(0);
        let mut uniform_lockfile = empty_lockfile();
        uniform_lockfile.set_section_locks(
            &LockedPackageLockType::Regular,
            target_identifiers()
                .into_iter()
                .map(|platform| (platform, uniform.clone()))
                .collect(),
        );
        assert!(uniform_lockfile.platforms.is_none());
        let legacy = load_lockfile::<Lockfile<ReadOnly>>(
            &serde_json::to_string(&uniform_lockfile).unwrap(),
            Path::new("lux.lock"),
            "",
        )
        .unwrap();
        assert!(legacy.platforms.is_none());
        for platform in [Identifier::Linux, Identifier::Windows, Identifier::MacOSX] {
            assert_eq!(
                legacy.effective_lock(&platform, &LockedPackageLockType::Regular),
                &uniform
            );
            assert!(legacy
                .platform_lock(&platform, &LockedPackageLockType::Regular)
                .is_none());
        }
    }
}
