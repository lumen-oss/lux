use build::BuildConfig;
use directories::ProjectDirs;
use external_deps::ExternalDependencySearchConfig;

use miette::Diagnostic;
use reqwest::Client;
use std::ffi::OsStr;
use std::{
    collections::HashMap,
    env,
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::Duration,
};
use thiserror::Error;
use tokio::process::Command;
use url::Url;

use crate::config::access_tokens::AccessToken;
use crate::fs;
use crate::lua;
use crate::project::TomlDeError;
use crate::remote;
use crate::tree::{self, CustomRockLayout, Tree};
use crate::variables::GetVariableError;
use crate::variables::HasVariables;

pub mod access_tokens;
pub mod build;
mod builder;
pub mod external_deps;
pub mod verify;

pub use builder::Builder;

const DEV_PATH: &str = "dev/";

#[derive(Error, Debug, Diagnostic)]
#[error("could not find a valid home directory")]
#[diagnostic(
    code(lux_lib::no_home_directory),
    help("this usually means you're running Lux in a managed environment like LDAP or a live session.")
)]
pub struct NoValidHomeDirectory;

/// The resolved configuration for a Lux session.
/// Can be constructed via [`Builder`], which supports layering multiple
/// configuration sources (config file, CLI flags, environment variables).
#[derive(Debug, Clone)]
pub struct Config {
    enable_development_packages: bool,
    server: Url,
    extra_servers: Vec<Url>,
    extra_wally_registries: Vec<Url>,
    namespace: Option<String>,
    lua_dir: Option<PathBuf>,
    lua_mirrors: Vec<Url>,
    lua_version: Option<lua::Version>,
    user_tree: PathBuf,
    workspace_tree: Option<PathBuf>,
    verbose: bool,
    /// Don't display progress bars
    no_progress: bool,
    /// Skip prompts (choosing the default choice)
    no_prompt: bool,
    timeout: Duration,
    max_jobs: usize,
    variables: HashMap<String, String>,
    access_tokens: HashMap<String, AccessToken>,
    external_deps: ExternalDependencySearchConfig,

    build: BuildConfig,
    entrypoint_layout: Option<Arc<dyn CustomRockLayout>>,

    cache_dir: PathBuf,
    data_dir: PathBuf,
    vendor_dir: Option<PathBuf>,

    user_agent: String,

    generate_luarc: bool,
    luarc_file_name: String,
    wrap_bin_scripts: bool,
    package_types: remote::package::kind::FilterSpec,
    verify: verify::Policy,
    no_tfa: bool,

    https_client_cache: OnceLock<Client>,
    http_client_cache: OnceLock<Client>,
}

impl Config {
    /// Lux application directories
    pub(crate) fn project_dirs() -> Result<ProjectDirs, NoValidHomeDirectory> {
        directories::ProjectDirs::from("org", "lumenlabs", "lux")
            .filter(|_| Self::home_dir_exists())
            .ok_or(NoValidHomeDirectory)
    }

    fn home_dir_exists() -> bool {
        directories::BaseDirs::new().is_some_and(|base| base.home_dir().is_dir())
    }

    /// Lux cache directory
    fn default_cache_path() -> PathBuf {
        match Config::project_dirs() {
            Ok(project_dirs) => project_dirs.cache_dir().to_path_buf(),
            Err(_) => Self::fallback_data_dir("cache"),
        }
    }

    /// Lux data directory
    fn default_data_path() -> PathBuf {
        match Config::project_dirs() {
            Ok(project_dirs) => project_dirs.data_local_dir().to_path_buf(),
            Err(_) => Self::fallback_data_dir("data"),
        }
    }

    /// Fallback data directory used when no valid home directory can be determined.
    fn fallback_data_dir(subdir: &str) -> PathBuf {
        let path = std::env::temp_dir().join("lux").join(subdir);
        tracing::warn!(
            "no valid home directory found; falling back to `{}`",
            path.display()
        );
        path
    }

    /// Create a copy of this config for the specified Lua version
    pub fn with_lua_version(self, lua_version: lua::Version) -> Self {
        Self {
            lua_version: Some(lua_version),
            ..self
        }
    }

    /// Create a copy of this config with the specified install tree
    pub fn with_tree(self, tree: PathBuf) -> Self {
        Self {
            user_tree: tree,
            ..self
        }
    }

    /// Create a copy of this config with the specified workspace tree root
    pub fn with_workspace_tree(self, tree: Option<PathBuf>) -> Self {
        Self {
            workspace_tree: tree,
            ..self
        }
    }

