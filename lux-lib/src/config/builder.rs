use std::{
    collections::HashMap,
    env,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
    time::Duration,
};

use itertools::Itertools;
use serde::{Deserialize, Serialize, Serializer};
use url::Url;

use crate::{fs, lua, remote, target, tree::CustomRockLayout};

use super::{
    access_tokens::AccessToken,
    build::{self, BuildConfig},
    external_deps::ExternalDependencySearchConfig,
    verify, Config, Error, NoValidHomeDirectory,
};

const DEFAULT_LUA_MIRRORS: [&str; 3] = [
    "https://lua-mirror.lumen-labs.org",
    "https://www.lua.org/ftp",
    "https://www.tecgraf.puc-rio.br/lua/ftp",
];
const DEFAULT_USER_AGENT: &str = concat!("lux-lib/", env!("CARGO_PKG_VERSION"));

/// Incrementally builds a [`Config`] by layering configuration sources.
///
/// - Call [`Builder::default`] to start with a blank slate,
///   or call [`Builder::new`] to start from a deserialised configuration file.
/// - Populate the fields from overriding sources (e.g. CLI arguments).
/// - Finish with [`Builder::build`].
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Builder {
    /// The LuaRocks repository server to fetch rocks and rockspecs from.
    /// Default: "https://luarocks.org/".
    #[serde(
        default,
        deserialize_with = "deserialize_url",
        serialize_with = "serialize_url"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
    server: Option<Url>,
    /// Additional LuaRocks repository servers.
    #[serde(
        default,
        deserialize_with = "deserialize_url_vec",
        serialize_with = "serialize_url_vec"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<Vec<String>>"))]
    extra_servers: Option<Vec<Url>>,
    /// Additional wally package registries (git-index URLs), in addition to the
    /// official wally index.
    #[serde(
        default,
        deserialize_with = "deserialize_url_vec",
        serialize_with = "serialize_url_vec"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<Vec<String>>"))]
    extra_wally_registries: Option<Vec<Url>>,
    /// The LuaRocks server namespace to use.
    namespace: Option<String>,
    /// The Lua version to use. Default: the detected installed Lua version.
    lua_version: Option<lua::Version>,
    /// The tree in which to install rocks.
    user_tree: Option<PathBuf>,
    /// The tree to use when in a workspace.
    /// Default: a ".lux" directory in the workspace root.
    workspace_tree: Option<PathBuf>,
    /// The directory in which to install Lua if it is not found.
    lua_dir: Option<PathBuf>,
    /// The URLs from which to download Lua sources, in order of preference.
    /// Default: the official Lua FTP server, falling back to its PUC-Rio mirror.
    #[serde(
        default,
        deserialize_with = "deserialize_url_vec",
        serialize_with = "serialize_url_vec"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<Vec<String>>"))]
    lua_mirrors: Option<Vec<Url>>,
    /// The cache directory, e.g. for LuaRocks manifests.
    cache_dir: Option<PathBuf>,
    /// The data directory, in which the default user install tree resides.
    data_dir: Option<PathBuf>,
    /// A directory with locally vendored sources and rockspecs, used instead of
    /// a remote server.
    vendor_dir: Option<PathBuf>,
    /// Whether to fetch development/scm rocks. Default: `false`.
    enable_development_packages: Option<bool>,
    /// Whether to display verbose output of executed commands. Default: `false`.
    verbose: Option<bool>,
    /// Whether to disable progress bars and spinners. Default: `false`.
    no_progress: Option<bool>,
    /// Whether to skip prompts, selecting the default option. Default: `false`.
    no_prompt: Option<bool>,
    /// Timeout for network operations, in seconds. `0` disables the timeout.
    /// Default: `0`.
    #[cfg_attr(feature = "schema", schemars(with = "Option<u64>"))]
    timeout: Option<Duration>,
    /// Maximum number of parallel jobs, e.g. for downloads and installs.
    /// `0` means no limit.
    max_jobs: Option<usize>,
    /// Variable names mapped to their values. Lux substitutes these in the
    /// `lux.toml` and in rockspecs before building.
    variables: Option<HashMap<String, String>>,
    /// Access tokens for fetching sources from private hosts, mapped by host.
    /// These can also be set via the `LUX_ACCESS_TOKENS` environment variable.
    #[serde(default, skip_serializing)]
    #[cfg_attr(feature = "schema", schemars(with = "Option<HashMap<String, String>>"))]
    access_tokens: Option<HashMap<String, AccessToken>>,
    #[serde(default)]
    external_deps: ExternalDependencySearchConfig,
    #[serde(default)]
    build: BuildConfig,

    #[serde(skip)]
    entrypoint_layout: Option<Arc<dyn CustomRockLayout>>,
    /// The user agent to use when making web requests.
    /// Default: "lux/<version>" (CLI), "lux-lua/<version>" (lux-lua) or "lux-lib/<version>".
    user_agent: Option<String>,
    /// Whether to generate a ".luarc.json" on build. Default: `true`.
    generate_luarc: Option<bool>,
    /// The Lua language server configuration file name. Default: ".luarc.json".
    luarc_file_name: Option<String>,
    /// Whether to wrap installed Lua bin scripts to run with the detected or
    /// configured Lua installation. Default: `true`.
    wrap_bin_scripts: Option<bool>,
    /// Which package types to include in searches.
    package_types: Option<remote::package::kind::FilterSpec>,
    verify: Option<verify::Policy>,
    /// Whether to disable prompts for two-factor authentication (2FA) codes.
    /// Default: `false`.
    no_tfa: Option<bool>,
}

