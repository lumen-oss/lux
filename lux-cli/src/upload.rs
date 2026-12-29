use lux_lib::package;
use lux_lib::rockspec;
use std::path::{Path, PathBuf};

use clap::Args;
use itertools::Itertools;
use lux_lib::{
    config::Config,
    package::db::PackageDB,
    project::Project,
    rockspec::Rockspec,
    upload::{Mode, PreparedRockspec, ProjectUpload, RockspecUpload, TestInstall},
    workspace::Workspace,
};

use miette::{miette, IntoDiagnostic, Result};

use crate::args::OutputFormat;

#[cfg(feature = "gpgme")]
use lux_lib::upload::SignatureProtocol;

#[derive(Args)]
pub struct Upload {
    /// The protocol to use when signing upload artefacts
    #[cfg(feature = "gpgme")]
    #[arg(long, default_value_t)]
    sign_protocol: SignatureProtocol,

    /// Package to upload.
    #[arg(short, long, visible_short_alias = 'p')]
    pub(crate) package: Option<package::Name>,

    /// Path to a `.rockspec` file to upload.{n}
    /// If not set, uploads the current project or workspace.
    #[arg(value_name = "PATH", conflicts_with = "package", value_parser = ensure_rockspec)]
    pub(crate) path: Option<PathBuf>,

    /// Print what would be uploaded, without uploading.
    #[arg(long)]
    dry_run: bool,

    /// Install the package into a temporary directory first, and only upload it if that succeeds.{n}
    /// This downloads the source that the rockspec points to, so it must already be published.
    #[arg(long)]
    test_install: bool,

    /// The output format.
    #[arg(long, default_value = "text", value_enum, ignore_case = true)]
    output_format: OutputFormat,

    /// Code to use for two-factor authentication (2FA).{n}
    /// It is recommended to enable 2FA for luarocks uploads (see https://luarocks.org/settings/two-factor-auth).{n}
    /// Lux can also generate a TOTP code if you expose your luarocks.org 2FA secret via the 'LUAROCKS_2FA_SECRET' environment variable.{n}
    #[arg(short, long, visible_short_alias = 'c')]
    tfa_code: Option<String>,
}

pub async fn upload(data: Upload, config: Config) -> Result<()> {
    let mode = upload_mode(&data);

    if let Some(path) = data.path.as_deref() {
        let report = upload_rockspec(path, &data, &config, mode).await?;
        if matches!(mode, Mode::DryRun) {
            print_dry_run(&[report], &config, &data.output_format)?;
        }
        return Ok(());
    }

    let workspace = Workspace::current_or_err()?;
    let projects: Vec<&Project> = match &data.package {
        Some(package) => vec![workspace.select_member(package)?],
        None => workspace.members().into_iter().collect(),
    };

    // 2FA codes are short-lived, so this has to happen before asking for one.
    if data.test_install {
        let rockspecs = projects
            .iter()
            .map(|project| remote_rockspec(project))
            .try_collect()?;
        test_install(rockspecs, &config).await?;
    }

    let package_db = PackageDB::from_config(&config).await?;
    let tfa_code = tfa_code_from_args_or_secret(&data, &config)?;
    let mut reports = Vec::new();
    for project in projects {
        let project_upload = ProjectUpload::new()
            .project(project)
            .config(&config)
            .maybe_tfa_code(tfa_code.clone())
            .package_db(&package_db)
            .mode(mode);

        #[cfg(feature = "gpgme")]
        let project_upload = project_upload.sign_protocol(data.sign_protocol.clone());

        reports.push(project_upload.upload_to_luarocks().await?);
    }

    if matches!(mode, Mode::DryRun) {
        print_dry_run(&reports, &config, &data.output_format)?;
    }
    Ok(())
}

