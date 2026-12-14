use crate::lockfile::locked_package;
use crate::{
    fs,
    lockfile::OptState,
    tree::{EntryType, InstallTree, Tree},
};
use std::path::{Path, PathBuf};

/// A custom layout for installed packages, applied in addition to the standard tree layout.
pub trait CustomRockLayout: std::fmt::Debug + Send + Sync {
    /// Arrange the package's files where external tools expect them.
    fn apply_layout(
        &self,
        tree: &Tree,
        package: &locked_package::Spec,
        entry_type: EntryType,
    ) -> fs::Result<()>;

    /// Remove the files arranged by [`Self::apply_layout`].
    fn remove_layout(
        &self,
        tree: &Tree,
        package: &locked_package::Spec,
        entry_type: EntryType,
    ) -> fs::Result<()>;
}

/// A [`CustomRockLayout`] for Neovim plugins. Packages are exposed under `<tree>/site/pack/lux/{start,opt}/<package>`
#[derive(Clone, Debug, Default)]
pub struct NvimLayout;

impl NvimLayout {
    fn target_for(tree: &Tree, package: &locked_package::Spec) -> PathBuf {
        let subdir = match package.opt() {
            OptState::Required => "start",
            OptState::Optional => "opt",
        };
        tree.root()
            .join("site/pack/lux")
            .join(subdir)
            .join(package.name().to_string())
    }

    fn link_entry(source: &Path, target: &Path) -> fs::Result<()> {
        if source.is_dir() {
            fs::sync::link_dir(source, target)
        } else {
            fs::sync::link_file(source, target)
        }
    }

    fn link_after_dir(source: &Path, target: &Path) -> fs::Result<()> {
        let entries = fs::sync::read_dir(source)?
            .filter(|entry| {
                entry
                    .as_ref()
                    .map(|entry| entry.file_name().to_string_lossy() != "plugin")
                    .unwrap_or_default()
            })
            .collect::<Result<Vec<_>, _>>()?;

        if !entries.is_empty() {
            fs::sync::create_dir_all(target)?;
        }

        entries
            .iter()
            .try_for_each(|entry| Self::link_entry(&entry.path(), &target.join(entry.file_name())))
    }

    // Because there can be multiple transitive dependencies, directories like `plugin/` and
    // `after/plugin/` must be ignored - the rest of the plugin's files are fine though.
    fn link_dependency_entry(source: &Path, target: &Path) -> fs::Result<()> {
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();

        match name {
            "plugin" => Ok(()),
            "after" if source.is_dir() => Self::link_after_dir(source, target),
            _ => Self::link_entry(source, target),
        }
    }

    fn link_etc(etc: &Path, custom_dir: &Path, entry_type: EntryType) -> fs::Result<()> {
        if !etc.is_dir() {
            return Ok(());
        }

        fs::sync::read_dir(etc)?.try_for_each(|entry| {
            let entry = entry?;
            let target = custom_dir.join(entry.file_name());
            match entry_type {
                EntryType::Entrypoint => Self::link_entry(&entry.path(), &target),
                EntryType::DependencyOnly => Self::link_dependency_entry(&entry.path(), &target),
            }
        })
    }
}

impl CustomRockLayout for NvimLayout {
    fn apply_layout(
        &self,
        tree: &Tree,
        package: &locked_package::Spec,
        entry_type: EntryType,
    ) -> fs::Result<()> {
        let custom_dir = Self::target_for(tree, package);
        fs::sync::create_dir_all(&custom_dir)?;

        let layout = tree.layout_for(package);
        fs::sync::link_dir(&layout.src, custom_dir.join("lua"))?;
        fs::sync::link_dir(&layout.lib, custom_dir.join("lib"))?;

        Self::link_etc(&layout.etc, &custom_dir, entry_type)?;

        Ok(())
    }

    fn remove_layout(
        &self,
        tree: &Tree,
        package: &locked_package::Spec,
        _entry_type: EntryType,
    ) -> fs::Result<()> {
        let target = Self::target_for(tree, package);
        if target.is_dir() {
            // SAFETY: does not follow symlinks, only removes them
            fs::sync::remove_dir_all(target)?;
        }
        Ok(())
    }
}

/// A [`CustomRockLayout`] for [Rojo](https://rojo.space/).
/// Packages are copied into a `Packages` directory at the workspace root
/// so `rojo serve` can pick them up.
#[derive(Clone, Debug, Default)]
pub struct RojoLayout;

impl RojoLayout {
    fn packages_dir(tree: &Tree) -> PathBuf {
        let root = tree.root();
        root.parent()
            .and_then(Path::parent)
            .unwrap_or_else(|| unreachable!("tree root is two levels below the workspace root"))
            .join("Packages")
    }

    fn index_dir(tree: &Tree, package: &locked_package::Spec) -> PathBuf {
        Self::packages_dir(tree).join(format!(
            "_Index/{}@{}",
            package.name(),
            package.version().to_version_string()
        ))
    }

    fn content_dir(tree: &Tree, package: &locked_package::Spec) -> PathBuf {
        Self::index_dir(tree, package).join(package.name().to_string())
    }

