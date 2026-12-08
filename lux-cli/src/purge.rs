use inquire::Confirm;
use lux_lib::{config::Config, lua};

use miette::{IntoDiagnostic, Result};
use path_slash::PathBufExt;
use tracing::Instrument;

/// Purge the user tree
pub async fn purge(config: Config) -> Result<()> {
    let tree = config.user_tree(lua::Version::from(&config)?.clone())?;
    let regular = tree.regular();

    let len = regular.list().ok().map(|rocks| rocks.len());

    let confirmed = config.no_prompt()
        || Confirm::new(&format!(
            "Are you sure you want to purge {} rocks?",
            len.map(|len| format!("all {len}"))
                .unwrap_or_else(|| "all".into())
        ))
        .with_default(false)
        .prompt()
        .into_diagnostic()?;
    if !confirmed {
        return Ok(());
    }

    let _lock = tree.lock().into_diagnostic()?;
    let root_dir = tree.root();
    tokio::fs::remove_dir_all(&root_dir)
        .instrument(tracing::info_span!(
            "Purging",
            tree = root_dir.to_slash_lossy().to_string()
        ))
        .await
        .into_diagnostic()?;

    Ok(())
}