/// A builder for the lux `Config`.
impl Builder {
    /// Create a new `Builder` by deserializing from a config file
    /// if present, or otherwise by instantiating the default config.
    pub fn new() -> Result<Self, Error> {
        let config_file = Self::config_file()?;
        if config_file.is_file() {
            Self::from_file(&config_file)
        } else {
            Ok(Self::default())
        }
    }

    pub(crate) fn from_file(config_file: &Path) -> Result<Self, Error> {
        let config_file_name = config_file.to_string_lossy().to_string();
        let content = fs::sync::read_to_string(config_file)?;
        crate::project::parse_toml(&config_file_name, &content).map_err(|source| {
            Error::Deserialize {
                config_file: config_file_name,
                source,
            }
        })
    }

    /// Get the path to the lux config file.
    pub fn config_file() -> Result<PathBuf, NoValidHomeDirectory> {
        let project_dirs = directories::ProjectDirs::from("org", "lumenlabs", "lux")
            .ok_or(NoValidHomeDirectory)?;
        Ok(project_dirs.config_dir().join("config.toml").to_path_buf())
    }

    /// Whether to enable development packages
    /// Default: `false`
    pub fn dev(self, dev: Option<bool>) -> Self {
        Self {
            enable_development_packages: dev.or(self.enable_development_packages),
            ..self
        }
    }

    /// Fetch rocks/rockspecs from this luarocks server
    /// Default: `"https://luarocks.org/"`
    pub fn server(self, server: Option<Url>) -> Self {
        Self {
            server: server.or(self.server),
            ..self
        }
    }

    /// Fetch rocks/rockspecs from these servers in addition to the main server
    pub fn extra_servers(self, extra_servers: Option<Vec<Url>>) -> Self {
        Self {
            extra_servers: extra_servers.or(self.extra_servers),
            ..self
        }
    }

    /// Additional wally package registries, in addition to the official wally index
    pub fn extra_wally_registries(self, extra_wally_registries: Option<Vec<Url>>) -> Self {
        Self {
            extra_wally_registries: extra_wally_registries.or(self.extra_wally_registries),
            ..self
        }
    }

    /// The luarocks server namespace to use
    pub fn namespace(self, namespace: Option<String>) -> Self {
        Self {
            namespace: namespace.or(self.namespace),
            ..self
        }
    }

    /// The directory in which to install Lua if not found
    pub fn lua_dir(self, lua_dir: Option<PathBuf>) -> Self {
        Self {
            lua_dir: lua_dir.or(self.lua_dir),
            ..self
        }
    }

    /// The URLs from which to download Lua sources.
    pub fn lua_mirrors(self, lua_mirrors: Option<Vec<Url>>) -> Self {
        Self {
            lua_mirrors: lua_mirrors.or(self.lua_mirrors),
            ..self
        }
    }