async fn upload_rockspec(
    path: &Path,
    data: &Upload,
    config: &Config,
    mode: Mode,
) -> Result<PreparedRockspec> {
    let content = tokio::fs::read_to_string(path).await.into_diagnostic()?;
    let rockspec = rockspec::lua::Remote::new(&content)?;
    if data.test_install {
        test_install(vec![rockspec.clone()], config).await?;
    }
    let tfa_code = tfa_code_from_args_or_secret(data, config)?;

    let upload = RockspecUpload::new()
        .rockspec(&rockspec)
        .config(config)
        .maybe_tfa_code(tfa_code)
        .mode(mode);

    #[cfg(feature = "gpgme")]
    let upload = upload.sign_protocol(data.sign_protocol.clone());

    Ok(upload.upload_to_luarocks().await?)
}

/// The rockspec that would be uploaded for a project, except for its specrev,
/// which depends on what is already on the server.
fn remote_rockspec(project: &Project) -> Result<rockspec::lua::Remote> {
    let content = project
        .toml()
        .into_remote(None)?
        .to_lua_remote_rockspec_string()?;
    Ok(rockspec::lua::Remote::new(&content)?)
}

async fn test_install(rockspecs: Vec<rockspec::lua::Remote>, config: &Config) -> Result<()> {
    TestInstall::new()
        .rockspecs(rockspecs)
        .config(config)
        .install()
        .await?;
    Ok(())
}

fn tfa_code_from_args_or_secret(data: &Upload, config: &Config) -> Result<Option<String>> {
    match &data.tfa_code {
        Some(code) => Ok(Some(code.to_owned())),
        None => match std::env::var("LUAROCKS_2FA_SECRET") {
            Ok(secret) => {
                let secret = base32::CROCKFORD
                    .decode(&secret)
                    .map_err(|_| totp_rs::SecretParseError::ParseBase32)
                    .into_diagnostic()?;
                let totp = totp_rs::Builder::new()
                    .with_algorithm(totp_rs::Algorithm::SHA1)
                    .with_digits(6)
                    .with_skew(1)
                    .with_step_duration(30)
                    .with_secret(secret)
                    .build()
                    .into_diagnostic()?;
                Ok(Some(totp.generate_current().to_string()))
            }
            Err(_) => {
                if config.no_prompt() || config.no_tfa() {
                    Ok(None)
                } else {
                    let code = inquire::Password::new("Enter your 2FA code:")
                        .without_confirmation()
                        .prompt()
                        .into_diagnostic()?;
                    Ok(Some(code))
                }
            }
        },
    }
}

fn ensure_rockspec(s: &str) -> Result<PathBuf, miette::Report> {
    let path = PathBuf::from(s);

    if path.extension().and_then(|ext| ext.to_str()) != Some("rockspec") {
        return Err(miette!(
            help = "pass a path to a '.rockspec' file",
            "'{}' is not a rockspec",
            path.display()
        ));
    }

    if !path.is_file() {
        return Err(miette!("rockspec '{}' does not exist", path.display()));
    }

    Ok(path)
}

fn upload_mode(data: &Upload) -> Mode {
    if data.dry_run {
        Mode::DryRun
    } else {
        Mode::Upload
    }
}

fn print_dry_run(
    reports: &[PreparedRockspec],
    config: &Config,
    output_format: &OutputFormat,
) -> Result<()> {
    match output_format {
        OutputFormat::Text => {
            for report in reports {
                println!(
                    "Dry run: would upload {} {} to {}",
                    report.package,
                    report.version,
                    config.server()
                );
                println!();
                println!("{}", report.content);
            }
        }
        OutputFormat::Json => {
            let reports = reports
                .iter()
                .map(|report| {
                    serde_json::json!({
                        "package": report.package.to_string(),
                        "version": report.version.to_string(),
                        "server": config.server().to_string(),
                        "rockspec": &report.content,
                    })
                })
                .collect::<Vec<_>>();
            println!("{}", serde_json::to_string(&reports).into_diagnostic()?);
        }
    }

    Ok(())
}
