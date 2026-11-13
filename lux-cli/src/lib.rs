use lux_workspace_hack as _;

use crate::{
    args::{PackageOrRockspec, Preset},
    dist::{Bin, Dist, FlatArchive},
    format::Fmt,
    project::NewProject,
    util::Util,
};
use lux_lib::package;
use miette::Result;
use std::error::Error;
use std::io::IsTerminal;
use std::path::PathBuf;

use add::Add;
use build::Build;
use check::Check;
use clap::{
    builder::styling::{AnsiColor, Styles},
    Parser, Subcommand,
};
use config::ConfigCmd;
use debug::Debug;
use doc::Doc;
use download::Download;
use exec::Exec;
use generate_rockspec::GenerateRockspec;
use info::Info;
use install::Install;
use install_rockspec::InstallRockspec;
use lint::Lint;
use list::ListCmd;
use lux_lib::{lua, workspace::Workspace};
use miette::IntoDiagnostic;
use outdated::Outdated;
use pack::Pack;
use path::Path;
use pin::ChangePin;
use remove::Remove;
use run::Run;
use run_lua::RunLua;
use search::Search;
use shell::Shell;
use strum::IntoEnumIterator;
use sync::SyncProject;
use test::Test;
use uninstall::Uninstall;
use update::Update;
use upload::Upload;
use url::Url;
use vendor::Vendor;
use which::Which;

pub mod add;
pub mod args;
pub mod build;
pub mod check;
pub mod config;
pub mod debug;
pub mod dist;
pub mod doc;
pub mod download;
pub mod exec;
pub mod fetch;
pub mod format;
pub mod generate_lockfile;
pub mod generate_rockspec;
pub mod info;
pub mod install;
pub mod install_lua;
pub mod install_rockspec;
pub mod lint;
pub mod list;
pub mod outdated;
pub mod pack;
pub mod path;
pub mod pin;
pub mod progress;
pub mod project;
pub mod purge;
pub mod remove;
pub mod run;
pub mod run_lua;
pub mod search;
pub mod shell;
pub mod sync;
pub mod test;
pub mod uninstall;
pub mod unpack;
pub mod update;
pub mod upload;
pub mod util;
pub mod utils;
pub mod vendor;
pub mod which;
pub mod workspace;

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Cyan.on_default());

/// A luxurious package manager for Lua.
#[derive(Parser)]
#[command(
    author,
    version,
    about,
    long_about = None,
    arg_required_else_help = true,
    styles = STYLES
)]
pub struct Cli {
    /// Enable the sub-repositories in luarocks servers for rockspecs of in-development versions.
    #[arg(long)]
    pub dev: bool,

    /// Fetch rocks/rockspecs from this server (takes priority over config file).
    #[arg(long, global = true, value_name = "server")]
    pub server: Option<Url>,

    /// Fetch rocks/rockspecs from these servers in addition to the main server{n}
    /// (overrides any entries in the config file).
    #[arg(long, global = true, value_name = "extra-server")]
    pub extra_servers: Option<Vec<Url>>,

    /// Specify the luarocks server namespace to use.
    #[arg(long, global = true, value_name = "namespace")]
    pub namespace: Option<String>,

    /// Specify the directory in which to install Lua if not found.
    #[arg(long, global = true, value_name = "prefix")]
    pub lua_dir: Option<PathBuf>,

    /// Which Lua installation to use.{n}
    /// Valid versions are: '5.1', '5.2', '5.3', '5.4', '5.5', 'jit' and 'jit52'.{n}
    /// If not set, Lux will attempt to detect the Lua version:{n}
    ///   - From the current project, if it has an exact Lua version requirement.{n}
    ///   - From the Lua installation that is available on the PATH.
    #[arg(long, global = true, value_name = "ver")]
    pub lua_version: Option<lua::Version>,

    /// Which tree to operate on.{n}
    /// In a workspace, this can be used to specify a detached workspace tree.
    #[arg(long, global = true, value_name = "tree")]
    pub tree: Option<PathBuf>,

    /// Specifies the cache directory, e.g. for luarocks manifests.
    #[arg(long, global = true, value_name = "cache-dir")]
    pub cache_dir: Option<PathBuf>,

    /// Specifies the data directory,{n}
    /// in which the default user install tree resides{n}
    /// (e.g. ~/.local/share/lux).
    #[arg(long, global = true, value_name = "data-dir")]
    pub data_dir: Option<PathBuf>,

