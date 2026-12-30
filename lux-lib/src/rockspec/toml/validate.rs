use std::convert::Infallible;

use itertools::Itertools;
use std::path::{Path, PathBuf};

use crate::package;
use crate::rockspec;

use super::{Error, Local, Partial, Remote};
use crate::rockspec::lua_dependency;

fn infallible<T>(result: Result<T, Infallible>) -> T {
    match result {
        Ok(value) => value,
        Err(err) => match err {},
    }
}

fn build_install(
    build: &rockspec::PerPlatform<rockspec::build::internal::Spec>,
) -> Result<(), Error> {
    if let Some(invalid_key) = std::iter::once(&build.default)
        .chain(build.per_platform.values())
        .find_map(|spec| {
            spec.install.as_ref().and_then(|install| {
                install.lib.keys().find_map(|target| {
                    if let rockspec::build::LibTarget::Module(module) = target {
                        (!is_lib_module_name(module.as_str())).then_some(module)
                    } else {
                        None
                    }
                })
            })
        })
    {
        return Err(Error::InvalidInstallLibKey(invalid_key.to_string()));
    }
    Ok(())
}

fn copy_directories(
    build: &rockspec::PerPlatform<rockspec::build::Spec>,
    rockspec_file_name: &str,
) -> Result<(), Error> {
    if build
        .default
        .copy_directories
        .contains(&PathBuf::from(rockspec_file_name))
    {
        return Err(Error::CopyDirectoriesContainRockspecName(None));
    }

    for (platform, build_override) in &build.per_platform {
        if build_override
            .copy_directories
            .contains(&PathBuf::from(rockspec_file_name))
        {
            return Err(Error::CopyDirectoriesContainRockspecName(Some(
                platform.to_string(),
            )));
        }
    }
    Ok(())
}

fn dependencies(partial: &Partial) -> Result<(), Error> {
    if partial
        .dependencies
        .as_ref()
        .is_some_and(|deps| deps.iter().any(|dep| dep.name() == &"lua".into()))
    {
        return Err(Error::DependenciesContainLua);
    }

    let duplicates = |dependencies: &Option<Vec<lua_dependency::Spec>>| {
        dependencies
            .iter()
            .flat_map(|deps| {
                deps.iter()
                    .map(|dep| dep.package_req().name())
                    .duplicates()
                    .cloned()
            })
            .collect_vec()
    };
    let duplicate_dependencies = duplicates(&partial.dependencies);
    if !duplicate_dependencies.is_empty() {
        return Err(Error::DuplicateDependencies(package::List::new(
            duplicate_dependencies,
        )));
    }
    let duplicate_test_dependencies = duplicates(&partial.test_dependencies);
    if !duplicate_test_dependencies.is_empty() {
        return Err(Error::DuplicateTestDependencies(package::List::new(
            duplicate_test_dependencies,
        )));
    }
    let duplicate_build_dependencies = duplicates(&partial.build_dependencies);
    if !duplicate_build_dependencies.is_empty() {
        return Err(Error::DuplicateBuildDependencies(package::List::new(
            duplicate_build_dependencies,
        )));
    }
    Ok(())
}

impl Partial {
    /// Convert the `Partial` struct into a `Local` struct, making
    /// it ready to be used for building a project.
    pub fn into_local(&self) -> Result<Local, Error> {
        self.to_local_with_dependency_base(Some(&self.lux_toml_dir))
    }

