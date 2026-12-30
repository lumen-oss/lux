use bon::Builder;
use miette::Diagnostic;
use strum::IntoEnumIterator;
use thiserror::Error;

use crate::{
    config::Config,
    drivers::sync,
    package::db::{self, PackageDB},
    pipeline::resolve,
    project::lockfile::platform::resolve_platform_locks,
    rockspec::platform,
    workspace::{self, Workspace},
};

/// Generates a workspace's lockfile without installing anything.
#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _build, vis = ""))]
pub struct GenerateLockfile<'a> {
    #[builder(start_fn)]
    config: &'a Config,
    #[builder(start_fn)]
    workspace: &'a Workspace,
}

impl<State> GenerateLockfileBuilder<'_, State>
where
    State: generate_lockfile_builder::State + generate_lockfile_builder::IsComplete,
{
    pub async fn generate(self) -> Result<(), Error> {
        generate_lockfile(self._build()).await
    }
}

async fn generate_lockfile(args: GenerateLockfile<'_>) -> Result<(), Error> {
    let GenerateLockfile { config, workspace } = args;

    let members = workspace.member_names()?;
    let package_db = PackageDB::open(config, workspace).await?;
    let mut lockfile = workspace.lockfile()?.write_guard();
    let sections = resolve_platform_locks(
        config,
        workspace,
        package_db,
        platform::Identifier::iter().filter(platform::Identifier::is_target),
        &members,
        Some(&members),
    )
    .await?;
    for (section, locks) in sections {
        if let Some(locks) = locks {
            lockfile.set_section_locks(&section, locks);
        }
    }

    Ok(())
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    PackageDB(#[from] db::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Workspace(#[from] workspace::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Sync(Box<sync::Error>),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Resolve(#[from] resolve::Error),
}

impl From<sync::Error> for Error {
    fn from(source: sync::Error) -> Self {
        Self::Sync(Box::new(source))
    }
}