    /// Specifies a directory with locally vendored sources and RockSpecs.{n}
    /// When building or installing a package with this flag,{n}
    /// Lux will fetch sources from the <vendor-dir> instead of from a remote server.
    #[arg(long, value_name = "vendor-dir")]
    pub vendor_dir: Option<PathBuf>,

    /// Override config variables.{n}
    /// Example: `lx -v "LUA=/path/to/lua" ...`
    #[arg(long, global = true, value_name = "variable", visible_short_alias = 'v', value_parser = parse_key_val::<String, String>)]
    pub variables: Option<Vec<(String, String)>>,

    /// The build profile to use when compiling packages.{n}
    /// Default: `release`.
    #[arg(long, global = true, value_enum, value_name = "profile")]
    pub profile: Option<lux_lib::config::build::Profile>,

    /// Display verbose output of commands executed, enabling DEBUG logs.{n}
    /// To enable TRACE logs, set RUST_LOG=trace.
    #[arg(long, global = true)]
    pub verbose: bool,

    /// Don't print any progress bars or spinners.
    #[arg(long, global = true)]
    pub no_progress: bool,

    /// Skip prompts, selecting the default option.{n}
    /// Prompting is enabled by default in terminal/TTY environments.
    #[arg(
        long,
        global = true,
        default_value_t = !std::io::stdin().is_terminal(),
    )]
    pub no_prompt: bool,

    /// Configure Lux for a specific environment.{n}
    /// Valid presets are: 'nvim', 'rojo'.
    #[arg(long, global = true, value_enum, value_name = "preset")]
    pub preset: Option<Preset>,

    /// [DEPRECATED] Configure lux for installing Neovim packages.{n}
    /// Use `--preset nvim` instead.
    #[arg(long, global = true, conflicts_with = "preset")]
    pub nvim: bool,

    /// Disable prompts for two-factor authentication (2FA) codes.{n}
    /// It is strongly recommended to enable 2FA instead
    /// see (https://luarocks.org/settings/two-factor-auth).
    #[arg(long, global = true)]
    pub no_tfa: bool,

    /// How to verify signatures of downloaded rockspecs and rocks.{n}
    /// The signer's public key must be in your GPG keyring.
    #[arg(long, global = true, value_enum, value_name = "policy")]
    pub verify_policy: Option<lux_lib::config::verify::Policy>,

    /// Allow Lux to run as root (linux) or Administrator (windows).
    #[arg(long, global = true)]
    pub allow_root: bool,

    /// Timeout on network operations, in seconds.{n}
    /// 0 means no timeout (wait forever). Default is 0.
    #[arg(long, global = true, value_name = "seconds")]
    pub timeout: Option<usize>,

    /// Maximum buffer size for parallel jobs, such as downloading rockspecs and installing rocks.
    /// 0 means no limit. Default is 0.
    #[arg(long, global = true, visible_short_alias = 'j')]
    pub max_jobs: Option<usize>,

    /// Do not generate or update a `.luarc.json` file when building{n}
    /// a project.
    #[arg(long, global = true)]
    pub no_luarc: bool,

    /// Do not wrap Lua `bin` scripts.
    #[arg(long, global = true)]
    pub no_wrap_bin: bool,

    /// The user agent to set when making web requests.
    /// Default is "lux/<version>"
    #[arg(long, global = true)]
    pub user_agent: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a dependency to the current project.
    Add(Add),
    /// Build/compile a project.
    Build(Build),
    /// [EXPERIMENTAL]{n}
    /// Type check the current project based on EmmyLua/LuaCATS annotations.{n}
    /// Respects `.emmyrc.json` and `.luarc.json` files in the project directory.
    Check(Check),
    /// Interact with the lux configuration.
    #[command(subcommand, arg_required_else_help = true)]
    Config(ConfigCmd),
    /// Internal commands for debugging Lux itself.
    #[command(subcommand, arg_required_else_help = true)]
    Debug(Debug),
    /// Distribute a Lux project.
    #[command(subcommand, arg_required_else_help = true)]
    Dist(Dist),
    /// Show documentation for an installed rock.
    Doc(Doc),
    /// Download a specific rock file from a luarocks server.
    #[command(arg_required_else_help = true)]
    Download(Download),
    /// Formats the codebase with stylua.
    Fmt(Fmt),
    /// Generate a rockspec file from a project.
    GenerateRockspec(GenerateRockspec),
    /// Generate a lockfile for the current project without installing its dependencies.
    GenerateLockfile,
    /// Show metadata for any rock.
    Info(Info),
    /// Install a rock for use on the system.
    #[command(arg_required_else_help = true)]
    Install(Install),
    /// Install a local rockspec for use on the system.
    #[command(arg_required_else_help = true)]
    InstallRockspec(InstallRockspec),
    /// Manually install and manage Lua headers for various Lua versions.
    InstallLua,
    /// Lint the current project using `luacheck`.
    Lint(Lint),
    /// List currently installed rocks.
    List(ListCmd),
    /// Run lua, with the `LUA_PATH` and `LUA_CPATH` set to the specified lux tree.
    Lua(RunLua),
    /// Create a new Lua project.
    New(NewProject),
    /// List outdated rocks.
    Outdated(Outdated),
    /// Create a packed rock for distribution, packing sources or binaries.
    Pack(Pack),
    /// Return the currently configured package path.
    Path(Path),
    /// Pin an existing rock, preventing any updates to the package.
    Pin(ChangePin),
    /// Remove all installed rocks from a tree.
    Purge,
    /// Remove a rock from the current project's lux.toml dependencies.
    Remove(Remove),
    /// Run the current project with the provided arguments.
    Run(Run),
    /// Execute a command that has been installed with lux.
    /// If the command is not found, a package named after the command
    /// will be installed.
    Exec(Exec),
    /// Query the luarocks servers.
    Search(Search),
    /// Run the test suite in the current project directory.{n}
    /// Lux supports the following test backends, specified by the `[test]` table in the lux.toml:{n}
    /// {n}
    ///   - busted:{n}
    ///     {n}
    ///     https://lunarmodules.github.io/busted/{n}
    ///     {n}
    ///     Example:{n}
    ///     {n}
    ///     ```toml{n}
    ///     [test]{n}
    ///     type = "busted"{n}
    ///     flags = [ ] # Optional CLI flags to pass to busted{n}
    ///     ```{n}
    ///     {n}
    ///     `lx test` will default to using `busted` if no test backend is specified and:{n}
    ///         * there is a `.busted` file in the project root{n}
    ///         * or `busted` is one of the `test_dependencies`).{n}
    /// {n}
    ///   - busted-nlua:{n}:
    ///     {n}
    ///     A build backend for running busted tests with Neovim as the Lua interpreter.
    ///     Used for testing Neovim plugins.
    ///     {n}
    ///     Example:{n}
    ///     {n}
    ///     ```toml{n}
    ///     [test]{n}
    ///     type = "busted-nlua"{n}
    ///     flags = [ ] # Optional CLI flags to pass to busted{n}
    ///     ```{n}
    ///     {n}
    ///     `lx test` will default to using `busted-nlua` if no test backend is specified and:{n}
    ///         * there is a `.busted` file in the project root{n}
    ///         * or `busted` and `nlua` are `test_dependencies`.{n}
    /// {n}
    ///   - command:{n}
    ///     {n}
    ///     Name/file name of a shell command that will run the test suite.{n}
    ///     Example:{n}
    ///     {n}
    ///     ```toml{n}
    ///     [test]{n}
    ///     type = "command"{n}
    ///     command = "make"{n}
    ///     flags = [ "test" ]{n}
    ///     ```{n}
    ///     {n}
    ///   - script:{n}
    ///     {n}
    ///     Relative path to a Lua script that will run the test suite.{n}
    ///     Example:{n}
    ///     {n}
    ///     ```toml{n}
    ///     [test]{n}
    ///     type = "script"{n}
    ///     script = "tests.lua" # Expects a tests.lua file in the project root{n}
    ///     flags = [ ] # Optional arguments passed to the test script{n}
    ///     ```{n}
    Test(Test),
    /// Uninstall a rock from the system.
    Uninstall(Uninstall),
    /// Unpins an existing rock, allowing updates to alter the package.
    Unpin(ChangePin),
    /// Updates all rocks in a project.
    Update(Update),
    /// Generate a Lua rockspec for a Lux project and upload it to the public luarocks repository.{n}
    /// You can specify a source template for release and dev packages in the lux.toml.{n}
    /// {n}
    /// Example:{n}
    /// {n}
    /// ```toml{n}
    /// [source]{n}
    /// url = "https://host.com/owner/$(PACKAGE)/refs/tags/$(REF).zip"{n}
    /// dev = "git+https://host.com/owner/$(PACKAGE).git"{n}
    /// ```{n}
    /// {n}
    /// You can use the following variables in the source template:{n}
    /// {n}
    ///  - $(PACKAGE): The package name.{n}
    ///  - $(VERSION): The package version.{n}
    ///  - $(REF): The git tag or revision (if in a git repository).{n}
    ///  - You may also specify environment variables with `$(<VAR_NAME>)`.{n}
    /// {n}
    /// If the `version` is not set in the lux.toml, lux will search the current
    /// commit for SemVer tags and if found, will use it to generate the package version.
    Upload(Upload),
    /// Infrequently used commands such as for generating shell completions and man pages.
    #[command(subcommand, arg_required_else_help = true)]
    Util(Util),
    /// Vendor the dependencies of a project or RockSpec locally.
    /// When building or installing a package with the `--vendor-dir` option{n}
    /// or the `[vendor_dir]` config option, Lux will fetch sources from the <vendor-dir>{n}
    /// instead of from a remote server.
    Vendor(Vendor),
    /// Tell which file corresponds to a given module name.
    Which(Which),
    /// Spawns an interactive shell with PATH, LUA_PATH, LUA_CPATH and LUA_INIT set.
    Shell(Shell),
    /// Synchronize the project tree with the current lux.toml,{n}
    /// ensuring all packages are installed correctly.
    Sync(SyncProject),
}

