use std::path::PathBuf;

use clap::Args;
use lux_lib::{config::Config, lockfile::PinnedState, operations};
use miette::Result;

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

    operations::InstallRock::new()
        .rock_path(data.rock_path)
        .pin(pin)
        .config(&config)
        .install()
        .await?;

    Ok(())
}
