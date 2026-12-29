use std::path::{Path, PathBuf};

use clap::Args;
use lux_lib::{
    config::Config,
    lockfile::PinnedState,
    operations::{self},
    rockspec::LuaVersionCompatibility,
};
use miette::{miette, IntoDiagnostic, Result};
use url::Url;

#[derive(Args, Default)]
pub struct InstallRock {
    /// The path to the packed `.rock` file to install.
    rock_path: PathBuf,

    /// Whether to pin the installed package and dependencies.
    #[arg(long)]
    pin: bool,
}

/// Install a packed rock into the user tree without rebuilding it.
pub async fn install_rock(data: InstallRock, config: Config) -> Result<()> {
    let pin = PinnedState::from(data.pin);
    let path = data.rock_path;

    if is_src_rock(&path) {
        return Err(miette!(
            "source rocks (.src.rock) are not prebuilt and cannot be installed with `lx install-rock`"
        ));
    }

    if path.extension().map(|ext| ext != "rock").unwrap_or(true) {
        return Err(miette!("provided path is not a valid .rock"));
    }

    let bytes = std::fs::read(&path).into_diagnostic()?;
    let rockspec = operations::read_packed_rockspec(&bytes)?;
    let lua_version = rockspec.lua_version_matches(&config)?;
    let tree = config.user_tree(lua_version)?;
    let source_url = file_url(&path)?;

    operations::InstallRock::new()
        .rockspec(rockspec)
        .rock_bytes(bytes)
        .source_url(source_url)
        .pin(pin)
        .config(&config)
        .tree(&tree)
        .install()
        .await?;

    Ok(())
}

fn is_src_rock(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".src.rock"))
}

fn file_url(path: &Path) -> Result<Url> {
    let absolute = path.canonicalize().into_diagnostic()?;
    Url::from_file_path(&absolute)
        .map_err(|()| miette!("could not build a file URL for '{}'", absolute.display()))
}