impl Commands {
    /// For workspace commands, try to determine the project's Lua version.
    ///
    /// Returns [`None`]:
    /// - if the project does not have an exact Lua version
    /// - if there is more than one project an no `--package` has been specified
    /// - if the command is not a project command
    /// - if the workspace cannot be loaded
    pub fn lua_version(&self) -> Option<lua::Version> {
        match self {
            Self::Add(Add { package, .. })
            | Self::Build(Build { package, .. })
            | Self::Fmt(Fmt { package, .. })
            | Self::Upload(Upload { package, .. })
            | Self::GenerateRockspec(GenerateRockspec { package, .. })
            | Self::Pin(ChangePin { package, .. })
            | Self::Unpin(ChangePin { package, .. })
            | Self::Remove(Remove { package, .. })
            | Self::Test(Test { package, .. })
            | Self::Update(Update { package, .. })
            | Self::Run(Run {
                build: Build { package, .. },
                ..
            }) => project_lua_version(package),
            Self::Dist(d) => match d {
                Dist::Bin(Bin { package, .. }) => project_lua_version(package),
                Dist::FlatArchive(FlatArchive {
                    package_or_rockspec,
                    ..
                }) => match package_or_rockspec {
                    Some(PackageOrRockspec::Package(p)) => {
                        project_lua_version(&Some(p.name().clone()))
                    }
                    Some(PackageOrRockspec::RockSpec(_)) => None,
                    None => project_lua_version(&None),
                },
            },
            Self::Pack(Pack {
                package_or_rockspec,
            }) => match package_or_rockspec {
                Some(PackageOrRockspec::Package(p)) => project_lua_version(&Some(p.name().clone())),
                Some(PackageOrRockspec::RockSpec(_)) => None,
                None => project_lua_version(&None),
            },
            | Self::Debug(Debug::Project(_)) => project_lua_version(&None),
            // workspace commands without a --package flag
            Self::Check(_)
            | Self::Exec(_)
            | Self::Info(_)
            | Self::Lua(_)
            | Self::Lint(_)
            | Self::Outdated(_)
            | Self::Path(_)
            | Self::Shell(_)
            | Self::GenerateLockfile
            | Self::Sync(_)
            | Self::Vendor(_) => {
                project_lua_version(&None)
            },
            | Self::New(_)
            // non-project commands
            | Self::Config(_)
            | Self::Util(_)
            | Self::Debug(Debug::Unpack(_))
            | Self::Debug(Debug::FetchRemote(_))
            | Self::Debug(Debug::UnpackRemote(_))
            | Self::Debug(Debug::Toolchains(_))
            | Self::Doc(_)
            | Self::Download(_)
            | Self::Install(_)
            | Self::InstallRockspec(_)
            | Self::InstallLua
            | Self::List(_)
            | Self::Purge
            | Self::Search(_)
            | Self::Uninstall(_)
            | Self::Which(_) => None,
        }
    }

