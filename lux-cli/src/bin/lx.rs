use std::io::IsTerminal;

use std::time::Duration;

use clap::{
    builder::{Resettable, StyledStr},
    CommandFactory, FromArgMatches,
};
use lux_cli::{
    add,
    args::Preset,
    build, check, config,
    debug::{self, Debug},
    dist::{self, Dist},
    doc, download, exec, fetch, format, generate_lockfile, generate_rockspec, info, install,
    install_lua, install_rock, install_rockspec, lint, list, outdated, pack, path, pin, progress,
    project, purge, remove, run, run_lua, search, shell, sync, test, uninstall, unpack, update,
    upload::{self},
    util, vendor, which, Cli, Commands,
};
use lux_lib::lockfile::PinnedState::{Pinned, Unpinned};

use miette::{IntoDiagnostic, MietteHandlerOpts, Result};
use tracing::{span::Id, Subscriber};
use tracing_indicatif::span_ext::IndicatifSpanExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{
    layer::{Context, SubscriberExt},
    registry::LookupSpan,
    Layer,
};

use lux_cli::utils::error::clap_to_miette;

const DEFAULT_USER_AGENT: &str = concat!("lux/", env!("CARGO_PKG_VERSION"));

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<()> {
    restore_appimage_original_working_directory()?;
    miette::set_hook(Box::new(|_| {
        Box::new(
            MietteHandlerOpts::new()
                .terminal_links(true)
                .unicode(true)
                .context_lines(3)
                .tab_width(4)
                .break_words(true)
                .with_cause_chain()
                .build(),
        )
    }))?;
    let cli = match parse_cli() {
        Ok(cli) => cli,
        Err(err) => {
            if !err.use_stderr() {
                let _ = err.print();
                return Ok(());
            }

            // Print help pages manually so that colour is preserved.
            if matches!(
                err.kind(),
                clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            ) {
                let _ = err.print();
                return Err(miette::miette!("not enough arguments supplied"));
            }

            match clap_to_miette(err) {
                Ok(report) => return Err(report),
                Err(text) => {
                    print!("{text}");
                    return Err(miette::miette!("not enough arguments supplied"));
                }
            }
        }
    };

    let preset = cli.preset.or_else(|| cli.nvim.then_some(Preset::Nvim));

    let lua_version = cli
        .lua_version
        .or_else(|| preset.and_then(Preset::lua_version))
        .or_else(|| cli.command.lua_version());

    let mut config_builder = cli
        .command
        .config()?
        .dev(Some(cli.dev))
        .extra_servers(cli.extra_servers)
        .generate_luarc(cli.no_luarc.then_some(false))
        .wrap_bin_scripts(Some(!cli.no_wrap_bin))
        .lua_dir(cli.lua_dir)
        .lua_version(lua_version)
        .namespace(cli.namespace)
        .cache_dir(cli.cache_dir)
        .data_dir(cli.data_dir)
        .vendor_dir(cli.vendor_dir)
        .server(cli.server)
        .timeout(
            cli.timeout
                .map(|duration| Duration::from_secs(duration as u64)),
        )
        .max_jobs(cli.max_jobs)
        .user_tree(cli.tree.clone())
        .workspace_tree(cli.tree)
        .variables(
            cli.variables
                .map(|variables| variables.into_iter().collect()),
        )
        .verbose(Some(cli.verbose))
        .no_progress(Some(cli.no_progress))
        .no_prompt(Some(cli.no_prompt))
        .user_agent(Some(cli.user_agent.unwrap_or(DEFAULT_USER_AGENT.into())))
        .no_tfa(Some(cli.no_tfa))
        .build_profile(cli.profile);

    if let Some(preset) = preset {
        config_builder = preset.apply(config_builder);
    }

    let config = config_builder.build()?;

    if !cli.allow_root && !ci_env::is_ci() && running_as_root() {
        return Err(miette::miette!(
            help = "installing rocks with root privileges is dangerous. Pass `--allow-root` to bypass this check (not recommended)",
            "refusing to run Lux with elevated privileges (root/administrator)"
        ));
    }

    if config.verbose() {
        std::env::set_var("CC_ENABLE_DEBUG_OUTPUT", "1");
    }

    let fmt_filter = if config.verbose() {
        tracing_subscriber::filter::EnvFilter::new("debug")
    } else {
        tracing_subscriber::filter::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::filter::EnvFilter::new("warn"))
    };

    let fmt_layer = tracing_subscriber::fmt::layer::<tracing_subscriber::Registry>()
        .with_target(false)
        .with_writer(std::io::stderr)
        .with_filter(fmt_filter.clone());

    if config.no_progress() || !std::io::stderr().is_terminal() {
        tracing_subscriber::registry().with(fmt_layer).init();
    } else {
        let indicatif_layer = progress::IndicatifLayer::new()
            .with_progress_style(
                indicatif::ProgressStyle::with_template(
                    "{spinner} {span_child_prefix}{span_name} {{{span_fields}}}",
                )
                .into_diagnostic()?
                .tick_chars("🌑🌒🌓🌔🌕🌖🌗🌘"),
            )
            .with_tick_settings(tracing_indicatif::TickSettings {
                term_draw_hz: 20,
                default_tick_interval: Some(Duration::from_millis(165)),
                footer_tick_interval: Some(Duration::from_millis(165)),
                ..Default::default()
            });
        let fmt_layer = tracing_subscriber::fmt::layer::<tracing_subscriber::Registry>()
            .with_target(false)
            .with_writer(indicatif_layer.get_stderr_writer())
            .with_filter(fmt_filter);
        let span_fmt_filter_level = if config.verbose() { "trace" } else { "info" };
        let indicatif_layer = indicatif_layer.with_filter(
            tracing_subscriber::filter::EnvFilter::new(span_fmt_filter_level),
        );
        tracing_subscriber::registry()
            .with(fmt_layer)
            .with(ProgressStyleTemplateLayer {})
            .with(indicatif_layer)
            .init();
    }

    if cli.nvim {
        tracing::warn!("The `--nvim` flag is deprecated. Use `--preset nvim` instead.");
    }

    match cli.command {
        Commands::Check(check_args) => check::check(check_args, config).await?,
        Commands::Search(search_data) => search::search(search_data, config).await?,
        Commands::Download(download_data) => download::download(download_data, config).await?,
        Commands::Debug(debug) => match debug {
            Debug::FetchRemote(unpack_data) => fetch::fetch_remote(unpack_data, config).await?,
            Debug::Unpack(unpack_data) => unpack::unpack(unpack_data, config).await?,
            Debug::UnpackRemote(unpack_data) => unpack::unpack_remote(unpack_data, config).await?,
            Debug::Project(debug_project) => project::debug_project(debug_project)?,
            Debug::Toolchains(tool_args) => debug::toolchains::check_toolchains(tool_args)?,
        },
        Commands::Dist(dist_data) => match dist_data {
            Dist::FlatArchive(archive) => dist::dist_archive(archive, config).await?,
            Dist::Bin(bin) => dist::bin(bin, config).await?,
        },
        Commands::New(project_data) => {
            project::write_project_rockspec(project_data, config).await?
        }
        Commands::Build(build_data) => {
            build::build(build_data, config).await?;
        }
        Commands::List(list_data) => list::list_installed(list_data, config)?,
        Commands::Lua(run_lua) => run_lua::run_lua(run_lua, config).await?,
        Commands::Install(install_data) => install::install(install_data, config).await?,
        Commands::InstallRockspec(install_data) => {
            install_rockspec::install_rockspec(install_data, config).await?
        }
        Commands::InstallRock(install_data) => {
            install_rock::install_rock(install_data, config).await?
        }
        Commands::Outdated(outdated) => outdated::outdated(outdated, config).await?,
        Commands::InstallLua => install_lua::install_lua(config).await?,
        Commands::Fmt(fmt_args) => format::format(fmt_args, config)?,
        Commands::Purge => purge::purge(config).await?,
        Commands::Remove(remove_args) => remove::remove(remove_args, config).await?,
        Commands::Exec(run_args) => exec::exec(run_args, config).await?,
        Commands::Test(test) => test::test(test, config).await?,
        Commands::Update(update_args) => update::update(update_args, config).await?,
        Commands::Info(info_data) => info::info(info_data, config).await?,
        Commands::Lint(lint_args) => lint::lint(lint_args, config).await?,
        Commands::Path(path_data) => path::path(path_data, config).await?,
        Commands::Pin(pin_data) => pin::set_pinned_state(pin_data, config, Pinned).await?,
        Commands::Unpin(pin_data) => pin::set_pinned_state(pin_data, config, Unpinned).await?,
        Commands::Upload(upload_data) => upload::upload(upload_data, config).await?,
        Commands::Add(add_data) => add::add(add_data, config).await?,
        Commands::Config(config_cmd) => config::config(config_cmd, config)?,
        Commands::Doc(doc_args) => doc::doc(doc_args, config).await?,
        Commands::Pack(pack_args) => pack::pack(pack_args, config).await?,
        Commands::Uninstall(uninstall_data) => uninstall::uninstall(uninstall_data, config).await?,
        Commands::Util(util) => util::util(util, config).await?,
        Commands::Vendor(vendor_args) => vendor::vendor(vendor_args, config).await?,
        Commands::Which(which_args) => which::which(which_args, config)?,
        Commands::Run(run_args) => run::run(run_args, config).await?,
        Commands::GenerateRockspec(data) => generate_rockspec::generate_rockspec(data).await?,
        Commands::GenerateLockfile => generate_lockfile::generate_lockfile(config).await?,
        Commands::Shell(data) => shell::shell(data, config).await?,
        Commands::Sync(sync_args) => sync::sync(sync_args, config).await?,
    }
    Ok(())
}

