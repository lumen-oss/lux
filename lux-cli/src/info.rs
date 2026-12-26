use clap::Args;
use lux_lib::package;
use lux_lib::{
    config::Config,
    operations::resolve::{self, Dependencies, ResolvedDependencies},
    rockspec::{build::backend, lua_dependency, Rockspec},
    tree::InstallTree,
};
use miette::{IntoDiagnostic, Result};
use serde::Serialize;
use text_trees::{FormatCharacters, StringTreeNode, TreeFormatting};

use crate::{args::OutputFormat, workspace::current_workspace_or_user_tree};

#[derive(Args)]
pub struct Info {
    package: package::Req,
    #[arg(long, default_value = "text", value_enum, ignore_case = true)]
    output_format: OutputFormat,
}

#[derive(Serialize)]
struct PackageInfo {
    name: String,
    version: String,
    summary: Option<String>,
    description: Option<String>,
    license: Option<String>,
    maintainer: Option<String>,
    homepage: Option<String>,
    installed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    installed_in: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    install_dir: Option<String>,
    modules: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lua: Option<String>,
    dependencies: Vec<resolve::Dependency>,
    build_dependencies: Vec<String>,
    test_dependencies: Vec<String>,
}

pub(crate) async fn show(package: package::Req, config: Config) -> Result<()> {
    info(
        Info {
            package,
            output_format: OutputFormat::Text,
        },
        config,
    )
    .await
}

pub async fn info(data: Info, config: Config) -> Result<()> {
    let tree = current_workspace_or_user_tree(&config)?;

    let ResolvedDependencies {
        rockspec,
        dependencies,
    } = Dependencies::new(&data.package, &config).resolve().await?;

    let install_dir = tree.install_dir(&data.package)?;
    let installed = install_dir.is_some();
    let installed_in = installed.then(|| tree.root().display().to_string());
    let install_dir = install_dir.map(|dir| dir.display().to_string());
    let modules = if installed {
        tree.installed_modules(&data.package)?
            .into_iter()
            .map(|module| module.to_string())
            .collect()
    } else {
        Vec::new()
    };

    let info = PackageInfo {
        name: rockspec.package().to_string(),
        version: rockspec.version().to_string(),
        summary: rockspec.description().summary.clone(),
        description: rockspec
            .description()
            .detailed
            .as_deref()
            .map(str::trim)
            .map(ToString::to_string),
        license: rockspec.description().license.clone(),
        maintainer: rockspec.description().maintainer.clone(),
        homepage: rockspec
            .description()
            .homepage
            .as_ref()
            .map(ToString::to_string),
        installed,
        installed_in,
        install_dir,
        modules,
        lua: (!rockspec.lua().is_any()).then(|| rockspec.lua().to_string()),
        dependencies,
        build_dependencies: sorted(
            rockspec
                .build_dependencies()
                .current_platform()
                .iter()
                .filter(|dependency| !backend::is_builtin_backend_dependency(dependency.name())),
        ),
        test_dependencies: sorted(rockspec.test_dependencies().current_platform()),
    };

    match data.output_format {
        OutputFormat::Json => println!("{}", serde_json::to_string(&info).into_diagnostic()?),
        OutputFormat::Text => print_text(&info)?,
    }

    Ok(())
}

fn sorted<'a>(dependencies: impl IntoIterator<Item = &'a lua_dependency::Spec>) -> Vec<String> {
    let mut dependencies: Vec<String> = dependencies.into_iter().map(ToString::to_string).collect();
    dependencies.sort();
    dependencies
}

fn print_text(info: &PackageInfo) -> Result<()> {
    if let Some(installed_in) = &info.installed_in {
        println!("Installed: yes ({installed_in})");
    } else {
        println!("Installed: no");
    }

    println!("Package name: {}", info.name);
    println!("Package version: {}", info.version);
    println!();

    println!("Summary: {}", info.summary.as_deref().unwrap_or("None"));
    println!(
        "Description: {}",
        info.description.as_deref().unwrap_or("None")
    );
    println!(
        "License: {}",
        info.license
            .as_deref()
            .unwrap_or("Unknown (all rights reserved by the author)")
    );
    println!(
        "Maintainer: {}",
        info.maintainer.as_deref().unwrap_or("Unspecified")
    );
    println!("Homepage: {}", info.homepage.as_deref().unwrap_or("None"));
    if info.installed {
        if let Some(install_dir) = &info.install_dir {
            println!("Install directory: {install_dir}");
        }
        if info.modules.is_empty() {
            println!("Installed modules: none");
        } else {
            println!("Installed modules:");
            for module in &info.modules {
                println!("  {module}");
            }
        }
    }

    print_dependencies("Dependencies", &info.dependencies, info.lua.as_deref())?;
    print_section("Build dependencies", &info.build_dependencies);
    print_section("Test dependencies", &info.test_dependencies);

    Ok(())
}

fn print_dependencies(
    label: &str,
    dependencies: &[resolve::Dependency],
    lua: Option<&str>,
) -> Result<()> {
    let formatting = TreeFormatting::dir_tree(FormatCharacters::box_chars());

    println!();
    if dependencies.is_empty() && lua.is_none() {
        println!("{label}: none");
        return Ok(());
    }

    println!("{label}:");
    for dependency in dependencies {
        print_tree(&tree_node(dependency), &formatting)?;
    }
    if let Some(lua) = lua {
        print_tree(&StringTreeNode::new(format!("lua {lua}")), &formatting)?;
    }

    Ok(())
}

fn print_tree(tree: &StringTreeNode, formatting: &TreeFormatting) -> Result<()> {
    let rendered = tree.to_string_with_format(formatting).into_diagnostic()?;
    for line in rendered.lines() {
        println!("  {line}");
    }
    Ok(())
}

fn print_section(label: &str, dependencies: &[String]) {
    println!();
    if dependencies.is_empty() {
        println!("{label}: none");
    } else {
        println!("{label}:");
        for dependency in dependencies {
            println!("  {dependency}");
        }
    }
}

fn tree_node(dependency: &resolve::Dependency) -> StringTreeNode {
    let mut node = StringTreeNode::new(format!("{} {}", dependency.name, dependency.version));
    for child in &dependency.dependencies {
        node.push_node(tree_node(child));
    }
    node
}
