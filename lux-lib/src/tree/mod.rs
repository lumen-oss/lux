use crate::lockfile::locked_package;
use crate::package;
use crate::{
    config::Config,
    fs,
    lockfile::{self, LockedPackage, Lockfile, ReadOnly},
    lua, path,
    target::c_dylib_extension,
    variables::{GetVariableError, HasVariables},
};
use std::{
    collections::{HashMap, HashSet},
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

use itertools::Itertools;
use miette::Diagnostic;
use nonempty::NonEmpty;
use thiserror::Error;
mod dist;
mod layout;
mod list;
mod lock;
mod transaction;

pub use dist::*;
pub use layout::*;
pub use lock::*;
pub use transaction::Transaction;

const LOCKFILE_NAME: &str = "lux.lock";

/// A tree is a collection of files where installed rocks are located.
///
/// `lux` diverges from the traditional hierarchy employed by luarocks.
/// Instead, we opt for a much simpler approach:
///
/// - /rocks/<lua-version> - contains rocks
/// - /rocks/<lua-version>/<rock>/etc - documentation and supplementary files for the rock
/// - /rocks/<lua-version>/<rock>/lib - shared libraries (.so files)
/// - /rocks/<lua-version>/<rock>/src - library code for the rock
/// - /bin - binary files produced by various rocks
pub trait InstallTree {
    /// The Lua version for which to install packages.
    fn version(&self) -> &lua::Version;
    /// The root directory of the tree
    fn root(&self) -> PathBuf;
    /// Start a rollback guard for changes to this tree.
    fn transaction(&self, _config: &Config) -> Result<Transaction, Error> {
        Ok(Transaction::noop())
    }
    /// Where wrapped package binaries are installed
    fn bin(&self) -> PathBuf;
    /// Where unwrapped package binaries are installed
    fn unwrapped_bin(&self) -> PathBuf;
    /// The standard install layout for a package.
    fn layout_for(&self, package: &locked_package::Spec) -> RockLayout;
    /// Create a [`Lockfile`] for this tree.
    fn lockfile(&self) -> Result<Lockfile<ReadOnly>, Error>;
    /// Get this tree's lockfile path.
    fn lockfile_path(&self) -> PathBuf;
    /// The tree in which to install build dependencies.
    fn build_tree(&self, config: &Config) -> Result<Tree, Error>;
    /// The tree in which to install test dependencies.
    fn test_tree(&self, config: &Config) -> Result<Tree, Error>;
    /// List the packages that are installed in this tree.
    fn list(&self) -> Result<HashMap<package::Name, Vec<LockedPackage>>, Error>;
    /// Find installed rocks that match the given [`package::Req`].
    fn match_rocks(&self, req: &package::Req) -> Result<RockMatches, Error>;
    /// Create the standard directories (src, lib, etc.) for a package.
    fn prepare(&self, package: &locked_package::Spec) -> Result<(), Error>;
    /// Apply the custom layout once a package has been fully installed.
    ///
    /// For entrypoints, this creates the symlinks for the custom layout, if one is configured.
    /// Must be called after the package's files have been written to the standard layout.
    fn finalize(&self, _package: &LockedPackage, _entry_type: EntryType) -> Result<(), Error> {
        Ok(())
    }
    /// Remove the install layout directories.
    ///
    /// For entrypoints, this also applies the custom layout, if one is configured.
    fn cleanup(&self, package: &LockedPackage, entry_type: EntryType) -> Result<(), Error>;
}

/// The standard install layout for a rock.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct RockLayout {
    /// The local installation directory.
    /// Can be substituted in a rockspec's `build.build_variables` and `build.install_variables`
    /// using `$(PREFIX)`.
    pub root: PathBuf,
    /// The `etc` directory, containing resources.
    pub etc: PathBuf,
    /// The `lib` directory, containing native libraries.
    /// Can be substituted in a rockspec's `build.build_variables` and `build.install_variables`
    /// using `$(LIBDIR)`.
    pub lib: PathBuf,
    /// The `src` directory, containing Lua sources.
    /// Can be substituted in a rockspec's `build.build_variables` and `build.install_variables`
    /// using `$(LUADIR)`.
    pub src: PathBuf,
    /// The `bin` directory, containing executables.
    /// Can be substituted in a rockspec's `build.build_variables` and `build.install_variables`
    /// using `$(BINDIR)`.
    pub bin: PathBuf,
    /// The `etc/conf` directory, containing configuration files.
    /// Can be substituted in a rockspec's `build.build_variables` and `build.install_variables`
    /// using `$(CONFDIR)`.
    pub conf: PathBuf,
    /// The `etc/doc` directory, containing documentation files.
    /// Can be substituted in a rockspec's `build.build_variables` and `build.install_variables`
    /// using `$(DOCDIR)`.
    pub doc: PathBuf,
}