    /// The luarocks repository server
    pub fn server(&self) -> &Url {
        &self.server
    }

    /// Additional luarocks repository servers
    pub fn extra_servers(&self) -> &Vec<Url> {
        self.extra_servers.as_ref()
    }

    /// Additional wally package registries (git-index URLs), in addition to the
    /// official wally index.
    pub fn extra_wally_registries(&self) -> &Vec<Url> {
        self.extra_wally_registries.as_ref()
    }

    /// Enabled luarocks repository servers that provide dev/scm rocks
    pub fn enabled_dev_servers(&self) -> Result<Vec<Url>, Error> {
        let mut enabled_dev_servers = Vec::new();
        if self.enable_development_packages {
            let config_file = Builder::config_file()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            enabled_dev_servers.push(self.server().join(DEV_PATH).map_err(|source| {
                Error::UrlParseError {
                    source,
                    help: Some(format!("check the `server` URL in {config_file}")),
                }
            })?);
            for server in self.extra_servers() {
                enabled_dev_servers.push(server.join(DEV_PATH).map_err(|source| {
                    Error::UrlParseError {
                        source,
                        help: Some(format!("check the `extra_servers` URLs in {config_file}")),
                    }
                })?);
            }
        }
        Ok(enabled_dev_servers)
    }

    /// The luarocks server namespace to use
    pub fn namespace(&self) -> Option<&String> {
        self.namespace.as_ref()
    }

    /// The directory in which to install Lua{n} if not found
    pub fn lua_dir(&self) -> Option<&PathBuf> {
        self.lua_dir.as_ref()
    }

    /// The URLs from which to download Lua sources, in order of preference.
    pub fn lua_mirrors(&self) -> &[Url] {
        &self.lua_mirrors
    }

    // TODO(vhyrro): Remove `Version::from(&config)` and keep this only.
    pub fn lua_version(&self) -> Option<&lua::Version> {
        self.lua_version.as_ref()
    }

    /// The tree in which to install rocks.
    /// If installing packages for a project, use `Project::tree` instead.
    pub fn user_tree(&self, version: lua::Version) -> Result<Tree, tree::Error> {
        Tree::new(self.user_tree.clone(), version, self)
    }

    /// The detached workspace tree root, if set.
    pub fn workspace_tree(&self) -> Option<&PathBuf> {
        self.workspace_tree.as_ref()
    }

    /// Whether to display verbose output of commands executed
    pub fn verbose(&self) -> bool {
        self.verbose
    }

    /// Whether to disable printing progress bars and spinners
    pub fn no_progress(&self) -> bool {
        self.no_progress
    }

    /// Whether to skip prompts, selecting the default option
    pub fn no_prompt(&self) -> bool {
        self.no_prompt
    }

    /// Timeout on network operations, in seconds.
    /// 0 means no timeout (wait forever).
    pub fn timeout(&self) -> &Duration {
        &self.timeout
    }

    /// Maximum buffer size for parallel jobs, such as downloading rockspecs and installing rocks.
    /// 0 means no limit.
    pub fn max_jobs(&self) -> usize {
        self.max_jobs
    }

    /// Command to use for running `make` builds
    pub fn make_cmd(&self) -> String {
        match self.variables.get("MAKE") {
            Some(make) => make.clone(),
            None => "make".into(),
        }
    }

    /// Command to use for running `cmake` builds
    pub fn cmake_cmd(&self) -> String {
        match self.variables.get("CMAKE") {
            Some(cmake) => cmake.clone(),
            None => "cmake".into(),
        }
    }

    /// Construct a [`Command`] for the given program and arguments,
    /// wrapped in the configured [`BuildConfig::runner`], if any.
    ///
    /// If no runner is configured, this is equivalent to
    /// `Command::new(program).args(args)`.
    pub(crate) fn wrapped_command<P, A>(&self, program: P, args: A) -> Command
    where
        P: AsRef<OsStr>,
        A: IntoIterator,
        A::Item: AsRef<OsStr>,
    {
        if self.build.runner.is_empty() {
            let mut cmd = Command::new(program);
            cmd.args(args);
            cmd
        } else {
            let runner = &self.build.runner;
            let mut cmd = Command::new(&runner[0]);
            cmd.args(&runner[1..]).arg(program).args(args);
            cmd
        }
    }

    /// The build profile to use when compiling packages.
    pub(crate) fn build_profile(&self) -> build::Profile {
        self.build
            .profile
            .as_ref()
            .cloned()
            .unwrap_or(build::Profile::Release)
    }