    /// Which Lua version to use.
    /// Default: The installed Lua version, if detected
    pub fn lua_version(self, lua_version: Option<lua::Version>) -> Self {
        Self {
            lua_version: lua_version.or(self.lua_version),
            ..self
        }
    }

    /// Which tree to operate on
    pub fn user_tree(self, tree: Option<PathBuf>) -> Self {
        Self {
            user_tree: tree.or(self.user_tree),
            ..self
        }
    }

    /// Which tree to operate on when in a workspace
    /// Default: A `.lux` directory in the workspace root.
    pub fn workspace_tree(self, tree: Option<PathBuf>) -> Self {
        Self {
            workspace_tree: tree.or(self.workspace_tree),
            ..self
        }
    }

    /// Variable names, mapped to their values.
    /// Lux populates variables in the `lux.toml` and in RockSpecs
    /// with these before building.
    pub fn variables(self, variables: Option<HashMap<String, String>>) -> Self {
        Self {
            variables: variables.or(self.variables),
            ..self
        }
    }

    /// Whether to display verbose output of commands executed.
    /// Default: `false`
    pub fn verbose(self, verbose: Option<bool>) -> Self {
        Self {
            verbose: verbose.or(self.verbose),
            ..self
        }
    }

    /// Whether to disable printing progress bars and spinners
    /// Default: `false`
    pub fn no_progress(self, no_progress: Option<bool>) -> Self {
        Self {
            no_progress: no_progress.or(self.no_progress),
            ..self
        }
    }

    /// Whether to disable user prompts
    /// Default: `false`
    pub fn no_prompt(self, no_prompt: Option<bool>) -> Self {
        Self {
            no_prompt: no_prompt.or(self.no_prompt),
            ..self
        }
    }

    /// Timeout on network operations, in seconds.
    /// 0 means no timeout (wait forever).
    /// Default: 0 s
    pub fn timeout(self, timeout: Option<Duration>) -> Self {
        Self {
            timeout: timeout.or(self.timeout),
            ..self
        }
    }

    /// Maximum buffer size for parallel jobs, such as downloading rockspecs and installing rocks.
    /// 0 means no limit.
    /// Default: 0
    pub fn max_jobs(self, max_jobs: Option<usize>) -> Self {
        Self {
            max_jobs: max_jobs.or(self.max_jobs),
            ..self
        }
    }

    /// The cache directory, e.g. for luarocks manifests.
    pub fn cache_dir(self, cache_dir: Option<PathBuf>) -> Self {
        Self {
            cache_dir: cache_dir.or(self.cache_dir),
            ..self
        }
    }