impl RockLayout {
    /// Create the standard install layout rooted at `root`.
    pub fn new(root: PathBuf) -> Self {
        let etc = root.join("etc");
        let lib = root.join("lib");
        let src = root.join("src");
        let bin = root.join("bin");
        let conf = etc.join("conf");
        let doc = etc.join("doc");
        Self {
            root,
            etc,
            lib,
            src,
            bin,
            conf,
            doc,
        }
    }

    /// The path to the package's stored rockspec.
    pub fn rockspec_path(&self) -> PathBuf {
        self.root.join("package.rockspec")
    }
}

/// A Lux install tree that supports multiple versions of the same dependency,
/// with packages addressed by their [`locked_package::ID`]
#[derive(Clone, Debug)]
pub struct Tree {
    /// The Lua version of the tree.
    version: lua::Version,
    /// The parent of this tree's root directory.
    root_parent: PathBuf,
    /// The root of this tree's test dependency tree.
    test_tree_dir: PathBuf,
    /// The root of this tree's build dependency tree.
    build_tree_dir: PathBuf,
    /// The custom layout to apply to entrypoint packages, if any.
    entrypoint_layout: Option<Arc<dyn CustomRockLayout>>,
}

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Fs(#[from] fs::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Lockfile(#[from] lockfile::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("failed to lock tree at '{}'", path.display())]
    Lock { path: PathBuf, source: io::Error },
}

impl HasVariables for RockLayout {
    fn get_variable(&self, var: &str) -> Result<Option<String>, GetVariableError> {
        Ok(match var {
            "PREFIX" => Some(path::quoted(&self.root)),
            "LIBDIR" => Some(path::quoted(&self.lib)),
            "LUADIR" => Some(path::quoted(&self.src)),
            "BINDIR" => Some(path::quoted(&self.bin)),
            "CONFDIR" => Some(path::quoted(&self.conf)),
            "DOCDIR" => Some(path::quoted(&self.doc)),
            _ => None,
        })
    }
}

impl Tree {
    /// NOTE: This is exposed for use by the config module.
    /// Use `Config::tree()`
    pub(crate) fn new(
        root: PathBuf,
        version: lua::Version,
        config: &Config,
    ) -> Result<Self, Error> {
        let version_dir = root.join(version.to_string());
        let test_tree_dir = version_dir.join("test_dependencies");
        let build_tree_dir = version_dir.join("build_dependencies");
        Self::new_with_paths(root, test_tree_dir, build_tree_dir, version, config)
    }

    fn new_with_paths(
        root: PathBuf,
        test_tree_dir: PathBuf,
        build_tree_dir: PathBuf,
        version: lua::Version,
        config: &Config,
    ) -> Result<Self, Error> {
        let path_with_version = root.join(version.to_string());

        // Ensure that the root and the version directory exist.
        fs::sync::create_dir_all(&path_with_version)?;

        // In case the tree is in a git repository, we tell git to ignore it.
        let gitignore_file = root.join(".gitignore");
        fs::sync::write(&gitignore_file, "*")?;

        // Ensure that the bin directory exists.
        let bin_dir = path_with_version.join("bin");
        fs::sync::create_dir_all(&bin_dir)?;

        Ok(Self {
            root_parent: root,
            version,
            test_tree_dir,
            build_tree_dir,
            entrypoint_layout: config.entrypoint_layout().cloned(),
        })
    }