    fn to_local_with_dependency_base(
        &self,
        dependency_path_base: Option<&Path>,
    ) -> Result<Local, Error> {
        dependencies(self)?;
        let resolve_dependencies = |base: &Option<Vec<lua_dependency::Spec>>,
                                    field: fn(
            &rockspec::platform::Overrides,
        ) -> Option<&Vec<lua_dependency::Spec>>| {
            let base = base.clone().unwrap_or_default();
            infallible(self.platforms.resolve(&base, field)).map(|deps| {
                deps.iter()
                    .cloned()
                    .map(|dep| self.resolve_lua_dependency_spec(dep, dependency_path_base))
                    .collect()
            })
        };
        let dependencies = resolve_dependencies(&self.dependencies, |overrides| {
            overrides.dependencies.as_ref()
        });
        let test_dependencies = resolve_dependencies(&self.test_dependencies, |overrides| {
            overrides.test_dependencies.as_ref()
        });
        let build_dependencies = resolve_dependencies(&self.build_dependencies, |overrides| {
            overrides.build_dependencies.as_ref()
        });
        let external_base = self.external_dependencies.clone().unwrap_or_default();
        let external_dependencies =
            infallible(self.platforms.resolve(&external_base, |overrides| {
                overrides.external_dependencies.as_ref()
            }));
        let test_base = self.test.clone().unwrap_or_default();
        let test = infallible(
            self.platforms
                .resolve(&test_base, |overrides| overrides.test.as_ref()),
        )
        .map(|spec| rockspec::test::Spec::try_from(spec.clone()))
        .transpose()?;
        let build_internal = self
            .platforms
            .resolve(&self.build, |overrides| overrides.build.as_ref())?;
        build_install(&build_internal)?;
        let build = build_internal
            .map(|spec| rockspec::build::Spec::from_internal_spec(spec.clone()))
            .transpose()?;
        let deploy_base = self.deploy.clone().unwrap_or_default();
        let deploy = infallible(
            self.platforms
                .resolve(&deploy_base, |overrides| overrides.deploy.as_ref()),
        );

        let local = Local {
            internal: self.clone(),
            package: self.package.clone(),
            version: self
                .version_template
                .try_generate(&self.lux_toml_dir, None)
                .unwrap_or(package::Version::default_dev_version()),
            lua: self.lua.clone().ok_or(Error::NoLuaVersion)?,
            description: self.description.clone().unwrap_or_default(),
            run: self.run.clone().map(rockspec::PerPlatform::new),
            supported_platforms: rockspec::platform::Support::parse(
                &self
                    .supported_platforms
                    .clone()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(platform, supported)| {
                        if supported {
                            format!("{platform}")
                        } else {
                            format!("!{platform}")
                        }
                    })
                    .collect_vec(),
            )?,
            dependencies,
            test_dependencies,
            build_dependencies,
            external_dependencies,
            test,
            build,
            deploy,
            rockspec_format: self.rockspec_format.clone(),
            source: rockspec::PerPlatform::new(rockspec::source::Remote::new(
                rockspec::source::Local::default(),
                rockspec::source::Spec::File(self.project.root.to_path_buf()),
            )),
        };
        let rockspec_file_name = format!("{}-{}.rockspec", local.package, local.version);
        copy_directories(&local.build, &rockspec_file_name)?;
        Ok(local)
    }

    /// Convert the `Partial` struct into a `Remote` struct, making
    /// it ready to be serialized into a rockspec.
    /// A source must be provided for the rockspec to be valid.
    pub fn into_remote(&self, specrev: Option<package::version::SpecRev>) -> Result<Remote, Error> {
        self.into_remote_with_version(None, specrev)
    }

    /// Like [`Self::into_remote`] but generates the rockspec for a specified
    /// target version.
    pub fn into_remote_with_version(
        &self,
        version: Option<package::Version>,
        specrev: Option<package::version::SpecRev>,
    ) -> Result<Remote, Error> {
        let version = match version {
            Some(version) => version,
            None => self
                .version_template
                .try_generate(&self.lux_toml_dir, specrev)?,
        };
        let source = self
            .source_templates()
            .map(|template| {
                let source = template.try_generate(&self.lux_toml_dir, &self.package, &version)?;
                rockspec::source::Remote::try_from(source).map_err(Error::RockSource)
            })
            .transpose()?;
        let mut local = self.into_local()?;
        local.version = version;

        let validated = Remote { source, local };

        Ok(validated)
    }

    pub(crate) fn to_remote_with_explicit_source(
        &self,
        version: package::Version,
        source: rockspec::source::Remote,
    ) -> Result<Remote, Error> {
        self.to_remote_with_explicit_source_and_base(version, source, Some(&self.lux_toml_dir))
    }

    pub(crate) fn to_detached_remote_with_explicit_source(
        &self,
        version: package::Version,
        source: rockspec::source::Remote,
    ) -> Result<Remote, Error> {
        self.to_remote_with_explicit_source_and_base(version, source, None)
    }

    pub(crate) fn to_detached_remote_with_static_sources(
        &self,
        version: package::Version,
    ) -> Result<Remote, Error> {
        let source = self
            .source_templates()
            .map(|template| {
                let source = template.try_generate_static(&self.package, &version)?;
                rockspec::source::Remote::try_from(source).map_err(Error::RockSource)
            })
            .transpose()?;
        let mut local = self.to_local_with_dependency_base(None)?;
        local.version = version;
        Ok(Remote { source, local })
    }

    fn to_remote_with_explicit_source_and_base(
        &self,
        version: package::Version,
        source: rockspec::source::Remote,
        dependency_path_base: Option<&Path>,
    ) -> Result<Remote, Error> {
        let source = rockspec::PerPlatform::new(source);
        let mut local = self.to_local_with_dependency_base(dependency_path_base)?;
        local.version = version;
        Ok(Remote { source, local })
    }
}

fn is_lib_module_name(key: &str) -> bool {
    !key.is_empty()
        && !key.contains('/')
        && !key.contains('\\')
        && key.split('.').all(|component| !component.is_empty())
}