    /// The data directory, in which the default user install tree resides.
    pub fn data_dir(self, data_dir: Option<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.or(self.data_dir),
            ..self
        }
    }

    /// Specifies a directory with locally vendored sources and RockSpecs.
    /// When building or installing a package with this flag,
    /// Lux will fetch sources from the <vendor-dir> instead of from a remote server.
    pub fn vendor_dir(self, vendor_dir: Option<PathBuf>) -> Self {
        Self {
            vendor_dir: vendor_dir.or(self.vendor_dir),
            ..self
        }
    }

    /// The custom layout to apply to entrypoint packages.
    pub fn entrypoint_layout(self, layout: impl CustomRockLayout + 'static) -> Self {
        Self {
            entrypoint_layout: Some(Arc::new(layout)),
            ..self
        }
    }

    /// The user agent to set when making web requests.
    /// Default: "lux-lib/<version>".
    pub fn user_agent(self, user_agent: Option<String>) -> Self {
        Self {
            user_agent: user_agent.or(self.user_agent),
            ..self
        }
    }

    /// Whether to generate a `.luarc.json` on build.
    /// Default: `true`
    pub fn generate_luarc(self, generate: Option<bool>) -> Self {
        Self {
            generate_luarc: generate.or(self.generate_luarc),
            ..self
        }
    }

    /// Lua runtime configuration file name
    /// Default: `.luarc.json`
    pub fn luarc_file_name(self, file: Option<String>) -> Self {
        Self {
            luarc_file_name: file.or(self.luarc_file_name),
            ..self
        }
    }

    /// Whether to wrap installed Lua bin scripts to be executed with
    /// the detected or configured Lua installation.
    /// Setting this to `false` disables wrapping globally.
    /// If set to `true`, individual rocks can still disable wrapping of their own bin scripts.
    /// Default: `true`.
    pub fn wrap_bin_scripts(self, generate: Option<bool>) -> Self {
        Self {
            wrap_bin_scripts: generate.or(self.generate_luarc),
            ..self
        }
    }

    pub fn verify(self, verify: Option<verify::Policy>) -> Self {
        Self {
            verify: verify.or(self.verify),
            ..self
        }
    }

    /// Whether to disable prompts for two-factor authentication (2FA) codes.
    /// Default: `false`.
    pub fn no_tfa(self, tfa: Option<bool>) -> Self {
        Self {
            no_tfa: tfa.or(self.no_tfa),
            ..self
        }
    }

    /// The command prefix with which to wrap all build commands.
    ///
    /// If set, every command spawned by the build backends (`make`, `cmake`,
    /// `rust-mlua`, `command`, and `luarocks`) is invoked as
    /// `runner + [command, arguments...]`.
    ///
    /// If unset, no wrapping is performed.
    ///
    /// # Examples
    ///
    /// Use [`bubblewrap`](https://github.com/containers/bubblewrap) to run
    /// builds in a sandbox with read-only access to the rest of the
    /// filesystem (Linux):
    ///
    /// ```toml
    /// [build]
    /// runner = [
    ///     "bwrap",
    ///     "--ro-bind", "/", "/",
    ///     "--dev-bind", "/dev", "/dev",
    ///     "--proc", "/proc",
    ///     "--bind", "/tmp", "/tmp",
    ///     "--bind", "/home/user/.cache/lux", "/home/user/.cache/lux",
    ///     "--bind", "/home/user/.local/share/lux", "/home/user/.local/share/lux",
    ///     "--unshare-net",
    ///     "--new-session",
    /// ]
    /// ```
    ///
    /// Or use `sandbox-exec` with a seatbelt profile (macOS):
    ///
    /// ```text
    /// (version 1)
    /// (deny default)
    /// (allow file-read*)
    /// (allow process*)
    /// (allow sysctl-read)
    /// (allow file-write* (subpath "/tmp") (subpath "/Users/user/Library/Caches/lux") (subpath "/Users/user/.local/share/lux"))
    /// ```
    ///
    /// ```toml
    /// [build]
    /// runner = ["sandbox-exec", "-f", "/Users/user/sandbox.sb"]
    /// ```
    ///
    /// The writable directories must cover the places lux writes to during a
    /// build: the temporary build directory (a tempfile, usually under
    /// `/tmp`), the install tree (under the data directory), and cache
    /// directories used by the various build backends.
    pub fn build_runner(self, runner: Option<Vec<String>>) -> Self {
        Self {
            build: BuildConfig {
                runner: runner.unwrap_or(self.build.runner),
                ..self.build
            },
            ..self
        }
    }

    /// The build profile to use when compiling packages.
    /// Default: [`BuildProfile::Release`], if not set by [`Self::default_build_profile`].
    pub fn build_profile(self, profile: Option<build::Profile>) -> Self {
        Self {
            build: BuildConfig {
                profile: profile.or(self.build.profile),
                ..self.build
            },
            ..self
        }
    }

    /// set the default build profile to use when compiling packages.
    pub fn default_build_profile(self, profile: build::Profile) -> Self {
        Self {
            build: BuildConfig {
                profile: self.build.profile.or(Some(profile)),
                ..self.build
            },
            ..self
        }
    }

    /// Merge with another [`Builder`]. The other one takes precedence.
    pub fn merge(self, other: Self) -> Self {
        Self {
            server: other.server.or(self.server),
            extra_servers: other.extra_servers.or(self.extra_servers),
            extra_wally_registries: other.extra_wally_registries.or(self.extra_wally_registries),
            namespace: other.namespace.or(self.namespace),
            lua_version: other.lua_version.or(self.lua_version),
            user_tree: other.user_tree.or(self.user_tree),
            workspace_tree: other.workspace_tree.or(self.workspace_tree),
            lua_dir: other.lua_dir.or(self.lua_dir),
            lua_mirrors: other.lua_mirrors.or(self.lua_mirrors),
            cache_dir: other.cache_dir.or(self.cache_dir),
            data_dir: other.data_dir.or(self.data_dir),
            vendor_dir: other.vendor_dir.or(self.vendor_dir),
            enable_development_packages: other
                .enable_development_packages
                .or(self.enable_development_packages),
            verbose: other.verbose.or(self.verbose),
            no_progress: other.no_progress.or(self.no_progress),
            no_prompt: other.no_prompt.or(self.no_prompt),
            timeout: other.timeout.or(self.timeout),
            max_jobs: other.max_jobs.or(self.max_jobs),
            variables: other.variables.or(self.variables),
            access_tokens: other.access_tokens.or(self.access_tokens),
            external_deps: other.external_deps,
            build: BuildConfig {
                profile: other.build.profile.or(self.build.profile),
                ..other.build
            },
            entrypoint_layout: other.entrypoint_layout.or(self.entrypoint_layout),
            user_agent: other.user_agent.or(self.user_agent),
            generate_luarc: other.generate_luarc.or(self.generate_luarc),
            luarc_file_name: other.luarc_file_name.or(self.luarc_file_name),
            wrap_bin_scripts: other.wrap_bin_scripts.or(self.wrap_bin_scripts),
            package_types: other.package_types.or(self.package_types),
            verify: other.verify.or(self.verify),
            no_tfa: other.no_tfa.or(self.no_tfa),
        }
    }

    #[tracing::instrument(level = "trace")]
    pub fn build(self) -> Result<Config, Error> {
        let data_dir = self.data_dir.unwrap_or(Config::default_data_path());
        let cache_dir = self.cache_dir.unwrap_or(Config::default_cache_path());
        let user_tree = self.user_tree.unwrap_or(data_dir.join("tree"));

        let lua_version = self.lua_version.or(lua::detect::installed_version());

        let verify = self.verify.unwrap_or_default();
        let mut package_types = self.package_types.unwrap_or_default();
        verify.restrict_package_types(&mut package_types);

        Ok(normalise_base_urls(Config {
            enable_development_packages: self.enable_development_packages.unwrap_or(false),
            server: self.server.unwrap_or_else(|| unsafe {
                Url::parse("https://luarocks.org/").unwrap_unchecked()
            }),
            extra_servers: self.extra_servers.unwrap_or_default(),
            extra_wally_registries: self.extra_wally_registries.unwrap_or_default(),
            namespace: self.namespace,
            lua_dir: self.lua_dir,
            lua_mirrors: self.lua_mirrors.unwrap_or_else(default_lua_mirrors),
            lua_version,
            user_tree,
            workspace_tree: self.workspace_tree,
            verbose: self.verbose.unwrap_or(false),
            no_progress: self.no_progress.unwrap_or(false),
            no_prompt: self.no_prompt.unwrap_or(false),
            timeout: self.timeout.unwrap_or_else(|| Duration::from_secs(0)),
            max_jobs: match self.max_jobs.unwrap_or_else(|| {
                std::thread::available_parallelism().map_or(1, |available| available.get())
            }) {
                0 => usize::MAX,
                max_jobs => max_jobs,
            },
            variables: default_variables()
                .chain(self.variables.unwrap_or_default())
                .collect(),
            access_tokens: self.access_tokens.unwrap_or_default(),
            external_deps: self.external_deps,
            build: self.build,
            entrypoint_layout: self.entrypoint_layout,
            cache_dir,
            data_dir,
            vendor_dir: self.vendor_dir,
            user_agent: self.user_agent.unwrap_or(DEFAULT_USER_AGENT.into()),
            generate_luarc: self.generate_luarc.unwrap_or(true),
            luarc_file_name: self
                .luarc_file_name
                .unwrap_or_else(|| ".luarc.json".to_string()),
            wrap_bin_scripts: self.wrap_bin_scripts.unwrap_or(true),
            package_types,
            verify,
            no_tfa: self.no_tfa.unwrap_or(false),
            https_client_cache: OnceLock::new(),
            http_client_cache: OnceLock::new(),
        }))
    }
}