    pub fn match_rocks_and<F>(&self, req: &package::Req, filter: F) -> Result<RockMatches, Error>
    where
        F: Fn(&LockedPackage) -> bool,
    {
        match self.list()?.get(req.name()) {
            Some(packages) => {
                let found_packages = packages
                    .iter()
                    .rev()
                    .filter(|package| {
                        req.version_req().matches(package.version()) && filter(package)
                    })
                    .map(|package| package.id())
                    .collect_vec();

                Ok(match NonEmpty::try_from(found_packages) {
                    Ok(found_packages) => {
                        if found_packages.len() == 1 {
                            RockMatches::Single(found_packages.last().clone())
                        } else {
                            RockMatches::Many(found_packages)
                        }
                    }
                    Err(_) => RockMatches::NotFound(req.clone()),
                })
            }
            None => Ok(RockMatches::NotFound(req.clone())),
        }
    }

    pub fn installed_modules(&self, req: &package::Req) -> Result<Vec<lua::Module>, Error> {
        let exclude = HashSet::new();
        let c_dylib_ext = c_dylib_extension();
        let mut modules = self
            .list()?
            .into_values()
            .flatten()
            .filter(|package| {
                package.name() == req.name() && req.version_req().matches(package.version())
            })
            .flat_map(|package| {
                let layout = self.layout_for(package.spec());
                lua::Module::detect(&layout.src, &["lua", "luau"], &exclude)
                    .into_iter()
                    .chain(lua::Module::detect(&layout.lib, &[c_dylib_ext], &exclude))
                    .filter_map(Result::ok)
                    .map(|(module, _)| module)
            })
            .collect::<Vec<_>>();
        modules.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        modules.dedup();
        Ok(modules)
    }

    pub fn install_dir(&self, req: &package::Req) -> Result<Option<PathBuf>, Error> {
        Ok(self
            .list()?
            .into_values()
            .flatten()
            .filter(|package| {
                package.name() == req.name() && req.version_req().matches(package.version())
            })
            .max_by(|a, b| a.version().cmp(b.version()))
            .map(|package| self.layout_for(package.spec()).root))
    }
}

fn link_binaries(src: &Path, dest: &Path) -> Result<(), Error> {
    if !src.is_dir() {
        return Ok(());
    }

    for entry in fs::sync::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dest.join(entry.file_name());
        if entry.file_type().map_err(Error::Io)?.is_dir() {
            link_binaries(&path, &target)?;
        } else {
            fs::sync::link_file(&path, &target)?;
        }
    }

    Ok(())
}

impl InstallTree for Tree {
    fn version(&self) -> &lua::Version {
        &self.version
    }

    fn root(&self) -> PathBuf {
        self.root_parent.join(self.version.to_string())
    }

    fn transaction(&self, config: &Config) -> Result<Transaction, Error> {
        Transaction::begin(self.root(), config.no_progress())
    }

    fn prepare(&self, package: &locked_package::Spec) -> Result<(), Error> {
        let layout = self.layout_for(package);
        fs::sync::create_dir_all(&layout.root)?;
        fs::sync::create_dir_all(&layout.lib)?;
        fs::sync::create_dir_all(&layout.src)?;
        fs::sync::create_dir_all(&layout.etc)?;
        fs::sync::create_dir_all(&layout.bin)?;

        Ok(())
    }

    fn finalize(&self, package: &LockedPackage, entry_type: EntryType) -> Result<(), Error> {
        link_binaries(&self.layout_for(&package.spec).bin, &self.bin())?;

        if let Some(custom_layout) = &self.entrypoint_layout {
            custom_layout.apply_layout(self, &package.spec, entry_type)?;
        }

        Ok(())
    }

    fn cleanup(&self, package: &LockedPackage, entry_type: EntryType) -> Result<(), Error> {
        if let Some(layout) = &self.entrypoint_layout {
            layout.remove_layout(self, &package.spec, entry_type)?;
        }

        let layout = self.layout_for(&package.spec);
        fs::sync::remove_dir_all(&layout.etc)?;
        fs::sync::remove_dir_all(&layout.root)?;

        let lockfile = self.lockfile()?;
        for relative_binary_path in lockfile
            .binaries(&package.id())
            .into_iter()
            .flat_map(|binaries| binaries.iter())
        {
            let binary_path = self.bin().join(relative_binary_path);
            if binary_path.symlink_metadata().is_ok() {
                fs::sync::remove_file(binary_path)?;
            }

            let unwrapped_binary_path = self.unwrapped_bin().join(relative_binary_path);
            if unwrapped_binary_path.symlink_metadata().is_ok() {
                fs::sync::remove_file(unwrapped_binary_path)?;
            }
        }

        Ok(())
    }

