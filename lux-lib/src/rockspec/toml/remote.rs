use std::collections::HashMap;
use std::io;
use std::path::Path;

use ssri::Integrity;

use crate::hash::HasIntegrity;
use crate::package;
use crate::rockspec::{self, Rockspec};

use super::local::Local;
use super::render;
use super::Error;

/// The `lux.toml`, after being validated and prepared for upload
#[derive(Debug)]
pub struct Remote {
    pub(super) local: Local,
    pub(super) source: rockspec::PerPlatform<rockspec::source::Remote>,
}

impl Remote {
    pub fn to_lua_rockspec(&self) -> Result<rockspec::lua::Remote, rockspec::Error> {
        Ok(rockspec::lua::Remote::new(
            &self.to_lua_remote_rockspec_string()?,
        )?)
    }

    pub(crate) fn to_lua_rockspec_string_with_root(
        &self,
        autodetect_root: &Path,
    ) -> Result<String, Error> {
        self.render(render::ModuleAutodetection::At(autodetect_root))
    }

    pub(crate) fn to_lua_rockspec_string_without_autodetection(&self) -> Result<String, Error> {
        self.render(render::ModuleAutodetection::Disabled)
    }

    fn render(&self, autodetect: render::ModuleAutodetection) -> Result<String, Error> {
        let starter = format!(
            r#"
rockspec_format = "{}"
package = "{}"
version = "{}""#,
            self.local.generated_rockspec_format(),
            self.local.package,
            self.version()
        );

        let mut template = Vec::new();

        if let Some(description) = render::description(&self.local.description) {
            template.push(description);
        }
        if let Some(supported_platforms) =
            render::supported_platforms(&self.local.supported_platforms)
        {
            template.push(supported_platforms);
        }
        template.push(render::dependencies(&self.local.internal, &self.local.lua));
        if let Some(build_dependencies) = render::build_dependencies(&self.local.internal) {
            template.push(build_dependencies);
        }
        if let Some(external_dependencies) = render::external_dependencies(&self.local.internal) {
            template.push(external_dependencies);
        }

        template.push(render::remote_sources(&self.source)?);

        if let Some(deploy) = render::deploy(&self.local.internal) {
            template.push(deploy);
        }
        template.push(render::build(&self.local.internal, autodetect));

        let assembled = render::assemble_rockspec(starter, template);
        let formatted = render::format_lua(&assembled);
        render::validate_generated_lua(&formatted)?;
        Ok(formatted)
    }
}

impl Rockspec for Remote {
    fn package(&self) -> &package::Name {
        self.local.package()
    }

    fn version(&self) -> &package::Version {
        self.local.version()
    }

    fn description(&self) -> &rockspec::description::Spec {
        self.local.description()
    }

    fn supported_platforms(&self) -> &rockspec::platform::Support {
        self.local.supported_platforms()
    }

    fn lua(&self) -> &package::VersionReq {
        self.local.lua()
    }

    fn dependencies(&self) -> &rockspec::PerPlatform<Vec<rockspec::lua_dependency::Spec>> {
        self.local.dependencies()
    }

    fn build_dependencies(&self) -> &rockspec::PerPlatform<Vec<rockspec::lua_dependency::Spec>> {
        self.local.build_dependencies()
    }

    fn external_dependencies(
        &self,
    ) -> &rockspec::PerPlatform<HashMap<String, rockspec::external_dependency::Spec>> {
        self.local.external_dependencies()
    }

    fn test_dependencies(&self) -> &rockspec::PerPlatform<Vec<rockspec::lua_dependency::Spec>> {
        self.local.test_dependencies()
    }

    fn build(&self) -> &rockspec::PerPlatform<rockspec::build::Spec> {
        self.local.build()
    }

    fn test(&self) -> &rockspec::PerPlatform<rockspec::test::Spec> {
        self.local.test()
    }

    fn build_mut(&mut self) -> &mut rockspec::PerPlatform<rockspec::build::Spec> {
        self.local.build_mut()
    }

    fn test_mut(&mut self) -> &mut rockspec::PerPlatform<rockspec::test::Spec> {
        self.local.test_mut()
    }

    fn format(&self) -> &Option<rockspec::Format> {
        self.local.format()
    }

    fn source(&self) -> &rockspec::PerPlatform<rockspec::source::Remote> {
        &self.source
    }

    fn source_mut(&mut self) -> &mut rockspec::PerPlatform<rockspec::source::Remote> {
        &mut self.source
    }

    fn deploy(&self) -> &rockspec::PerPlatform<rockspec::deploy::Spec> {
        self.local.deploy()
    }

    fn deploy_mut(&mut self) -> &mut rockspec::PerPlatform<rockspec::deploy::Spec> {
        self.local.deploy_mut()
    }

    fn to_lua_remote_rockspec_string(&self) -> Result<String, rockspec::Error> {
        Ok(self.to_lua_rockspec_string_with_root(&self.local.internal.lux_toml_dir)?)
    }
}

impl HasIntegrity for Remote {
    async fn hash(&self) -> io::Result<Integrity> {
        self.to_lua_rockspec()
            .map_err(|err| {
                io::Error::other(format!(
                    "unable to convert remote project to Lua rockspec:\n{}",
                    err
                ))
            })?
            .hash()
            .await
    }
}