/// Useful for printing the current config
impl From<Config> for Builder {
    fn from(value: Config) -> Self {
        Builder {
            enable_development_packages: Some(value.enable_development_packages),
            server: Some(value.server),
            extra_servers: Some(value.extra_servers),
            extra_wally_registries: Some(value.extra_wally_registries),
            namespace: value.namespace,
            lua_dir: value.lua_dir,
            lua_mirrors: Some(value.lua_mirrors),
            lua_version: value.lua_version,
            user_tree: Some(value.user_tree),
            workspace_tree: value.workspace_tree,
            verbose: Some(value.verbose),
            no_progress: Some(value.no_progress),
            no_prompt: Some(value.no_prompt),
            timeout: Some(value.timeout),
            max_jobs: if value.max_jobs == usize::MAX {
                None
            } else {
                Some(value.max_jobs)
            },
            variables: Some(value.variables),
            access_tokens: Some(value.access_tokens),
            cache_dir: Some(value.cache_dir),
            data_dir: Some(value.data_dir),
            vendor_dir: value.vendor_dir,
            external_deps: value.external_deps,
            build: value.build,
            entrypoint_layout: value.entrypoint_layout,
            user_agent: Some(value.user_agent),
            generate_luarc: Some(value.generate_luarc),
            luarc_file_name: Some(value.luarc_file_name),
            wrap_bin_scripts: Some(value.wrap_bin_scripts),
            package_types: Some(value.package_types),
            verify: Some(value.verify),
            no_tfa: Some(value.no_tfa),
        }
    }
}