    fn lockfile(&self) -> Result<Lockfile<ReadOnly>, Error> {
        Ok(Lockfile::new(self.lockfile_path())?)
    }

    fn lockfile_path(&self) -> PathBuf {
        self.root().join(LOCKFILE_NAME)
    }

    fn layout_for(&self, package: &locked_package::Spec) -> RockLayout {
        RockLayout::new(self.root().join(format!(
            "{}-{}@{}",
            package.id(),
            package.name(),
            package.version()
        )))
    }

    fn bin(&self) -> PathBuf {
        self.root().join("bin")
    }

    fn unwrapped_bin(&self) -> PathBuf {
        self.bin().join("unwrapped")
    }

    fn test_tree(&self, config: &Config) -> Result<Self, Error> {
        let test_tree_dir = self.test_tree_dir.clone();
        let build_tree_dir = self.build_tree_dir.clone();
        Self::new_with_paths(
            test_tree_dir.clone(),
            test_tree_dir,
            build_tree_dir,
            self.version.clone(),
            config,
        )
    }

    fn build_tree(&self, config: &Config) -> Result<Self, Error> {
        let test_tree_dir = self.test_tree_dir.clone();
        let build_tree_dir = self.build_tree_dir.clone();
        Self::new_with_paths(
            build_tree_dir.clone(),
            test_tree_dir,
            build_tree_dir,
            self.version.clone(),
            config,
        )
    }

    fn list(&self) -> Result<HashMap<package::Name, Vec<LockedPackage>>, Error> {
        Ok(self.lockfile()?.list())
    }

    fn match_rocks(&self, req: &package::Req) -> Result<RockMatches, Error> {
        let found_packages = self.lockfile()?.find_rocks(req);
        Ok(match NonEmpty::try_from(found_packages) {
            Ok(found_packages) => {
                if found_packages.len() == 1 {
                    RockMatches::Single(found_packages.last().clone())
                } else {
                    RockMatches::Many(found_packages)
                }
            }
            Err(_) => RockMatches::NotFound(req.clone()),
        })
    }
}

#[derive(Copy, Debug, PartialEq, Eq, Hash, Clone, PartialOrd, Ord)]
pub enum EntryType {
    Entrypoint,
    DependencyOnly,
}

impl EntryType {
    pub fn is_entrypoint(&self) -> bool {
        matches!(self, Self::Entrypoint)
    }
}

#[derive(Clone, Debug)]
pub enum RockMatches {
    NotFound(package::Req),
    Single(locked_package::ID),
    Many(NonEmpty<locked_package::ID>),
}

// Loosely mimic the Option<T> functions.
impl RockMatches {
    pub fn is_found(&self) -> bool {
        matches!(self, Self::Single(_) | Self::Many(_))
    }
}

#[cfg(test)]
mod tests {
    use assert_fs::prelude::PathCopy;
    use itertools::Itertools;
    use std::path::PathBuf;

    use crate::package;
    use crate::remote;

    use insta::assert_yaml_snapshot;

    use crate::{
        config,
        lockfile::{self, locked_package, LockedPackage},
        lua,
        tree::{InstallTree, RockLayout, RockMatches},
        variables,
    };