    fn stub_path(tree: &Tree, package: &locked_package::Spec) -> PathBuf {
        Self::packages_dir(tree).join(format!("{}.lua", package.name()))
    }
}

impl CustomRockLayout for RojoLayout {
    fn apply_layout(
        &self,
        tree: &Tree,
        package: &locked_package::Spec,
        _entry_type: EntryType,
    ) -> fs::Result<()> {
        if !tree.version().is_luau() {
            return Ok(());
        }

        // NOTE: Rojo does not follow symlinks (https://github.com/rojo-rbx/rojo/issues/392),
        // so we hard link the package sources.
        let layout = tree.layout_for(package);
        let content_dir = Self::content_dir(tree, package);
        if content_dir.is_dir() {
            fs::sync::remove_dir_all(&content_dir)?;
        }
        fs::sync::link_dir_all(&layout.src, &content_dir)?;

        let name = package.name().to_string();
        let has_init = ["init.luau", "init.lua"]
            .iter()
            .map(|file| content_dir.join(file))
            .any(|path| path.is_file());
        if !has_init {
            let entrypoint = ["luau", "lua"].iter().find_map(|ext| {
                let path = content_dir.join(format!("{name}.{ext}"));
                path.is_file().then_some((*ext, path))
            });
            match entrypoint {
                Some((ext, entrypoint)) => {
                    fs::sync::hard_link(&entrypoint, content_dir.join(format!("init.{ext}")))?;
                }
                None => {
                    return Err(fs::Error::Other(format!(
                        "no `init.luau`, `init.lua`, `{name}.luau`, or `{name}.lua` entrypoint found in `{}`",
                        layout.src.display()
                    )));
                }
            }
        }

        let stub = Self::stub_path(tree, package);
        if let Some(parent) = stub.parent() {
            fs::sync::create_dir_all(parent)?;
        }
        fs::sync::write(
            &stub,
            format!(
                "return require(script.Parent._Index[\"{name}@{version}\"][\"{name}\"])\n",
                name = package.name(),
                version = package.version().to_version_string(),
            ),
        )?;

        Ok(())
    }

    fn remove_layout(
        &self,
        tree: &Tree,
        package: &locked_package::Spec,
        _entry_type: EntryType,
    ) -> fs::Result<()> {
        if !tree.version().is_luau() {
            return Ok(());
        }

        let index_dir = Self::index_dir(tree, package);
        if index_dir.is_dir() {
            fs::sync::remove_dir_all(&index_dir)?;
        }

        let stub = Self::stub_path(tree, package);
        if stub.is_file() {
            fs::sync::remove_file(&stub)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::package;
    use crate::remote;
    use assert_fs::prelude::PathCopy;
    use std::path::PathBuf;

    use crate::{
        config,
        lockfile::{self, locked_package, LockedPackage},
        lua,
        tree::{EntryType, InstallTree, NvimLayout, RojoLayout},
    };

    fn mock_hashes() -> locked_package::Hashes {
        locked_package::Hashes {
            rockspec: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
            source: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
        }
    }

    fn sample_tree() -> (assert_fs::TempDir, PathBuf, crate::tree::Tree) {
        let tree_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/sample-tree");
        let temp = assert_fs::TempDir::new().unwrap();
        temp.copy_from(&tree_path, &["**"]).unwrap();
        let tree_path = temp.to_path_buf();
        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(tree_path.clone()))
            .entrypoint_layout(NvimLayout)
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Lua51).unwrap();
        (temp, tree_path, tree)
    }

    fn sample_package() -> LockedPackage {
        LockedPackage::from(
            &package::Spec::parse("neorg".into(), "8.0.0-1".into()).unwrap(),
            lockfile::Constraint::Unconstrained,
            remote::package::Source::Test,
            None,
            mock_hashes(),
        )
    }

    #[test]
    fn nvim_layout_creates_symlinks_for_entrypoints() {
        let (_temp, tree_path, tree) = sample_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        tree.finalize(&package, EntryType::Entrypoint).unwrap();

        let custom_dir = tree_path
            .join("5.1/site/pack/lux/start")
            .join(package.name().to_string());
        assert!(custom_dir.join("lua").symlink_metadata().is_ok());
        assert!(custom_dir.join("lib").symlink_metadata().is_ok());
        assert!(custom_dir.join("conf").symlink_metadata().is_err());
        assert!(custom_dir.join("doc").symlink_metadata().is_err());
    }

    #[test]
    fn nvim_layout_links_etc_entries_after_finalize() {
        let (_temp, tree_path, tree) = sample_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();

        let etc = tree.layout_for(&package.spec).etc;
        std::fs::create_dir_all(etc.join("plugin")).unwrap();
        std::fs::write(etc.join("plugin/foo.vim"), "lua _G.foo = 1\n").unwrap();

        tree.finalize(&package, EntryType::Entrypoint).unwrap();

        let custom_dir = tree_path
            .join("5.1/site/pack/lux/start")
            .join(package.name().to_string());
        assert!(custom_dir.join("plugin").symlink_metadata().is_ok());
    }

