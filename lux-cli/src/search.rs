use lux_lib::package;
use std::collections::HashMap;

use clap::Args;
use inquire::Select;
use itertools::Itertools;
use miette::{miette, IntoDiagnostic, Result};
use text_trees::{FormatCharacters, StringTreeNode, TreeFormatting};

use lux_lib::{config::Config, package::db::PackageDB};

use crate::{args::OutputFormat, info};

#[derive(Args)]
pub struct Search {
    lua_package_req: Option<package::Req>,
    // TODO(vhyrro): Add options.
    #[arg(long, default_value = "text", value_enum, ignore_case = true)]
    output_format: OutputFormat,
}

pub async fn search(data: Search, config: Config) -> Result<()> {
    let package_db = PackageDB::from_config(&config).await?;

    let candidates = match &data.lua_package_req {
        Some(lua_package_req) => package_db.search(lua_package_req).await?,
        None => {
            let available = package_db.list_all().await?;
            if !config.no_prompt() && available.is_empty() {
                return Err(miette!(
                    help = "check the configured servers with `lx config show`",
                    "no packages available on the configured servers"
                ));
            }
            available
        }
    };

    if config.no_prompt() {
        return print_results(candidates, data.output_format);
    }

    let selected = if candidates.len() > 1 {
        Some(select_package(candidates)?)
    } else {
        candidates.into_iter().next()
    };

    match selected {
        Some((name, versions))
            if versions.is_empty() || data.output_format != OutputFormat::Text =>
        {
            print_results(vec![(name, versions)], data.output_format)
        }
        Some((name, versions)) => show_info(name, versions, config).await,
        None => Ok(()),
    }
}

async fn show_info(
    name: package::Name,
    versions: Vec<package::Version>,
    config: Config,
) -> Result<()> {
    let version = select_version(&name, versions)?;
    let package_req: package::Req = format!("{name}@{version}").parse().into_diagnostic()?;
    info::show(package_req, config).await
}

fn select_package(
    mut available: Vec<(package::Name, Vec<package::Version>)>,
) -> Result<(package::Name, Vec<package::Version>)> {
    available.sort();
    let selected = Select::new(
        "Select a package to show its info.",
        available
            .iter()
            .map(|(name, _)| name.to_string())
            .collect_vec(),
    )
    .raw_prompt()
    .map_err(|error| {
        miette!(
            help = "narrow the query, or pass `--no-prompt` to print all matches",
            "error selecting a package: {error}"
        )
    })?;
    Ok(available.remove(selected.index))
}

fn select_version(
    name: &package::Name,
    mut versions: Vec<package::Version>,
) -> Result<package::Version> {
    versions.sort();
    if versions.len() == 1 {
        return Ok(versions.remove(0));
    }
    let selected = Select::new(
        &format!("Select a version of {name}."),
        versions.iter().map(ToString::to_string).collect_vec(),
    )
    .raw_prompt()
    .map_err(|error| {
        miette!(
            help = "pass `--no-prompt` to print versions without prompting",
            "error selecting a version: {error}"
        )
    })?;
    Ok(versions.remove(selected.index))
}

fn print_results(
    result: Vec<(package::Name, Vec<package::Version>)>,
    output_format: OutputFormat,
) -> Result<()> {
    match output_format {
        OutputFormat::Json => {
            let rock_to_version_map: HashMap<package::Name, Vec<package::Version>> =
                result.into_iter().collect();
            println!(
                "{}",
                serde_json::to_string(&rock_to_version_map).into_diagnostic()?
            );
        }
        OutputFormat::Text => {
            let formatting = TreeFormatting::dir_tree(FormatCharacters::box_chars());

            for (key, versions) in result.into_iter().sorted() {
                let mut tree = StringTreeNode::new(key.to_string());

                for version in versions {
                    tree.push(version.to_string());
                }

                println!(
                    "{}",
                    tree.to_string_with_format(&formatting).into_diagnostic()?
                );
            }
        }
    }

    Ok(())
}