fn default_variables() -> impl Iterator<Item = (String, String)> {
    let cflags = env::var("CFLAGS").unwrap_or(target::default_cflags().into());
    let ldflags = env::var("LDFLAGS").unwrap_or("".into());
    let default_cc = if cfg!(target_env = "msvc") {
        "cl"
    } else {
        "cc"
    };
    let default_ld = if cfg!(target_env = "msvc") {
        "link"
    } else {
        "ld"
    };
    let cc = env::var("CC").unwrap_or(default_cc.into());
    let ld = env::var("LD").unwrap_or(default_ld.into());
    vec![
        ("MAKE".into(), "make".into()),
        ("CMAKE".into(), "cmake".into()),
        ("LIB_EXTENSION".into(), target::c_dylib_extension().into()),
        ("OBJ_EXTENSION".into(), target::c_obj_extension().into()),
        ("CFLAGS".into(), cflags),
        ("LDFLAGS".into(), ldflags),
        ("CC".into(), cc),
        ("LD".into(), ld),
        ("LIBFLAG".into(), target::default_libflag().into()),
    ]
    .into_iter()
}

fn default_lua_mirrors() -> Vec<Url> {
    DEFAULT_LUA_MIRRORS
        .into_iter()
        .map(|mirror| unsafe { Url::parse(mirror).unwrap_unchecked() })
        .collect()
}

fn normalise_base_url(mut url: Url) -> Url {
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    url
}

fn normalise_base_urls(mut config: Config) -> Config {
    config.server = normalise_base_url(config.server);
    config.extra_servers = config
        .extra_servers
        .into_iter()
        .map(normalise_base_url)
        .collect();
    config.lua_mirrors = config
        .lua_mirrors
        .into_iter()
        .map(normalise_base_url)
        .collect();
    config
}

fn deserialize_url<'de, D>(deserializer: D) -> Result<Option<Url>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = Option::<String>::deserialize(deserializer)?;
    s.map(|s| Url::parse(&s).map_err(serde::de::Error::custom))
        .transpose()
}

fn serialize_url<S>(url: &Option<Url>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match url {
        Some(url) => serializer.serialize_some(url.as_str()),
        None => serializer.serialize_none(),
    }
}

fn deserialize_url_vec<'de, D>(deserializer: D) -> Result<Option<Vec<Url>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = Option::<Vec<String>>::deserialize(deserializer)?;
    s.map(|v| {
        v.into_iter()
            .map(|s| Url::parse(&s).map_err(serde::de::Error::custom))
            .try_collect()
    })
    .transpose()
}

fn serialize_url_vec<S>(urls: &Option<Vec<Url>>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match urls {
        Some(urls) => {
            let url_strings: Vec<String> = urls.iter().map(|url| url.to_string()).collect();
            serializer.serialize_some(&url_strings)
        }
        None => serializer.serialize_none(),
    }
}
