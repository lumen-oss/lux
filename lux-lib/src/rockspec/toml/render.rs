use std::path::Path;

use itertools::Itertools;
use path_slash::PathExt;

use crate::build::autodetect_modules;
use crate::git;
use crate::package;
use crate::rockspec::{
    self, description,
    display::{AsLuaKV, LuaKV, LuaValue},
    platform, source,
};
use crate::ROCKSPEC_FUEL_LIMIT;

use super::partial::Partial;
use super::{Error, GenerateSourceError};

pub(super) fn description(spec: &description::Spec) -> Option<LuaKV> {
    if spec == &description::Spec::default() {
        None
    } else {
        Some(spec.display_lua())
    }
}

pub(super) fn supported_platforms(support: &platform::Support) -> Option<LuaKV> {
    if support == &platform::Support::default() {
        None
    } else {
        Some(support.display_lua())
    }
}

pub(super) fn dependencies(local: &Partial, lua: &package::VersionReq) -> LuaKV {
    let mut dependencies = local.dependencies.clone().unwrap_or_default();
    if !lua.is_luau() {
        dependencies.insert(
            0,
            package::Req {
                name: "lua".into(),
                version_req: lua.clone(),
            }
            .into(),
        );
    }
    let base = package::Dependencies(&dependencies).display_lua();
    display_with_platforms(
        &local.platforms,
        |overrides| overrides.dependencies.as_ref(),
        base,
        |deps| package::Dependencies(deps).display_lua().value,
    )
}

pub(super) fn build_dependencies(local: &Partial) -> Option<LuaKV> {
    let mut build_dependencies = local.build_dependencies.clone().unwrap_or_default();
    let build_backend_dependency = local
        .build
        .build_type
        .as_ref()
        .and_then(|build_type| build_type.luarocks_build_backend());
    if let Some(dependency) = build_backend_dependency {
        build_dependencies.push(dependency);
    }
    let has_overrides = local
        .platforms
        .entries
        .values()
        .any(|overrides| overrides.build_dependencies.is_some());
    if build_dependencies.is_empty() && !has_overrides {
        return None;
    }
    let base = package::BuildDependencies(&build_dependencies).display_lua();
    Some(display_with_platforms(
        &local.platforms,
        |overrides| overrides.build_dependencies.as_ref(),
        base,
        |deps| package::BuildDependencies(deps).display_lua().value,
    ))
}

pub(super) fn external_dependencies(local: &Partial) -> Option<LuaKV> {
    let external_dependencies = local.external_dependencies.clone().unwrap_or_default();
    let has_overrides = local
        .platforms
        .entries
        .values()
        .any(|overrides| overrides.external_dependencies.is_some());
    if external_dependencies.is_empty() && !has_overrides {
        return None;
    }
    let base = rockspec::external_dependency::Dependencies(&external_dependencies).display_lua();
    Some(display_with_platforms(
        &local.platforms,
        |overrides| overrides.external_dependencies.as_ref(),
        base,
        |deps| {
            rockspec::external_dependency::Dependencies(deps)
                .display_lua()
                .value
        },
    ))
}

pub(super) fn deploy(local: &Partial) -> Option<LuaKV> {
    let has_overrides = local
        .platforms
        .entries
        .values()
        .any(|overrides| overrides.deploy.is_some());
    if local.deploy.is_none() && !has_overrides {
        return None;
    }
    let base = local
        .deploy
        .as_ref()
        .map(|deploy| deploy.display_lua())
        .unwrap_or_else(|| LuaKV {
            key: "deploy".to_string(),
            value: LuaValue::Table(Vec::new()),
        });
    Some(display_with_platforms(
        &local.platforms,
        |overrides| overrides.deploy.as_ref(),
        base,
        |deploy| deploy.display_lua().value,
    ))
}