    /// Load the user [`lux_lib::config::Builder`], merged with the workspace-local [`lux_lib::config::Builder`],
    /// if present and running a workspace command.
    pub fn config(&self) -> Result<lux_lib::config::Builder> {
        let config = lux_lib::config::Builder::new()?;
        if let Some(workspace) = self.workspace()? {
            let config = if let Some(workspace_config) = workspace.config()? {
                config.merge(workspace_config)
            } else {
                config
            };
            if let Self::Dist(_) = self {
                Ok(config)
            } else {
                Ok(config.default_build_profile(lux_lib::config::build::Profile::Dev))
            }
        } else {
            Ok(config)
        }
    }

    /// For commands that can operate on a workspace, load the current workspace, if present.
    fn workspace(&self) -> Result<Option<Workspace>> {
        match self {
            Self::Add(_)
            | Self::Build(_)
            | Self::Fmt(_)
            | Self::Upload(_)
            | Self::GenerateRockspec(_)
            | Self::Pin(_)
            | Self::Unpin(_)
            | Self::Remove(_)
            | Self::Test(_)
            | Self::Update(_)
            | Self::Check(_)
            | Self::Exec(_)
            | Self::Info(_)
            | Self::Lua(_)
            | Self::Lint(_)
            | Self::Outdated(_)
            | Self::Path(_)
            | Self::Shell(_)
            | Self::GenerateLockfile
            | Self::Sync(_)
            | Self::Config(_)
            | Self::Vendor(_)
            | Self::New(_)
            | Self::Run(_)
            | Self::Dist(Dist::Bin(_))
            | Self::Dist(Dist::FlatArchive(FlatArchive {
                package_or_rockspec: Some(PackageOrRockspec::Package(_)),
                ..
            }))
            | Self::Dist(Dist::FlatArchive(FlatArchive {
                package_or_rockspec: None,
                ..
            }))
            | Self::Pack(Pack {
                package_or_rockspec: Some(PackageOrRockspec::Package(_)),
            })
            | Self::Pack(Pack {
                package_or_rockspec: None,
            })
            | Self::Debug(Debug::Project(_)) => Workspace::current().into_diagnostic(),
            // non-project commands
            Self::Debug(Debug::Unpack(_))
            | Self::Debug(Debug::FetchRemote(_))
            | Self::Debug(Debug::UnpackRemote(_))
            | Self::Debug(Debug::Toolchains(_))
            | Self::Dist(Dist::FlatArchive(FlatArchive {
                package_or_rockspec: Some(PackageOrRockspec::RockSpec(_)),
                ..
            }))
            | Self::Pack(Pack {
                package_or_rockspec: Some(PackageOrRockspec::RockSpec(_)),
            })
            | Self::Util(_)
            | Self::Doc(_)
            | Self::Download(_)
            | Self::Install(_)
            | Self::InstallRockspec(_)
            | Self::InstallLua
            | Self::List(_)
            | Self::Purge
            | Self::Search(_)
            | Self::Uninstall(_)
            | Self::Which(_) => Ok(None),
        }
    }
}

/// Parse a key=value pair.
fn parse_key_val<T, U>(s: &str) -> Result<(T, U), Box<dyn Error + Send + Sync + 'static>>
where
    T: std::str::FromStr,
    T::Err: Error + Send + Sync + 'static,
    U: std::str::FromStr,
    U::Err: Error + Send + Sync + 'static,
{
    let pos = s
        .find('=')
        .ok_or_else(|| format!("invalid KEY=value: no `=` found in `{s}`"))?;
    Ok((s[..pos].parse()?, s[pos + 1..].parse()?))
}

fn project_lua_version(pkg: &Option<package::Name>) -> Option<lua::Version> {
    let current_workspace = Workspace::current().ok().flatten()?;
    let project = current_workspace.single_member_or_select(pkg).ok()?;
    let lua = project.toml().lua()?;
    let mut matches = lua::Version::iter().filter(|v| {
        !matches!(v, lua::Version::LuaJIT | lua::Version::LuaJIT52) && lua.matches(&v.as_version())
    });
    let version = matches.next()?;
    if matches.next().is_none() {
        Some(version)
    } else {
        None
    }
}