    #[test]
    fn rock_layout() {
        let tree_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/sample-tree");

        let temp = assert_fs::TempDir::new().unwrap();
        temp.copy_from(&tree_path, &["**"]).unwrap();
        let tree_path = temp.to_path_buf();

        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(tree_path.clone()))
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Lua51).unwrap();

        let mock_hashes = locked_package::Hashes {
            rockspec: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
            source: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
        };

        let package = LockedPackage::from(
            &package::Spec::parse("neorg".into(), "8.0.0-1".into()).unwrap(),
            lockfile::Constraint::Unconstrained,
            remote::package::Source::Test,
            None,
            mock_hashes.clone(),
        );

        let id = package.id();
        tree.prepare(&package.spec).unwrap();

        assert_eq!(
            tree.layout_for(&package.spec),
            RockLayout {
                bin: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1/bin")),
                root: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1")),
                etc: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1/etc")),
                lib: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1/lib")),
                src: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1/src")),
                conf: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1/etc/conf")),
                doc: tree_path.join(format!("5.1/{id}-neorg@8.0.0-1/etc/doc")),
            }
        );
    }

    #[test]
    fn tree_list() {
        let tree_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/sample-tree");

        let temp = assert_fs::TempDir::new().unwrap();
        temp.copy_from(&tree_path, &["**"]).unwrap();
        let tree_path = temp.to_path_buf();

        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(tree_path.clone()))
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Lua51).unwrap();
        let result = tree.list().unwrap();
        // note: sorted_redaction doesn't work because we have a nested Vec
        let sorted_result: Vec<(package::Name, Vec<package::Version>)> = result
            .into_iter()
            .sorted()
            .map(|(name, package)| {
                (
                    name,
                    package
                        .into_iter()
                        .map(|package| package.version().clone())
                        .sorted()
                        .collect_vec(),
                )
            })
            .collect_vec();

        assert_yaml_snapshot!(sorted_result)
    }

    #[test]
    fn rock_layout_substitute() {
        let tree_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/sample-tree");

        let temp = assert_fs::TempDir::new().unwrap();
        temp.copy_from(&tree_path, &["**"]).unwrap();
        let tree_path = temp.to_path_buf();

        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(tree_path.clone()))
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Lua51).unwrap();

        let mock_hashes = locked_package::Hashes {
            rockspec: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
            source: "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek="
                .parse()
                .unwrap(),
        };

        let package = LockedPackage::from(
            &package::Spec::parse("neorg".into(), "8.0.0-1-1".into()).unwrap(),
            lockfile::Constraint::Unconstrained,
            remote::package::Source::Test,
            None,
            mock_hashes.clone(),
        );
        let layout = tree.layout_for(&package.spec);
        let build_variables = vec![
            "$(PREFIX)",
            "$(LIBDIR)",
            "$(LUADIR)",
            "$(BINDIR)",
            "$(CONFDIR)",
            "$(DOCDIR)",
        ];
        let result: Vec<String> = build_variables
            .into_iter()
            .map(|var| variables::substitute(&[&layout], var))
            .try_collect()
            .unwrap();
        assert_eq!(
            result,
            vec![
                layout.root.to_string_lossy().to_string(),
                layout.lib.to_string_lossy().to_string(),
                layout.src.to_string_lossy().to_string(),
                layout.bin.to_string_lossy().to_string(),
                layout.conf.to_string_lossy().to_string(),
                layout.doc.to_string_lossy().to_string(),
            ]
        );
    }

    #[test]
    fn installed_modules() {
        let tree_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/sample-tree");

        let temp = assert_fs::TempDir::new().unwrap();
        temp.copy_from(&tree_path, &["**"]).unwrap();
        let tree_path = temp.to_path_buf();

        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(tree_path.clone()))
            .build()
            .unwrap();
        let tree = config.user_tree(lua::Version::Lua51).unwrap();
        let req = package::Req::parse("neorg@8.8.1-1").unwrap();

        let RockMatches::Single(id) = tree.match_rocks(&req).unwrap() else {
            panic!("expected a single matching package in the sample tree");
        };
        let packages = tree.list().unwrap();
        let locked_package = packages
            .values()
            .flatten()
            .find(|package| package.id() == id)
            .unwrap();
        let layout = tree.layout_for(locked_package.spec());
        std::fs::write(layout.src.join("hello.lua"), "return {}").unwrap();

        let modules = tree.installed_modules(&req).unwrap();

        let mut expected: Vec<lua::Module> = vec![
            "extra".parse().unwrap(),
            "foo.bar".parse().unwrap(),
            "hello".parse().unwrap(),
        ];
        if crate::target::c_dylib_extension() == "so" {
            expected.insert(0, "bat.baz".parse().unwrap());
        }
        assert_eq!(modules, expected);
        assert_eq!(
            tree.install_dir(&req).unwrap(),
            Some(tree.root().join(format!("{id}-neorg@8.8.1-1")))
        );
    }
}