    /// Variable names, mapped to their values.
    /// Lux populates variables in the `lux.toml` and in RockSpecs
    /// with these before building.
    pub fn variables(&self) -> &HashMap<String, String> {
        &self.variables
    }

    /// The access token configured for the given host, if any.
    /// Precedence: the `LUX_ACCESS_TOKENS` environment variable, then the
    /// `[access_tokens]` section of the config file, then the `GITHUB_TOKEN`
    /// environment variable for `github.com`.
    pub fn access_token(&self, host: &str) -> Option<AccessToken> {
        access_tokens::env_access_tokens()
            .get(host)
            .cloned()
            .or_else(|| self.access_tokens.get(host).cloned())
            .or_else(|| {
                (host == "github.com")
                    .then(|| env::var("GITHUB_TOKEN").ok())
                    .flatten()
                    .map(|raw| AccessToken::from(raw.as_str()))
            })
    }

    pub fn external_deps(&self) -> &ExternalDependencySearchConfig {
        &self.external_deps
    }

    /// The custom layout applied to entrypoint packages, if any.
    pub fn entrypoint_layout(&self) -> Option<&Arc<dyn CustomRockLayout>> {
        self.entrypoint_layout.as_ref()
    }

    /// The Lux cache directory
    pub fn cache_dir(&self) -> &PathBuf {
        &self.cache_dir
    }

    /// The Lux data directory
    pub fn data_dir(&self) -> &PathBuf {
        &self.data_dir
    }

    /// Specifies a directory with locally vendored sources and RockSpecs.
    /// When building or installing a package with this flag,
    /// Lux will fetch sources from the <vendor-dir> instead of from a remote server.
    pub fn vendor_dir(&self) -> Option<&PathBuf> {
        self.vendor_dir.as_ref()
    }

    /// The user agent to use when making web requests.
    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// Returns a pre-configured HTTPS-only client.
    pub fn https_client(&self) -> Result<&Client, reqwest::Error> {
        self.cached_client(true)
    }

    /// Returns a pre-configured HTTP client.
    /// Used in tests and to fetch sources, which may have HTTP URLs.
    pub(crate) fn http_client(&self) -> Result<&Client, reqwest::Error> {
        self.cached_client(false)
    }

    fn cached_client(&self, https_only: bool) -> Result<&Client, reqwest::Error> {
        let cache = if https_only {
            &self.https_client_cache
        } else {
            &self.http_client_cache
        };
        if let Some(client) = cache.get() {
            return Ok(client);
        }
        let client = self.build_client(https_only)?;
        Ok(cache.get_or_init(|| client))
    }

    fn build_client(&self, https_only: bool) -> Result<Client, reqwest::Error> {
        let mut builder = Client::builder();
        // Allow HTTP requests in tests to support mock HTTP servers
        if https_only && !cfg!(test) {
            builder = builder.https_only(true);
        }
        if !self.timeout().is_zero() {
            let timeout = *self.timeout();
            builder = builder.connect_timeout(timeout).read_timeout(timeout);
        }
        builder.user_agent(self.user_agent()).build()
    }

    /// Whether to generate a `.luarc.json` on build.
    pub fn generate_luarc(&self) -> bool {
        self.generate_luarc
    }

    // Lua runtime configuration file name
    pub fn luarc_file_name(&self) -> &str {
        &self.luarc_file_name
    }

    /// Whether to wrap installed Lua bin scripts to be executed with
    /// the detected or configured Lua installation.
    /// If `true`, individual rocks can still disable wrapping of their own bin scripts.
    pub fn wrap_bin_scripts(&self) -> bool {
        self.wrap_bin_scripts
    }

    /// Filter specification for package types to include in searches.
    pub fn package_types(&self) -> &remote::package::kind::FilterSpec {
        &self.package_types
    }

    /// Whether and how to verify signatures of downloaded rockspecs and rocks.
    pub fn verify(&self) -> verify::Policy {
        self.verify
    }

    /// Whether to disable prompts for two-factor authentication (2FA) codes.
    pub fn no_tfa(&self) -> bool {
        self.no_tfa
    }
}

impl HasVariables for Config {
    #[tracing::instrument(level = "trace")]
    fn get_variable(&self, input: &str) -> Result<Option<String>, GetVariableError> {
        Ok(self.variables.get(input).cloned())
    }
}

