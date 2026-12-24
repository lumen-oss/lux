use clap::Args;
use lux_lib::package;
use lux_lib::project::Project;
use lux_lib::rockspec::toml::{rockspec_from_project, RockspecGenerationOptions};
use lux_lib::workspace::Workspace;
use miette::{IntoDiagnostic, Result};
use std::path::PathBuf;

use crate::args::OutputFormat;

#[derive(Args)]
pub struct GenerateRockspec {
    /// Package to generate the rockspec for.
    #[arg(short, long, visible_short_alias = 'p')]
    pub(crate) package: Option<package::Name>,

    /// Version to generate the rockspec for (e.g. `dev`, `scm` or `1.2.3`).{n}
    /// Defaults to the version in `lux.toml`.
    #[arg(long)]
    pub(crate) version: Option<package::Version>,

    #[arg(long, default_value = "text", value_enum, ignore_case = true)]
    output_format: OutputFormat,
}

pub async fn generate_rockspec(data: GenerateRockspec) -> Result<()> {
    let workspace = Workspace::current_or_err()?;

    let targets: Vec<&Project> = match &data.package {
        Some(package) => vec![workspace.select_member(package)?],
        None => workspace.members().into_iter().collect(),
    };

    let mut generated_paths = Vec::new();

    for project in targets {
        let path = generate_project_rockspec(project, data.version.as_ref()).await?;

        if data.output_format == OutputFormat::Text {
            println!("Wrote rockspec to {}", path.display());
        }

        generated_paths.push(path.to_string_lossy().into_owned());
    }

    if data.output_format == OutputFormat::Json {
        println!(
            "{}",
            serde_json::to_string(&generated_paths).into_diagnostic()?
        );
    }

    Ok(())
}

async fn generate_project_rockspec(
    project: &Project,
    version: Option<&package::Version>,
) -> Result<PathBuf> {
    let generated = rockspec_from_project(
        project,
        RockspecGenerationOptions {
            version: version.cloned(),
            ..Default::default()
        },
    )?;

    let path = project.root().join(&generated.file_name);
    tokio::fs::write(&path, generated.content)
        .await
        .into_diagnostic()?;

    Ok(path)
}