pub(super) fn source(
    local: &Partial,
    version: &package::Version,
) -> Result<LuaKV, GenerateSourceError> {
    let base = local
        .source_template
        .try_generate(&local.lux_toml_dir, &local.package, version)?
        .display_lua();
    let templates = local.source_templates();
    let platform_entries = local
        .platforms
        .entries
        .iter()
        .filter_map(|(identifier, overrides)| {
            overrides
                .source
                .as_ref()
                .map(|_| (identifier, templates.get(identifier)))
        })
        .sorted_by_key(|(identifier, _)| identifier.to_string())
        .map(|(identifier, template)| {
            let source = template.try_generate(&local.lux_toml_dir, &local.package, version)?;
            Ok(LuaKV {
                key: identifier.to_string(),
                value: source.display_lua().value,
            })
        })
        .collect::<Result<Vec<_>, GenerateSourceError>>()?;
    Ok(attach_source_platforms(base, platform_entries))
}

pub(super) enum ModuleAutodetection<'a> {
    Disabled,
    At(&'a Path),
}

pub(super) fn remote_sources(
    sources: &rockspec::PerPlatform<source::Remote>,
) -> Result<LuaKV, Error> {
    let base = remote_source(&sources.default)?;
    let platform_entries = sources
        .per_platform
        .iter()
        .sorted_by_key(|(identifier, _)| identifier.to_string())
        .map(|(identifier, source)| {
            let source = remote_source(source)?;
            Ok(LuaKV {
                key: identifier.to_string(),
                value: source.value,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok(attach_source_platforms(base, platform_entries))
}

fn remote_source(source: &source::Remote) -> Result<LuaKV, Error> {
    let mut fields = Vec::new();
    match &source.source_spec {
        source::Spec::Git(git) => {
            fields.push(LuaKV {
                key: "url".to_string(),
                value: LuaValue::String(format!("git+{}", git.url)),
            });
            match &git.git_ref {
                Some(git::Ref::Tag(tag)) => fields.push(LuaKV {
                    key: "tag".to_string(),
                    value: LuaValue::String(tag.clone()),
                }),
                Some(git::Ref::Branch(branch)) => fields.push(LuaKV {
                    key: "branch".to_string(),
                    value: LuaValue::String(branch.clone()),
                }),
                None => {}
            }
        }
        source::Spec::Url(url) => fields.push(LuaKV {
            key: "url".to_string(),
            value: LuaValue::String(url.to_string()),
        }),
        source::Spec::File(path) => fields.push(LuaKV {
            key: "url".to_string(),
            value: LuaValue::String(format!("file://{}", path.to_slash_lossy())),
        }),
        source::Spec::Wally(_) => {
            return Err(Error::UnsupportedSource(
                "Wally sources are not supported in Lua rockspecs".to_string(),
            ));
        }
    }
    if let Some(file) = &source.archive_name {
        fields.push(LuaKV {
            key: "file".to_string(),
            value: LuaValue::String(file.to_slash_lossy().into_owned()),
        });
    }
    if let Some(dir) = &source.unpack_dir {
        fields.push(LuaKV {
            key: "dir".to_string(),
            value: LuaValue::String(dir.to_slash_lossy().into_owned()),
        });
    }
    Ok(LuaKV {
        key: "source".to_string(),
        value: LuaValue::Table(fields),
    })
}

fn attach_source_platforms(mut base: LuaKV, platform_entries: Vec<LuaKV>) -> LuaKV {
    if platform_entries.is_empty() {
        return base;
    }
    let platforms_kv = LuaKV {
        key: "platforms".to_string(),
        value: LuaValue::Table(platform_entries),
    };
    match &mut base.value {
        LuaValue::Table(entries) => entries.push(platforms_kv),
        _ => unreachable!(),
    }
    base
}

pub(super) fn build(local: &Partial, autodetect: ModuleAutodetection) -> LuaKV {
    let base = build_spec_with_autodetected_modules(&local.build, autodetect).display_lua();
    display_with_platforms(
        &local.platforms,
        |overrides| overrides.build.as_ref(),
        base,
        |spec| spec.display_lua().value,
    )
}

pub(super) fn assemble_rockspec(starter: String, template: Vec<LuaKV>) -> String {
    std::iter::once(starter)
        .chain(template.into_iter().map(|kv| kv.to_string()))
        .join("\n\n")
}

pub(super) fn format_lua(lua: &str) -> String {
    match stylua_lib::format_code(
        lua,
        stylua_lib::Config::default(),
        None,
        stylua_lib::OutputVerification::Full,
    ) {
        Ok(formatted) => formatted,
        Err(_) => lua.to_string(),
    }
}

fn display_with_platforms<T>(
    platforms: &platform::Spec,
    field: impl Fn(&platform::Overrides) -> Option<&T>,
    base: LuaKV,
    render_override: impl Fn(&T) -> LuaValue,
) -> LuaKV {
    let overrides: Vec<_> = platforms
        .entries
        .iter()
        .filter_map(|(identifier, overrides)| field(overrides).map(|value| (identifier, value)))
        .sorted_by_key(|(identifier, _)| identifier.to_string())
        .collect();
    if overrides.is_empty() {
        return base;
    }
    let mut value = match base.value {
        LuaValue::List(items) => LuaValue::Table(
            items
                .into_iter()
                .enumerate()
                .map(|(index, value)| LuaKV {
                    key: format!("[{}]", index + 1),
                    value,
                })
                .collect(),
        ),
        value => value,
    };
    let platform_entries = overrides
        .into_iter()
        .map(|(identifier, override_value)| LuaKV {
            key: identifier.to_string(),
            value: render_override(override_value),
        })
        .collect();
    let platforms_kv = LuaKV {
        key: "platforms".to_string(),
        value: LuaValue::Table(platform_entries),
    };
    match &mut value {
        LuaValue::Table(entries) => entries.push(platforms_kv),
        _ => unreachable!(),
    }
    LuaKV {
        key: base.key,
        value,
    }
}

fn build_spec_with_autodetected_modules(
    spec: &rockspec::build::internal::Spec,
    autodetect: ModuleAutodetection,
) -> rockspec::build::internal::Spec {
    let ModuleAutodetection::At(project_root) = autodetect else {
        return spec.clone();
    };
    let builtin_capable = spec.build_type.as_ref().is_none_or(|build_type| {
        matches!(
            build_type,
            rockspec::build::internal::Type::Builtin | rockspec::build::internal::Type::None
        )
    });
    if !builtin_capable {
        return spec.clone();
    }
    let detected = match autodetect_modules(project_root, Default::default()) {
        Ok((modules, _)) => modules
            .into_iter()
            .filter_map(|(module, spec)| match spec {
                rockspec::build::backend::ModuleSpec::SourcePath(path)
                    if path.extension().is_some_and(|ext| ext == "luau") =>
                {
                    Some((module, path))
                }
                _ => None,
            })
            .collect_vec(),
        Err(_) => return spec.clone(),
    };
    if detected.is_empty() {
        spec.clone()
    } else {
        let mut new_spec = spec.clone();
        let modules = new_spec.builtin_spec.get_or_insert_with(Default::default);
        for (module, path) in detected {
            modules
                .entry(rockspec::serde_util::LuaTableKey::StringKey(
                    module.to_string(),
                ))
                .or_insert(
                    rockspec::build::backend::builtin::internal::ModuleSpec::SourcePath(path),
                );
        }
        new_spec
    }
}

pub(super) fn validate_generated_lua(lua_str: &str) -> Result<(), Error> {
    let mut lua = ottavino::Lua::core();
    lua.try_enter(|ctx| {
        let closure = ottavino::Closure::load(ctx, None, lua_str.as_bytes())?;
        let executor = ottavino::Executor::start(ctx, closure.into(), ());
        if !executor.step(ctx, &mut ottavino::Fuel::with(ROCKSPEC_FUEL_LIMIT))? {
            return Ok(Err(Error::FuelLimitExceeded));
        }
        Ok(Ok(()))
    })
    .map_err(|err| Error::GeneratedInvalidLua(err.to_string()))?
}