fn parse_cli() -> Result<Cli, clap::Error> {
    let mut cmd = normalize_help(Cli::command());
    let mut matches = cmd.try_get_matches_from_mut(std::env::args_os())?;
    Cli::from_arg_matches_mut(&mut matches)
}

fn normalize_help(cmd: clap::Command) -> clap::Command {
    fn stripped(text: Option<&StyledStr>) -> Resettable<StyledStr> {
        text.map(|text| text.to_string().replace("{n} ", "{n}").into())
            .map_or(Resettable::Reset, Resettable::Value)
    }

    let about = stripped(cmd.get_about());
    let long_about = stripped(cmd.get_long_about());
    cmd.about(about)
        .long_about(long_about)
        .mut_args(|arg| {
            let help = stripped(arg.get_help());
            let long_help = stripped(arg.get_long_help());
            arg.help(help).long_help(long_help)
        })
        .mut_subcommands(normalize_help)
}

/// Whether the current process is running with root/administrator privileges.
fn running_as_root() -> bool {
    #[cfg(unix)]
    {
        rustix::process::geteuid().is_root()
    }
    #[cfg(windows)]
    {
        check_elevation::is_elevated().unwrap_or(false)
    }
    #[cfg(not(any(unix, windows)))]
    {
        false
    }
}

fn restore_appimage_original_working_directory() -> Result<()> {
    if std::env::var_os("APPIMAGE").is_some() {
        if let Some(owd) = std::env::var_os("OWD") {
            std::env::set_current_dir(owd).into_diagnostic()?;
        }
    }
    Ok(())
}

/// Checks if the current span has any fields, and if it doesn't, sets the template to exclude them
struct ProgressStyleTemplateLayer {}

impl<S> Layer<S> for ProgressStyleTemplateLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_enter(&self, id: &Id, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id) {
            if span.fields().is_empty() {
                if let Ok(style) =
                    &indicatif::ProgressStyle::with_template("{span_child_prefix}{span_name}")
                {
                    tracing::Span::current().pb_set_style(style);
                }
            }
        }
    }
}