    #[test]
    fn nvim_layout_links_dependencies_without_startup_scripts() {
        let (_temp, tree_path, tree) = sample_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();

        let etc = tree.layout_for(&package.spec).etc;
        std::fs::create_dir_all(etc.join("plugin")).unwrap();
        std::fs::write(etc.join("plugin/foo.vim"), "lua _G.foo = 1\n").unwrap();
        std::fs::create_dir_all(etc.join("ftplugin")).unwrap();
        std::fs::write(etc.join("ftplugin/foo.lua"), "vim.b.foo = 1\n").unwrap();
        std::fs::create_dir_all(etc.join("after/plugin")).unwrap();
        std::fs::write(etc.join("after/plugin/foo.lua"), "vim.g.foo = 1\n").unwrap();
        std::fs::create_dir_all(etc.join("after/ftplugin")).unwrap();
        std::fs::write(etc.join("after/ftplugin/foo.lua"), "vim.b.foo = 1\n").unwrap();

        tree.finalize(&package, EntryType::DependencyOnly).unwrap();

        let custom_dir = tree_path
            .join("5.1/site/pack/lux/start")
            .join(package.name().to_string());
        assert!(custom_dir.join("lua").symlink_metadata().is_ok());
        assert!(custom_dir.join("lib").symlink_metadata().is_ok());
        assert!(custom_dir.join("ftplugin").symlink_metadata().is_ok());
        assert!(custom_dir.join("plugin").symlink_metadata().is_err());
        assert!(custom_dir.join("after/ftplugin").symlink_metadata().is_ok());
        assert!(custom_dir.join("after/plugin").symlink_metadata().is_err());
    }

    #[test]
    fn nvim_layout_removes_symlinks() {
        let (_temp, tree_path, tree) = sample_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        tree.finalize(&package, EntryType::Entrypoint).unwrap();
        let custom_dir = tree_path
            .join("5.1/site/pack/lux/start")
            .join(package.name().to_string());
        assert!(custom_dir.exists());

        tree.cleanup(&package, EntryType::Entrypoint).unwrap();
        assert!(!custom_dir.exists());
    }

    fn luau_tree() -> (assert_fs::TempDir, crate::tree::Tree) {
        let temp = assert_fs::TempDir::new().unwrap();
        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(temp.path().join(".lux")))
            .entrypoint_layout(RojoLayout)
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Luau).unwrap();
        (temp, tree)
    }

    #[test]
    fn rojo_layout_renames_entrypoint_and_writes_stub() {
        let (temp, tree) = luau_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        let src = tree.layout_for(&package.spec).src;
        std::fs::write(src.join("neorg.luau"), "return {}\n").unwrap();

        tree.finalize(&package, EntryType::Entrypoint).unwrap();

        let packages = temp.path().join("Packages");
        let content = packages.join("_Index/neorg@8.0.0/neorg");
        assert!(content.join("init.luau").is_file());
        assert!(content.join("neorg.luau").is_file());
        assert_eq!(
            std::fs::read_to_string(packages.join("neorg.lua")).unwrap(),
            "return require(script.Parent._Index[\"neorg@8.0.0\"][\"neorg\"])\n"
        );
    }

    #[test]
    fn rojo_layout_handles_lua_entrypoint() {
        let (temp, tree) = luau_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        let src = tree.layout_for(&package.spec).src;
        std::fs::write(src.join("neorg.lua"), "return {}\n").unwrap();

        tree.finalize(&package, EntryType::Entrypoint).unwrap();

        let content = temp.path().join("Packages/_Index/neorg@8.0.0/neorg");
        assert!(content.join("init.lua").is_file());
        assert!(content.join("neorg.lua").is_file());
    }

    #[test]
    fn rojo_layout_applies_to_dependencies() {
        let (temp, tree) = luau_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        let src = tree.layout_for(&package.spec).src;
        std::fs::write(src.join("init.luau"), "return {}\n").unwrap();

        tree.finalize(&package, EntryType::DependencyOnly).unwrap();

        assert!(temp
            .path()
            .join("Packages/_Index/neorg@8.0.0/neorg/init.luau")
            .is_file());
    }

    #[test]
    fn rojo_layout_skips_non_luau() {
        let temp = assert_fs::TempDir::new().unwrap();
        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(temp.path().join(".lux")))
            .entrypoint_layout(RojoLayout)
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Lua51).unwrap();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        tree.finalize(&package, EntryType::Entrypoint).unwrap();

        assert!(!temp.path().join("Packages").exists());
    }

    #[test]
    fn rojo_layout_removes_artifacts() {
        let (temp, tree) = luau_tree();
        let package = sample_package();

        tree.prepare(&package.spec).unwrap();
        let src = tree.layout_for(&package.spec).src;
        std::fs::write(src.join("init.luau"), "return {}\n").unwrap();
        tree.finalize(&package, EntryType::Entrypoint).unwrap();

        let packages = temp.path().join("Packages");
        assert!(packages.join("neorg.lua").is_file());

        tree.cleanup(&package, EntryType::Entrypoint).unwrap();
        assert!(!packages.join("neorg.lua").exists());
        assert!(!packages.join("_Index/neorg@8.0.0").exists());
    }
}