#[derive(Error, Debug, Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Fs(#[from] fs::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    NoValidHomeDirectory(#[from] NoValidHomeDirectory),
    #[error("error parsing {config_file}")]
    Deserialize {
        config_file: String,
        #[diagnostic_source]
        source: TomlDeError,
    },
    #[error("error parsing URL: {source}")]
    UrlParseError {
        source: url::ParseError,
        #[help]
        help: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use httptest::{
        matchers::request,
        responders::{delay_and_then, status_code},
        Expectation, Server,
    };

    use super::*;

    #[tokio::test]
    async fn wrapped_command_without_runner() {
        let echo = which::which("echo").unwrap();
        let config = Builder::default().build().unwrap();
        let output = config
            .wrapped_command(&echo, ["hello", "world"])
            .output()
            .await
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "hello world"
        );
    }

    #[tokio::test]
    async fn configured_timeout_is_applied() {
        let server = Server::run();
        server.expect(
            Expectation::matching(request::method_path("GET", "/"))
                .respond_with(delay_and_then(Duration::from_secs(5), status_code(200))),
        );
        let config = Builder::new()
            .unwrap()
            .timeout(Some(Duration::from_millis(100)))
            .build()
            .unwrap();
        let error = config
            .http_client()
            .unwrap()
            .get(server.url_str("/"))
            .send()
            .await
            .unwrap_err();
        assert!(error.is_timeout());
    }

    #[tokio::test]
    async fn wrapped_command_prepends_runner_argv() {
        let echo = which::which("echo").unwrap();
        let config = Builder::default()
            .build_runner(Some(vec![echo.to_string_lossy().into(), "--prefix".into()]))
            .build()
            .unwrap();
        let output = config
            .wrapped_command("world", Vec::<String>::new())
            .output()
            .await
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "--prefix world"
        );
    }

    #[test]
    fn base_urls_resolve_relative_paths() {
        let config = Builder::default()
            .server(Some(Url::parse("https://example.com/texrocks").unwrap()))
            .extra_servers(Some(vec![
                Url::parse("https://example.com/texrocks").unwrap()
            ]))
            .build()
            .unwrap();

        assert_eq!(
            config.server().join("manifest-5.1.zip").unwrap().as_str(),
            "https://example.com/texrocks/manifest-5.1.zip"
        );
        assert_eq!(
            config.extra_servers()[0]
                .join("manifest-5.1.zip")
                .unwrap()
                .as_str(),
            "https://example.com/texrocks/manifest-5.1.zip"
        );

        let rebuilt = Builder::from(config.clone()).build().unwrap();
        assert_eq!(rebuilt.server(), config.server());
        assert_eq!(rebuilt.extra_servers(), config.extra_servers());
    }

    #[test]
    fn lua_mirrors_are_treated_as_base_urls() {
        let config = Builder::default()
            .lua_mirrors(Some(vec![Url::parse("https://example.com/lua").unwrap()]))
            .build()
            .unwrap();
        assert_eq!(
            config.lua_mirrors()[0]
                .join("lua-5.4.9.tar.gz")
                .unwrap()
                .as_str(),
            "https://example.com/lua/lua-5.4.9.tar.gz"
        );
    }

    #[test]
    fn debug_redacts_access_tokens() {
        let config: Config =
            toml::from_str::<Builder>("[access_tokens]\n\"github.com\" = \"supersecret\"\n")
                .unwrap()
                .build()
                .unwrap();
        let debug = format!("{config:?}");
        assert!(!debug.contains("supersecret"));
        assert!(debug.contains("access_tokens"));
    }

    #[test]
    fn external_deps_prefixes_default_empty() {
        let config = toml::from_str::<Builder>(
            "[external_deps]\nlib_subdirs = [\"lib/x86_64-linux-gnu\"]\n",
        )
        .unwrap()
        .build()
        .unwrap();
        assert!(config.external_deps().prefixes.is_empty());
        assert_eq!(
            config.external_deps().lib_subdirs,
            vec![PathBuf::from("lib/x86_64-linux-gnu")]
        );
    }

    #[test]
    fn require_verification_disables_binary_package_types() {
        let config = Builder::default()
            .verify(Some(verify::Policy::Require))
            .build()
            .unwrap();
        assert!(!config.package_types().binary);

        let config = Builder::default()
            .verify(Some(verify::Policy::Warn))
            .build()
            .unwrap();
        assert!(config.package_types().binary);
    }

    #[test]
    fn verify_is_parsed_from_toml() {
        let config = toml::from_str::<Builder>("verify = \"warn\"")
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(config.verify(), verify::Policy::Warn);
    }
}
