# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [0.55.13](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.12...lux-lsp-v0.55.13) `lux-lsp` - 2026-12-28

### Other
- update Cargo.lock dependencies

## [0.79.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.79.2...lux-lib-v0.79.3) `lux-lib` - 2026-12-28

### Dependencies
- *(deps)* bump git2 to 0.22 ([#2352](https://github.com/lumen-oss/lux/pull/2352))

## [0.55.13](https://github.com/lumen-oss/lux/compare/v0.55.12...v0.55.13) `lux-cli` - 2026-12-28

### Added
- *(pack)* print newline in done message ([#2346](https://github.com/lumen-oss/lux/pull/2346))

## [0.55.12](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.11...lux-lsp-v0.55.12) `lux-lsp` - 2026-12-25

### Other
- update Cargo.lock dependencies

## [0.79.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.79.1...lux-lib-v0.79.2) `lux-lib` - 2026-12-25

### Fixed
- *(install)* include auto-detected binaries in rock manifest ([#2344](https://github.com/lumen-oss/lux/pull/2344))

## [0.55.12](https://github.com/lumen-oss/lux/compare/v0.55.11...v0.55.12) `lux-cli` - 2026-12-25

### Fixed
- *(pack)* package requested name and error if not installed ([#2342](https://github.com/lumen-oss/lux/pull/2342))

## [0.55.11](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.10...lux-lsp-v0.55.11) `lux-lsp` - 2026-12-24

### Other
- update Cargo.lock dependencies

## [0.79.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.79.0...lux-lib-v0.79.1) `lux-lib` - 2026-12-24

### Fixed
- *(pack)* don't treat non-binary scripts as platform-specific ([#2338](https://github.com/lumen-oss/lux/pull/2338))

### Other
- update luau ([#2319](https://github.com/lumen-oss/lux/pull/2319))

## [0.55.11](https://github.com/lumen-oss/lux/compare/v0.55.10...v0.55.11) `lux-cli` - 2026-12-24

### Other
- update Cargo.toml dependencies

## [0.55.10](https://github.com/lumen-oss/lux/compare/v0.55.9...v0.55.10) `lux-cli` - 2026-12-15

### Fixed
- don't enforce true|false for --no-prompt flag ([#2309](https://github.com/lumen-oss/lux/pull/2309))

## [0.55.9](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.8...lux-lsp-v0.55.9) `lux-lsp` - 2026-12-14

### Other
- updated the following local packages: lux-lib

## [0.55.8](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.7...lux-lsp-v0.55.8) `lux-lsp` - 2026-12-14

### Other
- update Cargo.lock dependencies

## [0.79.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.78.2...lux-lib-v0.79.0) `lux-lib` - 2026-12-14

### Fixed
- *(layout/nvim)* [**breaking**] create layouts for transitive dependencies but exclude `plugin/`

## [0.78.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.78.1...lux-lib-v0.78.2) `lux-lib` - 2026-12-14

### Added
- *(lib)* add PackageDB::list_all
- *(cli)* print package dependencies in lx info

### Other
- update luau ([#2286](https://github.com/lumen-oss/lux/pull/2286))

## [0.55.9](https://github.com/lumen-oss/lux/compare/v0.55.8...v0.55.9) `lux-cli` - 2026-12-14

### Other
- updated the following local packages: lux-lib

## [0.55.8](https://github.com/lumen-oss/lux/compare/v0.55.7...v0.55.8) `lux-cli` - 2026-12-14

### Added
- *(search)* interactive package browsing
- *(cli)* support output formats in lx info
- *(cli)* print package dependencies in lx info

## [0.55.7](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.6...lux-lsp-v0.55.7) `lux-lsp` - 2026-12-13

### Other
- updated the following local packages: lux-lib

## [0.78.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.78.0...lux-lib-v0.78.1) `lux-lib` - 2026-12-13

### Fixed
- *(tree)* link unwrapped binaries into the tree bin

## [0.55.7](https://github.com/lumen-oss/lux/compare/v0.55.6...v0.55.7) `lux-cli` - 2026-12-13

### Other
- updated the following local packages: lux-lib

## [0.55.6](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.5...lux-lsp-v0.55.6) `lux-lsp` - 2026-12-11

### Other
- update Cargo.lock dependencies

## [0.78.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.77.1...lux-lib-v0.78.0) `lux-lib` - 2026-12-11

### Added
- *(transactions)* file locks
- basic transactions
- [**breaking**] symlink Tree's `bin/` directory

## [0.55.6](https://github.com/lumen-oss/lux/compare/v0.55.5...v0.55.6) `lux-cli` - 2026-12-11

### Added
- *(transactions)* file locks

## [0.55.5](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.4...lux-lsp-v0.55.5) `lux-lsp` - 2026-12-08

### Other
- update Cargo.lock dependencies

## [0.77.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.77.0...lux-lib-v0.77.1) `lux-lib` - 2026-12-08

### Other
- update luau ([#2277](https://github.com/lumen-oss/lux/pull/2277))

## [0.55.5](https://github.com/lumen-oss/lux/compare/v0.55.4...v0.55.5) `lux-cli` - 2026-12-08

### Fixed
- *(sync)* ensure test dependencies install with the correct lua version ([#2282](https://github.com/lumen-oss/lux/pull/2282))

## [0.55.4](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.3...lux-lsp-v0.55.4) `lux-lsp` - 2026-12-05

### Other
- update Cargo.lock dependencies

## [0.77.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.76.0...lux-lib-v0.77.0) `lux-lib` - 2026-12-05

### Fixed
- *(rockspec)* [**breaking**] install `lib` modules in their module directory ([#2275](https://github.com/lumen-oss/lux/pull/2275))

## [0.55.4](https://github.com/lumen-oss/lux/compare/v0.55.3...v0.55.4) `lux-cli` - 2026-12-05

### Other
- update Cargo.lock dependencies

## [0.55.3](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.2...lux-lsp-v0.55.3) `lux-lsp` - 2026-11-24

### Other
- update Cargo.lock dependencies

## [0.76.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.75.1...lux-lib-v0.76.0) `lux-lib` - 2026-11-24

### Added
- [**breaking**] support version exclusions in dependency constraints ([#2246](https://github.com/lumen-oss/lux/pull/2246))

### Fixed
- *(unpack)* .src.rock fallback source root detection ([#2267](https://github.com/lumen-oss/lux/pull/2267))
- *(install)* misleading error diagnostic on failed fallback integrity check ([#2268](https://github.com/lumen-oss/lux/pull/2268))

### Other
- update luau ([#2259](https://github.com/lumen-oss/lux/pull/2259))

## [0.55.3](https://github.com/lumen-oss/lux/compare/v0.55.2...v0.55.3) `lux-cli` - 2026-11-24

### Other
- update Cargo.lock dependencies

## [0.55.2](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.1...lux-lsp-v0.55.2) `lux-lsp` - 2026-11-18

### Other
- update Cargo.lock dependencies

## [0.75.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.75.0...lux-lib-v0.75.1) `lux-lib` - 2026-11-18

### Other
- update luau ([#2247](https://github.com/lumen-oss/lux/pull/2247))

## [0.55.2](https://github.com/lumen-oss/lux/compare/v0.55.1...v0.55.2) `lux-cli` - 2026-11-18

### Other
- update Cargo.lock dependencies

## [0.3.1](https://github.com/lumen-oss/lux/compare/lux-macros-v0.3.0...lux-macros-v0.3.1) `lux-macros` - 2026-11-13

### Other
- drop unused dependencies ([#2240](https://github.com/lumen-oss/lux/pull/2240))

## [0.55.1](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.55.0...lux-lsp-v0.55.1) `lux-lsp` - 2026-11-13

### Other
- drop unused dependencies ([#2240](https://github.com/lumen-oss/lux/pull/2240))
- fix homepage URL

## [0.75.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.74.0...lux-lib-v0.75.0) `lux-lib` - 2026-11-13

### Added
- *(lua)* add `lua-mirror.lumen-labs.org` mirror ([#2235](https://github.com/lumen-oss/lux/pull/2235))

### Fixed
- *(upload)* [**breaking**] don't error when using default signing protocol ([#2245](https://github.com/lumen-oss/lux/pull/2245))
- *(config/variables)* add defaults for `CC` & `LD` ([#2243](https://github.com/lumen-oss/lux/pull/2243))

### Other
- drop unused dependencies ([#2240](https://github.com/lumen-oss/lux/pull/2240))

## [0.55.1](https://github.com/lumen-oss/lux/compare/v0.55.0...v0.55.1) `lux-cli` - 2026-11-13

### Other
- cross-compiled binary distributions ([#987](https://github.com/lumen-oss/lux/pull/987))
- drop unused dependencies ([#2240](https://github.com/lumen-oss/lux/pull/2240))
- fix homepage URL

## [0.74.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.73.0...lux-lib-v0.74.0) `lux-lib` - 2026-11-10

### Added
- *(rockspec)* [**breaking**] support format 3.1 and make it the default
- first-class teal support

## [0.55.0](https://github.com/lumen-oss/lux/compare/v0.54.0...v0.55.0) `lux-cli` - 2026-11-10

### Added
- first-class teal support

## [0.54.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.53.3...lux-lsp-v0.54.0) `lux-lsp` - 2026-11-09

### Other
- update Cargo.lock dependencies

## [0.73.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.72.1...lux-lib-v0.73.0) `lux-lib` - 2026-11-09

### Added
- *(config)* Default `timout` to 0 ([#2223](https://github.com/lumen-oss/lux/pull/2223))
- *(install-lua)* error reporting for each mirror
- *(pack)* better detection of platform-specific rocks
- *(error-reporting)* better diagnostics on source download failure
- *(install-lua)* multiple (configurable) mirrors ([#2211](https://github.com/lumen-oss/lux/pull/2211))

### Fixed
- don't allow removing transitive dependencies
- *(config)* [**breaking**] per-config HTTP clients honouring the timeout ([#2210](https://github.com/lumen-oss/lux/pull/2210))

### Other
- update luau ([#2220](https://github.com/lumen-oss/lux/pull/2220))

## [0.54.0](https://github.com/lumen-oss/lux/compare/v0.53.3...v0.54.0) `lux-cli` - 2026-11-09

### Fixed
- *(config)* [**breaking**] per-config HTTP clients honouring the timeout ([#2210](https://github.com/lumen-oss/lux/pull/2210))

## [0.53.3](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.53.2...lux-lsp-v0.53.3) `lux-lsp` - 2026-11-03

### Other
- update Cargo.lock dependencies

## [0.72.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.72.0...lux-lib-v0.72.1) `lux-lib` - 2026-11-03

### Fixed
- crash on `lx pin nonexistent-package` ([#2200](https://github.com/lumen-oss/lux/pull/2200))

### Other
- update luau ([#2180](https://github.com/lumen-oss/lux/pull/2180))

## [0.53.3](https://github.com/lumen-oss/lux/compare/v0.53.2...v0.53.3) `lux-cli` - 2026-11-03

### Other
- update Cargo.lock dependencies

## [0.53.2](https://github.com/lumen-oss/lux/compare/v0.53.1...v0.53.2) `lux-cli` - 2026-11-03

### Added
- add colour to CLI output + strip excess whitespace from help ([#2201](https://github.com/lumen-oss/lux/pull/2201))

## [0.53.1](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.53.0...lux-lsp-v0.53.1) `lux-lsp` - 2026-11-01

### Other
- updated the following local packages: lux-lib

## [0.72.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.71.0...lux-lib-v0.72.0) `lux-lib` - 2026-11-01

### Added
- *(build)* encode project's source URL in workspace-tree rockspec

### Performance
- speed up git operations by shallow fetching ([#2187](https://github.com/lumen-oss/lux/pull/2187))

## [0.53.1](https://github.com/lumen-oss/lux/compare/v0.53.0...v0.53.1) `lux-cli` - 2026-11-01

### Other
- updated the following local packages: lux-lib

## [0.71.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.70.2...lux-lib-v0.71.0) `lux-lib` - 2026-10-31

### Added
- [**breaking**] replace octocrab with handrolled API code (closes #1354)

### Fixed
- ci failures on windows
- *(build/command)* don't strip shell expansions ([#2172](https://github.com/lumen-oss/lux/pull/2172))

### Reverted
- [**breaking**] luanox manifest cache

## [0.53.0](https://github.com/lumen-oss/lux/compare/v0.52.2...v0.53.0) `lux-cli` - 2026-10-31

### Added
- [**breaking**] replace octocrab with handrolled API code (closes #1354)

### Reverted
- [**breaking**] luanox manifest cache

## [0.52.2](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.52.1...lux-lsp-v0.52.2) `lux-lsp` - 2026-10-29

### Other
- updated the following local packages: lux-lib

## [0.70.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.70.1...lux-lib-v0.70.2) `lux-lib` - 2026-10-29

### Other
- make clippy happy ([#2159](https://github.com/lumen-oss/lux/pull/2159))

## [0.70.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.70.0...lux-lib-v0.70.1) `lux-lib` - 2026-10-29

### Other
- make clippy happy

## [0.70.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.69.0...lux-lib-v0.70.0) `lux-lib` - 2026-10-29

### Fixed
- *(sync)* preserve transitive dependencies when syncing binary rocks
- *(pack)* search tree-sitter parsers under `etc` ([#2154](https://github.com/lumen-oss/lux/pull/2154))
- *(pack)* pack binary path to `bin/` of zip file ([#2155](https://github.com/lumen-oss/lux/pull/2155))
- *(build)* reread `lux.lock` to keep `.binaries` ([#2156](https://github.com/lumen-oss/lux/pull/2156))
- *(build/tree-sitter)* enable parser by default ([#2145](https://github.com/lumen-oss/lux/pull/2145))

## [0.52.2](https://github.com/lumen-oss/lux/compare/v0.52.1...v0.52.2) `lux-cli` - 2026-10-29

### Other
- updated the following local packages: lux-lib

## [0.52.1](https://github.com/lumen-oss/lux/compare/v0.52.0...v0.52.1) `lux-cli` - 2026-10-29

### Other
- updated the following local packages: lux-lib

## [0.69.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.68.0...lux-lib-v0.69.0) `lux-lib` - 2026-10-28

### Added
- *(lib)* `set_pinned_state` and `set_opt_state`
- *(lux-lua)* allow adding/installing git sources and opt/pinned packages

### Other
- *(lux-lua)* add luacats annotation data

## [0.50.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.49.4...lux-lsp-v0.50.0) `lux-lsp` - 2026-10-27

### Other
- update Cargo.lock dependencies

## [0.49.4](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.49.3...lux-lsp-v0.49.4) `lux-lsp` - 2026-10-27

### Other
- update Cargo.lock dependencies

## [0.68.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.67.4...lux-lib-v0.68.0) `lux-lib` - 2026-10-27

### Added
- *(upload)* dry-run option

### Dependencies
- *(deps)* [**breaking**] bulk update ([#2125](https://github.com/lumen-oss/lux/pull/2125))

### Fixed
- *(rockspec)* properly resolve modules for git source rocks
- *(build/luarocks)* install all manifest entries
- *(project)* don't apply gitignore of parent directories ([#2141](https://github.com/lumen-oss/lux/pull/2141))
- *(build)* `pkg-config::get_variable()` should accept lowercase name
- *(rockspec)* allow missing `external_deps.prefixes`

## [0.67.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.67.3...lux-lib-v0.67.4) `lux-lib` - 2026-10-27

### Fixed
- *(upload)* properly resolve specrev for fixed-version projects ([#2124](https://github.com/lumen-oss/lux/pull/2124))
- *(pack)* don't create empty rockspec when packing project ([#2120](https://github.com/lumen-oss/lux/pull/2120))
- *(pack)* generate correct paths when using `--tree ./` ([#2118](https://github.com/lumen-oss/lux/pull/2118))
- *(build)* `build.install.conf`'s key can be a directory ([#2117](https://github.com/lumen-oss/lux/pull/2117))
- *(install)* handle redundant `install.lib` declarations ([#2109](https://github.com/lumen-oss/lux/pull/2109))

## [0.50.0](https://github.com/lumen-oss/lux/compare/v0.49.4...v0.50.0) `lux-cli` - 2026-10-27

### Added
- *(upload)* dry-run option

### Dependencies
- *(deps)* [**breaking**] bulk update ([#2125](https://github.com/lumen-oss/lux/pull/2125))

### Fixed
- *(rockspec)* properly resolve modules for git source rocks

## [0.49.4](https://github.com/lumen-oss/lux/compare/v0.49.3...v0.49.4) `lux-cli` - 2026-10-27

### Other
- update Cargo.lock dependencies

## [0.67.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.67.2...lux-lib-v0.67.3) `lux-lib` - 2026-10-26

### Added
- *(cli)* `--version` flag for `lx generate-rockspec` (closes #2097)
- *(cli)* `lx upload` with a path parameter for uploading rockspecs
- *(cli)* add `--pure` and `--impure` flags to `lx lua` and `lx run`

### Other
- update flake.lock ([#2095](https://github.com/lumen-oss/lux/pull/2095))
- update luau ([#2088](https://github.com/lumen-oss/lux/pull/2088))

## [0.49.3](https://github.com/lumen-oss/lux/compare/v0.49.2...v0.49.3) `lux-cli` - 2026-10-26

### Added
- *(cli)* `--version` flag for `lx generate-rockspec` (closes #2097)
- *(cli)* `lx upload` with a path parameter for uploading rockspecs
- *(cli)* add `--pure` and `--impure` flags to `lx lua` and `lx run`

### Fixed
- *(no_prompt)* enable when in non-interactive terminal

## [0.67.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.67.1...lux-lib-v0.67.2) `lux-lib` - 2026-10-24

### Added
- *(schema)* add examples and more detailed descriptions ([#2091](https://github.com/lumen-oss/lux/pull/2091))

## [0.67.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.67.0...lux-lib-v0.67.1) `lux-lib` - 2026-10-24

### Fixed
- *(release-artifacts)* ensure static linking of gpgme deps ([#2087](https://github.com/lumen-oss/lux/pull/2087))
- convert `*` SemVer to any luarocks version requirement ([#2086](https://github.com/lumen-oss/lux/pull/2086))

## [0.49.2](https://github.com/lumen-oss/lux/compare/v0.49.1...v0.49.2) `lux-cli` - 2026-10-24

### Added
- *(cli)* deny lux execution if running as root (closes #840) ([#2082](https://github.com/lumen-oss/lux/pull/2082))

### Fixed
- *(pack)* don't pack workspace dependencies ([#2092](https://github.com/lumen-oss/lux/pull/2092))

## [0.49.1](https://github.com/lumen-oss/lux/compare/v0.49.0...v0.49.1) `lux-cli` - 2026-10-24

### Fixed
- *(release-artifacts)* ensure static linking of gpgme deps ([#2087](https://github.com/lumen-oss/lux/pull/2087))

## [0.49.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.48.0...lux-lsp-v0.49.0) `lux-lsp` - 2026-10-23

### Added
- generate schema for lux.toml & config ([#1989](https://github.com/lumen-oss/lux/pull/1989))

## [0.67.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.66.0...lux-lib-v0.67.0) `lux-lib` - 2026-10-23

### Added
- generate schema for lux.toml & config ([#1989](https://github.com/lumen-oss/lux/pull/1989))
- support installing wally dependencies ([#1977](https://github.com/lumen-oss/lux/pull/1977))
- [**breaking**] rojo preset / roblox support ([#1975](https://github.com/lumen-oss/lux/pull/1975))
- *(build)* transpile luau sources when building for lua ([#1971](https://github.com/lumen-oss/lux/pull/1971))
- *(test)* tiniest test runner for luau ([#1969](https://github.com/lumen-oss/lux/pull/1969))
- initial Luau support ([#1968](https://github.com/lumen-oss/lux/pull/1968))

### Fixed
- add `lib` directories to .luarc.json (fixes #2039) ([#2067](https://github.com/lumen-oss/lux/pull/2067))
- *(config)* normalise base URLs ([#2068](https://github.com/lumen-oss/lux/pull/2068))

## [0.49.0](https://github.com/lumen-oss/lux/compare/v0.48.0...v0.49.0) `lux-cli` - 2026-10-23

### Added
- generate schema for lux.toml & config ([#1989](https://github.com/lumen-oss/lux/pull/1989))
- support installing wally dependencies ([#1977](https://github.com/lumen-oss/lux/pull/1977))
- [**breaking**] rojo preset / roblox support ([#1975](https://github.com/lumen-oss/lux/pull/1975))
- *(build)* transpile luau sources when building for lua ([#1971](https://github.com/lumen-oss/lux/pull/1971))
- initial Luau support ([#1968](https://github.com/lumen-oss/lux/pull/1968))

## [0.48.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.47.0...lux-lsp-v0.48.0) `lux-lsp` - 2026-10-22

### Other
- update Cargo.lock dependencies

## [0.66.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.65.0...lux-lib-v0.66.0) `lux-lib` - 2026-10-22

### Added
- [**breaking**] lazy manifest loading ([#2053](https://github.com/lumen-oss/lux/pull/2053))
- *(project/add)* pin version by `~>` ([#2044](https://github.com/lumen-oss/lux/pull/2044))
- *(cli)* add `lx generate-lockfile` (closes #1924)
- *(cli)* [**breaking**] make `lx update` use the current project by default, remove `--toml`
- [**breaking**] support the manifest cache
- *(lockfile)* auto-migrate lockfiles with default layout ([#1998](https://github.com/lumen-oss/lux/pull/1998))
- [**breaking**] unify Sync operation across codebase
- feat!(resolve): do not reinstall already existing packages, rebuild project on source change
- [**breaking**] granularize BuildBehaviour
- [**breaking**] unify install_rockspec logic with new pipeline
- [**breaking**] unify search and resolution into RemotePackageDB
- *(lockfile)* use atomic writes to prevent corruption during multithreading
- paralellize build step
- [**breaking**] parallelize resolve and build
- [**breaking**] pipeline implementation

### Fixed
- *(update)* preserve requirements, persist lockfile updates ([#2052](https://github.com/lumen-oss/lux/pull/2052))
- *(add)* don't persist non-existent packages to `lux.toml` ([#2062](https://github.com/lumen-oss/lux/pull/2062))
- *(resolve)* support transitive workspace dependencies ([#2048](https://github.com/lumen-oss/lux/pull/2048))
- accidental regression of #1880
- *(ci)* make CI happy
- properly gate impure tests for CI
- *(TargetSet)* use constructors instead of explicit construction
- *(build)* force install unavailable packages
- `lint` command reinstalling `luacheck` each time
- [**breaking**] don't include lux-generated files project hashes
- more fixes, cleanup
- multiple small fixes and refactors
- *(vendor)* deduplicate code in vendor logic
- remove `dyn` errors
- *(BuildProject)* only read project dependencies not all workspace dependencies
- `EmitLockfile` -> `LockfileHandle`
- collapse artifact types into single `Artifact`
- *(pack)* preserve sibling files in nested `rock_manifest` directories ([#2036](https://github.com/lumen-oss/lux/pull/2036))
- *(generate-rockspec)* source `file://` prefix typo ([#2023](https://github.com/lumen-oss/lux/pull/2023))

### Other
- *(README)* touch up wording in readme

## [0.48.0](https://github.com/lumen-oss/lux/compare/v0.47.0...v0.48.0) `lux-cli` - 2026-10-22

### Added
- [**breaking**] lazy manifest loading ([#2053](https://github.com/lumen-oss/lux/pull/2053))
- *(doc)* support selecting from multiple packages ([#2057](https://github.com/lumen-oss/lux/pull/2057))
- feat!(doc): change `lx doc <package>` to `lx doc -p <package>` ([#2051](https://github.com/lumen-oss/lux/pull/2051))
- *(doc)* improve error diagnostics ([#2056](https://github.com/lumen-oss/lux/pull/2056))
- *(project/add)* pin version by `~>` ([#2044](https://github.com/lumen-oss/lux/pull/2044))
- *(doc)* use workspace tree if cwd is a workspace ([#2047](https://github.com/lumen-oss/lux/pull/2047))
- *(cli)* add `lx generate-lockfile` (closes #1924)
- *(cli)* make all top-level flags global
- *(cli)* [**breaking**] make `lx update` use the current project by default, remove `--toml`
- [**breaking**] support the manifest cache
- [**breaking**] unify Sync operation across codebase
- feat!(resolve): do not reinstall already existing packages, rebuild project on source change
- [**breaking**] granularize BuildBehaviour
- *(lockfile)* use atomic writes to prevent corruption during multithreading
- [**breaking**] pipeline implementation

### Fixed
- *(doc)* respect `--no-prompt` ([#2059](https://github.com/lumen-oss/lux/pull/2059))
- *(doc)* support opening nested document ([#2055](https://github.com/lumen-oss/lux/pull/2055))
- *(cli/new)* allow `--main none`
- *(TargetSet)* use constructors instead of explicit construction
- *(outdated)* [**breaking**] do not sync the project when running the command
- more fixes, cleanup
- multiple small fixes and refactors
- *(sync)* use `Sync` in `SyncWorkspace` instead of `InstallWorkspaceDependencies`

### Other
- *(README)* touch up wording in readme

## [0.47.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.46.0...lux-lsp-v0.47.0) `lux-lsp` - 2026-10-05

### Other
- update Cargo.lock dependencies

## [0.65.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.64.2...lux-lib-v0.65.0) `lux-lib` - 2026-10-05

### Added
- *(lockfile)* auto-migrate lockfiles with default layout ([#1998](https://github.com/lumen-oss/lux/pull/1998))
- *(exec)* warn, don't fail if loading user tree fails in workspace ([#1996](https://github.com/lumen-oss/lux/pull/1996))
- support semver prerelease versions ([#1976](https://github.com/lumen-oss/lux/pull/1976))
- [**breaking**] disallow conflicting entrypoints
- *(cli)* add `--orphans` flag to `lx list`

### Fixed
- *(build)* build LuaJIT as a shared library on MSVC
- *(test)* pass an absolute --directory to busted runners
- *(build)* move /NOIMPLIB /NOEXP after /link on MSVC
- *(build)* pass -DLUAJIT_VERSION to LuaJIT C module compiles
- *(lockfile)* name the stale install tree in version errors ([#1986](https://github.com/lumen-oss/lux/pull/1986))
- *(rock_manifest)* support empty dir entries ([#1985](https://github.com/lumen-oss/lux/pull/1985))

## [0.47.0](https://github.com/lumen-oss/lux/compare/v0.46.0...v0.47.0) `lux-cli` - 2026-10-05

### Added
- [**breaking**] disallow conflicting entrypoints
- *(cli)* add `--removable` flag to `lx list` (closes #274)
- *(cli)* add `--orphans` flag to `lx list`

### Fixed
- don't ignore `--profile` flag ([#2001](https://github.com/lumen-oss/lux/pull/2001))
- *(purge)* don't error if loading the lockfile fails ([#1997](https://github.com/lumen-oss/lux/pull/1997))
- *(test)* pass an absolute --directory to busted runners
- *(exec,run)* [**breaking**] forward args following the command to the child process ([#1988](https://github.com/lumen-oss/lux/pull/1988))
- *(doc)* don't open non-plaintext files in editor ([#1984](https://github.com/lumen-oss/lux/pull/1984))

## [0.46.0](https://github.com/lumen-oss/lux/compare/v0.45.2...v0.46.0) `lux-cli` - 2026-09-21

### Added
- [**breaking**] `--preset` flag (closes #1947)

## [0.45.2](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.45.1...lux-lsp-v0.45.2) `lux-lsp` - 2026-09-16

### Other
- updated the following local packages: lux-lib

## [0.64.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.64.1...lux-lib-v0.64.2) `lux-lib` - 2026-09-16

### Fixed
- *(rockspec)* recursively search for git repo when generating source in a subdirectory ([#1954](https://github.com/lumen-oss/lux/pull/1954))

## [0.45.2](https://github.com/lumen-oss/lux/compare/v0.45.1...v0.45.2) `lux-cli` - 2026-09-16

### Other
- updated the following local packages: lux-lib

## [0.45.1](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.45.0...lux-lsp-v0.45.1) `lux-lsp` - 2026-09-15

### Other
- updated the following local packages: lux-lib

## [0.64.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.64.0...lux-lib-v0.64.1) `lux-lib` - 2026-09-15

### Fixed
- *(luajit)* fallback probing of `lux-lua51`/`lux-lua52` ([#1949](https://github.com/lumen-oss/lux/pull/1949))

## [0.45.1](https://github.com/lumen-oss/lux/compare/v0.45.0...v0.45.1) `lux-cli` - 2026-09-15

### Other
- updated the following local packages: lux-lib

## [0.64.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.63.1...lux-lib-v0.64.0) `lux-lib` - 2026-09-14

### Added
- [**breaking**] add lua API surface for new rock layout logic
- [**breaking**] use symlinks for custom entrypoint layouts instead of physically moving directories

## [0.45.0](https://github.com/lumen-oss/lux/compare/v0.44.1...v0.45.0) `lux-cli` - 2026-09-14

### Added
- [**breaking**] use symlinks for custom entrypoint layouts instead of physically moving directories

## [0.63.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.63.0...lux-lib-v0.63.1) `lux-lib` - 2026-09-13

### Fixed
- *(xtask-lua)* pick up `LUX_LIB_DIR` for generated `.pc` file ([#1941](https://github.com/lumen-oss/lux/pull/1941))

## [0.44.1](https://github.com/lumen-oss/lux/compare/v0.44.0...v0.44.1) `lux-cli` - 2026-09-13

### Fixed
- *(xtask-lua)* pick up `LUX_LIB_DIR` for generated `.pc` file ([#1941](https://github.com/lumen-oss/lux/pull/1941))

## [0.44.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.43.5...lux-lsp-v0.44.0) `lux-lsp` - 2026-09-11

### Other
- update Cargo.lock dependencies

## [0.63.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.62.0...lux-lib-v0.63.0) `lux-lib` - 2026-09-11

### Fixed
- *(sync)* [**breaking**] support transitive build dependencies ([#1929](https://github.com/lumen-oss/lux/pull/1929))
- *(appimage)* restore working directory + lux-lua detection ([#1937](https://github.com/lumen-oss/lux/pull/1937))
- *(sync)* include transitive build deps in workspace lockfile ([#1927](https://github.com/lumen-oss/lux/pull/1927))

## [0.44.0](https://github.com/lumen-oss/lux/compare/v0.43.5...v0.44.0) `lux-cli` - 2026-09-11

### Fixed
- *(sync)* [**breaking**] support transitive build dependencies ([#1929](https://github.com/lumen-oss/lux/pull/1929))
- *(appimage)* restore working directory + lux-lua detection ([#1937](https://github.com/lumen-oss/lux/pull/1937))

## [0.43.5](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.43.4...lux-lsp-v0.43.5) `lux-lsp` - 2026-09-06

### Other
- update Cargo.lock dependencies

## [0.62.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.61.0...lux-lib-v0.62.0) `lux-lib` - 2026-09-06

### Dependencies
- *(deps)* bump tree-sitter-generate from 0.26.11 to 0.27.0 ([#1915](https://github.com/lumen-oss/lux/pull/1915))

### Fixed
- *(build-workspace)* [**breaking**] record deps as entrypoints in lockfile ([#1922](https://github.com/lumen-oss/lux/pull/1922))

## [0.43.5](https://github.com/lumen-oss/lux/compare/v0.43.4...v0.43.5) `lux-cli` - 2026-09-06

### Other
- update Cargo.lock dependencies

## [0.43.4](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.43.3...lux-lsp-v0.43.4) `lux-lsp` - 2026-09-05

### Other
- *(lux)* split into multi-project workspace

## [0.61.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.60.2...lux-lib-v0.61.0) `lux-lib` - 2026-09-05

### Added
- *(RockLayoutConfig)* allow changing `lib`
- [**breaking**] relocate `src/` directory on `--nvim`
- *(toml)* `[project.root_dir]` for local project builds

### Dependencies
- *(deps)* bump tree-sitter-config from 0.26.11 to 0.27.0 ([#1911](https://github.com/lumen-oss/lux/pull/1911))

### Fixed
- *(install-project)* don't install dependencies as entrypoints
- create root directory structure
- *(lux-lua/loader)* work with custom rock layouts

### Performance
- exclude vcs-ignored files when hashing & copying sources ([#1920](https://github.com/lumen-oss/lux/pull/1920))

## [0.43.4](https://github.com/lumen-oss/lux/compare/v0.43.3...v0.43.4) `lux-cli` - 2026-09-05

### Added
- *(install)* `--path` flag for installing local projects

## [0.43.3](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.43.2...lux-lsp-v0.43.3) `lux-lsp` - 2026-09-01

### Other
- updated the following local packages: lux-lib

## [0.60.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.60.1...lux-lib-v0.60.2) `lux-lib` - 2026-09-01

### Fixed
- fix!(build/rust-binary): require `package`, not `binary` field ([#1904](https://github.com/lumen-oss/lux/pull/1904))
- *(build/rust-binary)* build from package path when offline ([#1902](https://github.com/lumen-oss/lux/pull/1902))

## [0.43.3](https://github.com/lumen-oss/lux/compare/v0.43.2...v0.43.3) `lux-cli` - 2026-09-01

### Other
- updated the following local packages: lux-lib

## [0.43.2](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.43.1...lux-lsp-v0.43.2) `lux-lsp` - 2026-08-31

### Other
- *(lux-lsp)* enable vendored feature in lux.toml ([#1891](https://github.com/lumen-oss/lux/pull/1891))

## [0.60.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.60.0...lux-lib-v0.60.1) `lux-lib` - 2026-08-31

### Added
- *(build)* `rust-binary` build backend ([#1894](https://github.com/lumen-oss/lux/pull/1894))

### Fixed
- *(fetch)* properly checkout custom branches ([#1901](https://github.com/lumen-oss/lux/pull/1901))
- *(vendor)* no such file or directory error when vendoring cargo deps ([#1900](https://github.com/lumen-oss/lux/pull/1900))
- *(generate-rockspec)* properly generate `source.branch` ([#1899](https://github.com/lumen-oss/lux/pull/1899))
- *(build/rust-binary)* auto-detect binaries ([#1898](https://github.com/lumen-oss/lux/pull/1898))
- *(lockfile)* add luarocks build backends to build dependendies ([#1895](https://github.com/lumen-oss/lux/pull/1895))

## [0.43.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.42.1...lux-lsp-v0.43.0) `lux-lsp` - 2026-08-28

### Other
- update Cargo.lock dependencies

## [0.60.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.59.1...lux-lib-v0.60.0) `lux-lib` - 2026-08-28

### Added
- [**breaking**] compatibility with luarocks arbitrary versioning ([#1883](https://github.com/lumen-oss/lux/pull/1883))

## [0.43.0](https://github.com/lumen-oss/lux/compare/v0.42.1...v0.43.0) `lux-cli` - 2026-08-28

### Added
- [**breaking**] compatibility with luarocks arbitrary versioning ([#1883](https://github.com/lumen-oss/lux/pull/1883))
- *(lx-new)* generate source template ([#1884](https://github.com/lumen-oss/lux/pull/1884))

## [0.42.1](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.42.0...lux-lsp-v0.42.1) `lux-lsp` - 2026-08-26

### Other
- updated the following local packages: lux-lib

## [0.59.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.59.0...lux-lib-v0.59.1) `lux-lib` - 2026-08-26

### Fixed
- *(rockspec)* propagate error diagnostics ([#1880](https://github.com/lumen-oss/lux/pull/1880))
- *(error-reporting)* forward build-workspace-error causes ([#1878](https://github.com/lumen-oss/lux/pull/1878))

## [0.42.1](https://github.com/lumen-oss/lux/compare/v0.42.0...v0.42.1) `lux-cli` - 2026-08-26

### Other
- updated the following local packages: lux-lib

## [0.42.0](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.41.1...lux-lsp-v0.42.0) `lux-lsp` - 2026-08-25

### Other
- update Cargo.lock dependencies

## [0.59.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.58.1...lux-lib-v0.59.0) `lux-lib` - 2026-08-25

### Added
- *(vendor)* support rust-mlua/cargo dependencies ([#1863](https://github.com/lumen-oss/lux/pull/1863))
- *(nix)* lux packaging helpers ([#1862](https://github.com/lumen-oss/lux/pull/1862))
- [**breaking**] probe lua versions when specifying --nvim flag ([#1861](https://github.com/lumen-oss/lux/pull/1861))
- *(config)* fall back to temp directory if $HOME not set ([#1857](https://github.com/lumen-oss/lux/pull/1857))

### Fixed
- *(build)* allow overwriting installed files from read-only vendor dirs ([#1858](https://github.com/lumen-oss/lux/pull/1858))
- *(vendor)* deduplicate packages by name/version ([#1856](https://github.com/lumen-oss/lux/pull/1856))
- *(vendor)* store source archives instead of unpacking them ([#1855](https://github.com/lumen-oss/lux/pull/1855))
- *(build)* specify absolute output path when linking ([#1853](https://github.com/lumen-oss/lux/pull/1853))
- *(fetch)* include ignore files when copying file sources ([#1852](https://github.com/lumen-oss/lux/pull/1852))
- *(install-rockspec)* update install tree lockfile ([#1867](https://github.com/lumen-oss/lux/pull/1867))
- *(vendor)* vendor rockspec with binary rock ([#1865](https://github.com/lumen-oss/lux/pull/1865))

## [0.42.0](https://github.com/lumen-oss/lux/compare/v0.41.1...v0.42.0) `lux-cli` - 2026-08-25

### Added
- *(nix)* lux packaging helpers ([#1862](https://github.com/lumen-oss/lux/pull/1862))
- [**breaking**] probe lua versions when specifying --nvim flag ([#1861](https://github.com/lumen-oss/lux/pull/1861))

### Fixed
- *(install-rockspec)* update install tree lockfile ([#1867](https://github.com/lumen-oss/lux/pull/1867))

## [0.41.1](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.41.0...lux-lsp-v0.41.1) `lux-lsp` - 2026-08-15

### Other
- updated the following local packages: lux-lib

## [0.58.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.58.0...lux-lib-v0.58.1) `lux-lib` - 2026-08-15

### Fixed
- *(run)* don't treat omitted `args` in `lux.toml` as single arg ([#1847](https://github.com/lumen-oss/lux/pull/1847))
- *(fetch)* checkout submodules ([#1848](https://github.com/lumen-oss/lux/pull/1848))

## [0.41.1](https://github.com/lumen-oss/lux/compare/v0.41.0...v0.41.1) `lux-cli` - 2026-08-15

### Other
- updated the following local packages: lux-lib

## [0.40.9](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.40.8...lux-lsp-v0.40.9) `lux-lsp` - 2026-08-13

### Other
- updated the following local packages: lux-lib

## [0.58.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.57.0...lux-lib-v0.58.0) `lux-lib` - 2026-08-13

### Added
- [**breaking**] `[access-tokens]` config option ([#1843](https://github.com/lumen-oss/lux/pull/1843))

## [0.57.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.56.5...lux-lib-v0.57.0) `lux-lib` - 2026-08-13

### Added
- *(tracing)* include build backend name in luarocks span ([#1827](https://github.com/lumen-oss/lux/pull/1827))

### Fixed
- *(unpack)* don't recurse infinitely on archive with dotless directory ([#1838](https://github.com/lumen-oss/lux/pull/1838))
- *(install)* better error diagnostics ([#1836](https://github.com/lumen-oss/lux/pull/1836))
- *(install)* propagate build error diagnostics ([#1835](https://github.com/lumen-oss/lux/pull/1835))
- *(error-reporting)* don't embed error source in error messages ([#1831](https://github.com/lumen-oss/lux/pull/1831))
- *(error-reporting)* [**breaking**] propagate integrity error diagnostics ([#1832](https://github.com/lumen-oss/lux/pull/1832))

## [0.41.0](https://github.com/lumen-oss/lux/compare/v0.40.9...v0.41.0) `lux-cli` - 2026-08-13

### Added
- [**breaking**] `[access-tokens]` config option ([#1843](https://github.com/lumen-oss/lux/pull/1843))

## [0.40.9](https://github.com/lumen-oss/lux/compare/v0.40.8...v0.40.9) `lux-cli` - 2026-08-13

### Other
- updated the following local packages: lux-lib

## [0.40.8](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.40.7...lux-lsp-v0.40.8) `lux-lsp` - 2026-08-12

### Other
- update Cargo.lock dependencies

## [0.40.8](https://github.com/lumen-oss/lux/compare/v0.40.6...v0.40.8) `lux-cli` - 2026-08-12

### Dependencies
- *(deps)* bump emmylua_formatter from 0.24.0 to 0.25.0 ([#1825](https://github.com/lumen-oss/lux/pull/1825))

## [0.40.7](https://github.com/lumen-oss/lux/compare/v0.40.6...v0.40.7) `lux-cli` - 2026-08-12

### Dependencies
- *(deps)* bump emmylua_formatter from 0.24.0 to 0.25.0 ([#1825](https://github.com/lumen-oss/lux/pull/1825))

## [0.56.5](https://github.com/lumen-oss/lux/compare/lux-lib-v0.56.4...lux-lib-v0.56.5) `lux-lib` - 2026-08-10

### Added
- add install/uninstall reports to lux-lua
- *(build)* `release` and `dev` profiles ([#1803](https://github.com/lumen-oss/lux/pull/1803))
- *(build)* `runner` config to wrap build commands in a sandbox ([#1801](https://github.com/lumen-oss/lux/pull/1801))

### Fixed
- *(tracing)* properly instrument async code ([#1819](https://github.com/lumen-oss/lux/pull/1819))
- gag stdout during sync to prevent `cargo:` rerun output
- *(dist/bin)* resolve native modules via rpath ([#1811](https://github.com/lumen-oss/lux/pull/1811))

## [0.40.6](https://github.com/lumen-oss/lux/compare/v0.40.5...v0.40.6) `lux-cli` - 2026-08-10

### Added
- disable prompting if not in a terminal/tty ([#1822](https://github.com/lumen-oss/lux/pull/1822))
- *(build)* `release` and `dev` profiles ([#1803](https://github.com/lumen-oss/lux/pull/1803))
- *(build)* `runner` config to wrap build commands in a sandbox ([#1801](https://github.com/lumen-oss/lux/pull/1801))

### Dependencies
- *(deps)* bump totp-rs from 5.7.2 to 6.0.0 ([#1813](https://github.com/lumen-oss/lux/pull/1813))

### Fixed
- *(tracing)* properly instrument async code ([#1819](https://github.com/lumen-oss/lux/pull/1819))
- *(dist/bin)* resolve native modules via rpath ([#1811](https://github.com/lumen-oss/lux/pull/1811))

## [0.56.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.56.3...lux-lib-v0.56.4) `lux-lib` - 2026-08-09

### Added
- *(lux-lua)* expand API surface

## [0.40.4](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.40.3...lux-lsp-v0.40.4) `lux-lsp` - 2026-08-08

### Other
- updated the following local packages: lux-lib

## [0.40.3](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.40.2...lux-lsp-v0.40.3) `lux-lsp` - 2026-08-08

### Other
- updated the following local packages: lux-lib

## [0.56.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.56.1...lux-lib-v0.56.2) `lux-lib` - 2026-08-08

### Fixed
- *(lockfile)* idempotent entry addition ([#1799](https://github.com/lumen-oss/lux/pull/1799))

## [0.56.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.56.0...lux-lib-v0.56.1) `lux-lib` - 2026-08-08

### Reverted
- *(fetch)* cache sources ([#1795](https://github.com/lumen-oss/lux/pull/1795))

## [0.40.4](https://github.com/lumen-oss/lux/compare/v0.40.3...v0.40.4) `lux-cli` - 2026-08-08

### Other
- updated the following local packages: lux-lib

## [0.40.3](https://github.com/lumen-oss/lux/compare/v0.40.2...v0.40.3) `lux-cli` - 2026-08-08

### Other
- updated the following local packages: lux-lib

## [0.40.2](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.40.1...lux-lsp-v0.40.2) `lux-lsp` - 2026-08-06

### Other
- updated the following local packages: lux-lib

## [0.56.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.55.1...lux-lib-v0.56.0) `lux-lib` - 2026-08-06

### Fixed
- *(debug/toolchains)* compiler detection ([#1789](https://github.com/lumen-oss/lux/pull/1789))

### Performance
- *(fetch)* cache sources
- *(install)* [**breaking**] parallelise install and dependency resolution
- offload hashing & archive unpack from async runtime
- [**breaking**] reuse HTTP(S) clients

## [0.40.2](https://github.com/lumen-oss/lux/compare/v0.40.1...v0.40.2) `lux-cli` - 2026-08-06

### Other
- updated the following local packages: lux-lib

## [0.55.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.55.0...lux-lib-v0.55.1) `lux-lib` - 2026-08-04

### Added
- workspace-local configs

## [0.40.1](https://github.com/lumen-oss/lux/compare/v0.40.0...v0.40.1) `lux-cli` - 2026-08-04

### Added
- workspace-local configs
- *(error-reporting)* improved diagnostics

## [0.55.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.6...lux-lib-v0.55.0) `lux-lib` - 2026-08-03

### Added
- *(lsp)* [**breaking**] allow setting port file via `LUX_LSP_PORT_FILE`
- support detached workspace trees

## [0.40.0](https://github.com/lumen-oss/lux/compare/v0.39.9...v0.40.0) `lux-cli` - 2026-08-03

### Added
- support detached workspace trees
- [**breaking**] `lx util` subcommand for manpages & completions
- man subcommand for generating manpages
- *(completion)* support specifying output directory

## [0.39.9](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.39.8...lux-lsp-v0.39.9) `lux-lsp` - 2026-08-01

### Other
- updated the following local packages: lux-lib

## [0.54.6](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.5...lux-lib-v0.54.6) `lux-lib` - 2026-08-01

### Fixed
- also ignore new trace/debug events produced by the lux-lib progress layers

## [0.39.9](https://github.com/lumen-oss/lux/compare/v0.39.8...v0.39.9) `lux-cli` - 2026-08-01

### Other
- updated the following local packages: lux-lib

## [0.39.8](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.39.7...lux-lsp-v0.39.8) `lux-lsp` - 2026-07-31

### Fixed
- *(lux-lsp)* create port file immediately and clean up code ([#1756](https://github.com/lumen-oss/lux/pull/1756))

## [0.54.5](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.4...lux-lib-v0.54.5) `lux-lib` - 2026-07-31

### Fixed
- *(lux-lsp)* create port file immediately and clean up code ([#1756](https://github.com/lumen-oss/lux/pull/1756))
- Lua installations on non-nixos distros ([#1755](https://github.com/lumen-oss/lux/pull/1755))

## [0.39.7](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.39.6...lux-lsp-v0.39.7) `lux-lsp` - 2026-07-29

### Other
- updated the following local packages: lux-lib

## [0.39.6](https://github.com/lumen-oss/lux/compare/lux-lsp-v0.39.5...lux-lsp-v0.39.6) `lux-lsp` - 2026-07-29

### Added
- lux-lsp for progress reports

### Fixed
- *(lux-lsp)* broken `Cargo.toml` for publishing and missing changelog
- altered error messages


## [0.54.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.3...lux-lib-v0.54.4) `lux-lib` - 2026-07-29

### Fixed
- *(workspace)* properly detect nested single-project workspaces ([#1750](https://github.com/lumen-oss/lux/pull/1750))

## [0.54.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.2...lux-lib-v0.54.3) `lux-lib` - 2026-07-29

### Added
- lux-lsp for progress reports
- add 2FA prompt ([#1745](https://github.com/lumen-oss/lux/pull/1745))

### Fixed
- altered error messages

## [0.39.7](https://github.com/lumen-oss/lux/compare/v0.39.6...v0.39.7) `lux-cli` - 2026-07-29

### Other
- updated the following local packages: lux-lib

## [0.39.6](https://github.com/lumen-oss/lux/compare/v0.39.5...v0.39.6) `lux-cli` - 2026-07-29

### Added
- lux-lsp for progress reports
- add 2FA prompt ([#1745](https://github.com/lumen-oss/lux/pull/1745))

## [0.54.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.1...lux-lib-v0.54.2) `lux-lib` - 2026-07-28

### Added
- add config option to filter rock types when searching ([#1742](https://github.com/lumen-oss/lux/pull/1742))

## [0.39.5](https://github.com/lumen-oss/lux/compare/v0.39.4...v0.39.5) `lux-cli` - 2026-07-28

### Other
- updated the following local packages: lux-lib

## [0.54.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.54.0...lux-lib-v0.54.1) `lux-lib` - 2026-07-27

### Added
- expose `PartialProjectToml::lua`

### Dependencies
- *(deps)* bump serial_test from 3.5.0 to 4.0.1 ([#1739](https://github.com/lumen-oss/lux/pull/1739))

## [0.39.4](https://github.com/lumen-oss/lux/compare/v0.39.3...v0.39.4) `lux-cli` - 2026-07-27

### Added
- default `--lua-version` to project's exact Lua constraint ([#1737](https://github.com/lumen-oss/lux/pull/1737))

### Dependencies
- *(deps)* bump serial_test from 3.5.0 to 4.0.1 ([#1739](https://github.com/lumen-oss/lux/pull/1739))

## [0.54.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.53.0...lux-lib-v0.54.0) `lux-lib` - 2026-07-25

### Added
- *(error-reporting)* [**breaking**] `*::fs` wrappers with `miette` diagnostics ([#1733](https://github.com/lumen-oss/lux/pull/1733))

## [0.39.3](https://github.com/lumen-oss/lux/compare/v0.39.2...v0.39.3) `lux-cli` - 2026-07-25

### Other
- updated the following local packages: lux-lib

## [0.53.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.52.0...lux-lib-v0.53.0) `lux-lib` - 2026-07-22

### Added
- *(error-reporting)* [**breaking**] luarocks compatibility layer diagnostics ([#1732](https://github.com/lumen-oss/lux/pull/1732))
- *(error-reporting)* [**breaking**] pin/unpin diagnostics ([#1730](https://github.com/lumen-oss/lux/pull/1730))
- *(error-reporting)* [**breaking**] workspace & project diagnostics ([#1728](https://github.com/lumen-oss/lux/pull/1728))
- *(error-reporting)* rockspec source diagnostics ([#1726](https://github.com/lumen-oss/lux/pull/1726))

## [0.39.2](https://github.com/lumen-oss/lux/compare/v0.39.1...v0.39.2) `lux-cli` - 2026-07-22

### Added
- *(ui)* slow down moon spinner animation ([#1731](https://github.com/lumen-oss/lux/pull/1731))

## [0.52.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.51.0...lux-lib-v0.52.0) `lux-lib` - 2026-07-21

### Added
- [**breaking**] mark error enums as non-exhaustive ([#1724](https://github.com/lumen-oss/lux/pull/1724))
- *(error-reporting)* [**breaking**] upload diagnostics ([#1723](https://github.com/lumen-oss/lux/pull/1723))
- *(tracing)* more trace spans ([#1718](https://github.com/lumen-oss/lux/pull/1718))

## [0.39.1](https://github.com/lumen-oss/lux/compare/v0.39.0...v0.39.1) `lux-cli` - 2026-07-21

### Added
- *(tracing)* more trace spans ([#1718](https://github.com/lumen-oss/lux/pull/1718))

## [0.2.1](https://github.com/lumen-oss/lux/compare/lux-macros-v0.2.0...lux-macros-v0.2.1) `lux-macros` - 2026-07-20

### Dependencies
- *(deps)* bump syn from 2.0.118 to 3.0.2 ([#1714](https://github.com/lumen-oss/lux/pull/1714))

## [0.51.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.50.0...lux-lib-v0.51.0) `lux-lib` - 2026-07-20

### Added
- *(error-reporting)* [**breaking**] include fields in lua_rockspec diagnostic source code
- *(error-reporting)* [**breaking**] less lua_rockspec error repetition
- *(error-reporting)* [**breaking**] lua rockspec diagnostics
- *(error-reporting)* [**breaking**] exec operation diagnostics
- *(error-reporting)* [**breaking**] config module diagnostics
- *(error-reporting)* [**breaking**] download and fetch operation diagnostics
- *(error-reporting)* [**breaking**] more config diagnostics

## [0.50.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.49.2...lux-lib-v0.50.0) `lux-lib` - 2026-07-20

### Added
- reduce emojis in progress spinners
- *(tracing)* add trace spans for tokio jobs
- more output on `--verbose`
- instrument build backends + async tasks
- *(tracing)* add fields to spans
- [**breaking**] replace progress bars with `tracing` calls [WIP]

### Fixed
- prevent intermediates compilation from emitting to stderr

### Other
- *(tracing)* make CI happy
- make clippy happy

## [0.39.0](https://github.com/lumen-oss/lux/compare/v0.38.1...v0.39.0) `lux-cli` - 2026-07-20

### Added
- *(tracing)* add cli tracing output
- reduce emojis in progress spinners
- more output on `--verbose`
- instrument build backends + async tasks
- format span fields in progress spinners if present
- output with debug level if `--verbose` is set
- *(tracing)* add fields to spans
- [**breaking**] replace progress bars with `tracing` calls [WIP]

### Fixed
- don't display spinners if not in a terminal/tty

### Other
- *(tracing)* make CI happy
- re-add `lx unpack` implementation with tracing info messages

## [0.49.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.49.1...lux-lib-v0.49.2) `lux-lib` - 2026-07-17

### Dependencies
- *(deps)* bump infer from 0.19.0 to 0.22.0 ([#1696](https://github.com/lumen-oss/lux/pull/1696))

## [0.49.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.49.0...lux-lib-v0.49.1) `lux-lib` - 2026-07-16

### Fixed
- *(logging)* also route MultiProgress output through the sink

## [0.49.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.48.0...lux-lib-v0.49.0) `lux-lib` - 2026-07-16

### Added
- *(error-reporting)* [**breaking**] manifest and project config diagnostics
- *(error-reporting)* [**breaking**] more build module diagnostics

## [0.48.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.47.0...lux-lib-v0.48.0) `lux-lib` - 2026-07-16

### Added
- allow dispatching logging to lua
- *(error-reporting)* [**breaking**] builtin build diagnostics
- *(error-reporting)* [**breaking**] test operations diagnostics
- *(error-reporting)* [**breaking**] lockfile integrity diagnostics

## [0.38.1](https://github.com/lumen-oss/lux/compare/v0.38.0...v0.38.1) `lux-cli` - 2026-07-16

### Other
- updated the following local packages: lux-lib

## [0.37.1](https://github.com/lumen-oss/lux/compare/v0.37.0...v0.37.1) `lux-cli` - 2026-07-15

### Fixed
- *(cli)* prevent miette from intercepting clap help output ([#1690](https://github.com/lumen-oss/lux/pull/1690))

## [0.47.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.46.2...lux-lib-v0.47.0) `lux-lib` - 2026-07-14

### Added
- [**breaking**] improved error messages

## [0.37.0](https://github.com/lumen-oss/lux/compare/v0.36.1...v0.37.0) `lux-cli` - 2026-07-14

### Added
- [**breaking**] improved error messages

### Fixed
- *(new)* don't prompt to overwrite project if none exists

## [0.46.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.46.1...lux-lib-v0.46.2) `lux-lib` - 2026-07-13

### Added
- *(build/tree-sitter)* install source queries if none are specified in the rockspec ([#1681](https://github.com/lumen-oss/lux/pull/1681))

## [0.36.1](https://github.com/lumen-oss/lux/compare/v0.36.0...v0.36.1) `lux-cli` - 2026-07-13

### Dependencies
- *(deps)* bump emmylua_formatter from 0.23.2 to 0.24.0 ([#1677](https://github.com/lumen-oss/lux/pull/1677))

## [0.46.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.46.0...lux-lib-v0.46.1) `lux-lib` - 2026-07-12

### Fixed
- *(rockspec)* support per-platform overrides without default ([#1671](https://github.com/lumen-oss/lux/pull/1671))

## [0.36.0](https://github.com/lumen-oss/lux/compare/v0.35.3...v0.36.0) `lux-cli` - 2026-07-12

### Added
- [**breaking**] replace `--porcelain` with `--output-format` ([#1674](https://github.com/lumen-oss/lux/pull/1674))
- *(check)* support specifying directories ([#1663](https://github.com/lumen-oss/lux/pull/1663))
- *(fmt)* [**breaking**] use `--path` flag

### Fixed
- *(lint)* [**breaking**] resolve CLI argument parsing regression in lx lint ([#1669](https://github.com/lumen-oss/lux/pull/1669))
- *(lua-api)*  fix broken `UserData` instances ([#1672](https://github.com/lumen-oss/lux/pull/1672))

## [0.46.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.45.1...lux-lib-v0.46.0) `lux-lib` - 2026-07-08

### Added
- *(dist)* single binary project distribution ([#1652](https://github.com/lumen-oss/lux/pull/1652))
- *(rockspec)* [**breaking**] enforce URL in `description.issues_url` ([#1658](https://github.com/lumen-oss/lux/pull/1658))

## [0.35.3](https://github.com/lumen-oss/lux/compare/v0.35.2...v0.35.3) `lux-cli` - 2026-07-08

### Added
- *(dist)* single binary project distribution ([#1652](https://github.com/lumen-oss/lux/pull/1652))

### Dependencies
- *(deps)* bump octocrab from 0.53.1 to 0.54.0 ([#1660](https://github.com/lumen-oss/lux/pull/1660))

## [0.35.2](https://github.com/lumen-oss/lux/compare/v0.35.1...v0.35.2) `lux-cli` - 2026-07-06

### Added
- *(lint)* support specifying files & directories ([#1656](https://github.com/lumen-oss/lux/pull/1656))

## [0.45.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.45.0...lux-lib-v0.45.1) `lux-lib` - 2026-07-02

### Added
- *(debug)* add `debug toolchains` subcommand ([#1645](https://github.com/lumen-oss/lux/pull/1645))

## [0.45.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.44.2...lux-lib-v0.45.0) `lux-lib` - 2026-07-02

### Added
- *(upload)* [**breaking**] support two-factor authentication ([#1642](https://github.com/lumen-oss/lux/pull/1642))

## [0.44.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.44.1...lux-lib-v0.44.2) `lux-lib` - 2026-07-02

### Dependencies
- *(deps)* bump nix-nar from 0.4.0 to 0.5.0 ([#1639](https://github.com/lumen-oss/lux/pull/1639))

### Fixed
- *(upload)* generate `-1` specrev, not `-2` if package doesn't exist ([#1644](https://github.com/lumen-oss/lux/pull/1644))

## [0.35.1](https://github.com/lumen-oss/lux/compare/v0.35.0...v0.35.1) `lux-cli` - 2026-07-02

### Added
- *(debug)* add `debug toolchains` subcommand ([#1645](https://github.com/lumen-oss/lux/pull/1645))

## [0.35.0](https://github.com/lumen-oss/lux/compare/v0.34.2...v0.35.0) `lux-cli` - 2026-07-02

### Added
- *(upload)* support generating TOTP codes in CI ([#1643](https://github.com/lumen-oss/lux/pull/1643))
- *(upload)* [**breaking**] support two-factor authentication ([#1642](https://github.com/lumen-oss/lux/pull/1642))

## [0.44.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.44.0...lux-lib-v0.44.1) `lux-lib` - 2026-06-30

### Dependencies
- *(deps)* update ([#1633](https://github.com/lumen-oss/lux/pull/1633))

## [0.34.1](https://github.com/lumen-oss/lux/compare/v0.34.0...v0.34.1) `lux-cli` - 2026-06-30

### Other
- update Cargo.lock dependencies

## [0.44.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.43.3...lux-lib-v0.44.0) `lux-lib` - 2026-06-29

### Added
- *(config)* [**breaking**] add `luarc_file_name` option ([#1626](https://github.com/lumen-oss/lux/pull/1626))

## [0.34.0](https://github.com/lumen-oss/lux/compare/v0.33.8...v0.34.0) `lux-cli` - 2026-06-29

### Added
- *(config)* add `luarc_file_name` option ([#1626](https://github.com/lumen-oss/lux/pull/1626))

## [0.33.8](https://github.com/lumen-oss/lux/compare/v0.33.7...v0.33.8) `lux-cli` - 2026-06-27

### Other
- roll back `http` dependency to 1.4.0.
  Note: 1.4.2 causes a test failure.

## [0.1.1](https://github.com/lumen-oss/lux/compare/lux-macros-v0.1.0...lux-macros-v0.1.1) `lux-macros` - 2026-06-26

### Added
- *(lux-lua)* distribute Lua type definitions ([#1522](https://github.com/lumen-oss/lux/pull/1522))


## [0.43.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.43.2...lux-lib-v0.43.3) `lux-lib` - 2026-06-26

### Added
- *(lux-lua)* distribute Lua type definitions ([#1522](https://github.com/lumen-oss/lux/pull/1522))

## [0.33.7](https://github.com/lumen-oss/lux/compare/v0.33.6...v0.33.7) `lux-cli` - 2026-06-26

### Other
- update Cargo.lock dependencies

## [0.33.6](https://github.com/lumen-oss/lux/compare/v0.33.5...v0.33.6) `lux-cli` - 2026-06-26

### Other
- update Cargo.lock dependencies

## [0.33.5](https://github.com/lumen-oss/lux/compare/v0.33.4...v0.33.5) `lux-cli` - 2026-06-26

### Added
- *(lux-lua)* distribute Lua type definitions ([#1522](https://github.com/lumen-oss/lux/pull/1522))

## [0.33.4](https://github.com/lumen-oss/lux/compare/v0.33.3...v0.33.4) `lux-cli` - 2026-06-24

### Fixed
- *(cli/new)* properly parse precise SPDX license IDs ([#1614](https://github.com/lumen-oss/lux/pull/1614))

## [0.33.3](https://github.com/lumen-oss/lux/compare/v0.33.2...v0.33.3) `lux-cli` - 2026-06-23

### Added
- *(fmt)* add support for specifying directories and files ([#1609](https://github.com/lumen-oss/lux/pull/1609))

## [0.43.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.43.1...lux-lib-v0.43.2) `lux-lib` - 2026-06-22

### Added
- *(lua)* build as a DLL on windows ([#1607](https://github.com/lumen-oss/lux/pull/1607))

## [0.33.2](https://github.com/lumen-oss/lux/compare/v0.33.1...v0.33.2) `lux-cli` - 2026-06-22

### Other
- update Cargo.lock dependencies

## [0.43.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.43.0...lux-lib-v0.43.1) `lux-lib` - 2026-06-17

### Other
- update Cargo.toml dependencies

## [0.33.1](https://github.com/lumen-oss/lux/compare/v0.33.0...v0.33.1) `lux-cli` - 2026-06-17

### Added
- use `color_eyre` for colorful, consistent, and well formatted error reports ([#1601](https://github.com/lumen-oss/lux/pull/1601))

## [0.43.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.42.0...lux-lib-v0.43.0) `lux-lib` - 2026-06-16

### Added
- [**breaking**] remove `NotARemoteGitUrl` error
- *(git)* enable authentication like git CLI ([#1596](https://github.com/lumen-oss/lux/pull/1596))

### Fixed
- *(dependencies)* [**breaking**] improve git remote URL parsing ([#1595](https://github.com/lumen-oss/lux/pull/1595))

## [0.33.0](https://github.com/lumen-oss/lux/compare/v0.32.0...v0.33.0) `lux-cli` - 2026-06-16

### Fixed
- *(dependencies)* [**breaking**] improve git remote URL parsing ([#1595](https://github.com/lumen-oss/lux/pull/1595))

## [0.42.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.41.1...lux-lib-v0.42.0) `lux-lib` - 2026-06-15

### Added
- *(dist)* `lx dist flat-archive`
- config option to disable bin script wrapping ([#1586](https://github.com/lumen-oss/lux/pull/1586))
- `InstallProject` operation ([#1585](https://github.com/lumen-oss/lux/pull/1585))

### Fixed
- *(pack)* ensure atomicity of output archive ([#1588](https://github.com/lumen-oss/lux/pull/1588))

## [0.32.0](https://github.com/lumen-oss/lux/compare/v0.31.1...v0.32.0) `lux-cli` - 2026-06-15

### Added
- *(dist)* `lx dist flat-archive`
- `lx dist` skeleton
- config option to disable bin script wrapping ([#1586](https://github.com/lumen-oss/lux/pull/1586))

## [0.41.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.41.0...lux-lib-v0.41.1) `lux-lib` - 2026-06-05

### Added
- support globs in workplace member paths ([#1580](https://github.com/lumen-oss/lux/pull/1580))

## [0.41.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.40.3...lux-lib-v0.41.0) `lux-lib` - 2026-06-05

### Fixed
- *(fmt)* [**breaking**] allow workspace which resides in a different directory ([#1574](https://github.com/lumen-oss/lux/pull/1574))
- *(build)* [**breaking**] read-only file system error when `src/init.lua` exists ([#1573](https://github.com/lumen-oss/lux/pull/1573))

## [0.31.1](https://github.com/lumen-oss/lux/compare/v0.31.0...v0.31.1) `lux-cli` - 2026-06-05

### Other
- updated the following local packages: lux-lib

## [0.31.0](https://github.com/lumen-oss/lux/compare/v0.30.6...v0.31.0) `lux-cli` - 2026-06-05

### Dependencies
- *(deps)* bump octocrab from 0.51.0 to 0.53.0 ([#1564](https://github.com/lumen-oss/lux/pull/1564))

### Fixed
- *(fmt)* [**breaking**] allow workspace which resides in a different directory ([#1574](https://github.com/lumen-oss/lux/pull/1574))

## [0.40.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.40.2...lux-lib-v0.40.3) `lux-lib` - 2026-06-02

### Dependencies
- *(deps)* bump serial_test from 3.4.0 to 3.5.0 ([#1556](https://github.com/lumen-oss/lux/pull/1556))

## [0.30.6](https://github.com/lumen-oss/lux/compare/v0.30.5...v0.30.6) `lux-cli` - 2026-06-02

### Added
- *(generate-rockspec)* add `--porcelain` flag ([#1559](https://github.com/lumen-oss/lux/pull/1559))

## [0.30.5](https://github.com/lumen-oss/lux/compare/v0.30.4...v0.30.5) `lux-cli` - 2026-06-02

### Added
- *(pack)* support packing individual workspace members ([#1554](https://github.com/lumen-oss/lux/pull/1554))

### Dependencies
- *(deps)* bump serial_test from 3.4.0 to 3.5.0 ([#1556](https://github.com/lumen-oss/lux/pull/1556))

## [0.40.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.40.1...lux-lib-v0.40.2) `lux-lib` - 2026-05-31

### Fixed
- *(sync)* don't error on multiple projects with the same dependencies ([#1549](https://github.com/lumen-oss/lux/pull/1549))

## [0.30.4](https://github.com/lumen-oss/lux/compare/v0.30.3...v0.30.4) `lux-cli` - 2026-05-31

### Other
- updated the following local packages: lux-lib

## [0.40.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.40.0...lux-lib-v0.40.1) `lux-lib` - 2026-05-28

### Added
- *(generate-lua)* generate long-delimiter multiline printable strings ([#1537](https://github.com/lumen-oss/lux/pull/1537))

## [0.30.3](https://github.com/lumen-oss/lux/compare/v0.30.2...v0.30.3) `lux-cli` - 2026-05-28

### Other
- update Cargo.lock dependencies

## [0.40.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.39.1...lux-lib-v0.40.0) `lux-lib` - 2026-05-27

### Added
- *(gen-rockspec)* [**breaking**] fail if invalid Lua was generated ([#1533](https://github.com/lumen-oss/lux/pull/1533))

### Fixed
- *(generate-lua)* properly escape string contents ([#1534](https://github.com/lumen-oss/lux/pull/1534))

## [0.30.2](https://github.com/lumen-oss/lux/compare/v0.30.1...v0.30.2) `lux-cli` - 2026-05-27

### Other
- updated the following local packages: lux-lib

## [0.39.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.39.0...lux-lib-v0.39.1) `lux-lib` - 2026-05-26

### Fixed
- *(test)* only infer dependencies if unspecified ([#1526](https://github.com/lumen-oss/lux/pull/1526))

## [0.39.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.38.3...lux-lib-v0.39.0) `lux-lib` - 2026-05-26

### Added
- support local dependencies ([#1508](https://github.com/lumen-oss/lux/pull/1508))
- support workspaces with multiple projects ([#1503](https://github.com/lumen-oss/lux/pull/1503))

### Other
- update flake.lock ([#1521](https://github.com/lumen-oss/lux/pull/1521))

## [0.30.1](https://github.com/lumen-oss/lux/compare/v0.30.0...v0.30.1) `lux-cli` - 2026-05-26

### Fixed
- *(cli/run)* ensure unique `--package` argument ([#1527](https://github.com/lumen-oss/lux/pull/1527))

## [0.30.0](https://github.com/lumen-oss/lux/compare/v0.29.3...v0.30.0) `lux-cli` - 2026-05-26

### Added
- support local dependencies ([#1508](https://github.com/lumen-oss/lux/pull/1508))
- support workspaces with multiple projects ([#1503](https://github.com/lumen-oss/lux/pull/1503))

### Dependencies
- *(deps)* bump git2 from 0.20.4 to 0.21.0 ([#1516](https://github.com/lumen-oss/lux/pull/1516))

### Other
- update flake.lock ([#1521](https://github.com/lumen-oss/lux/pull/1521))

## [0.38.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.38.2...lux-lib-v0.38.3) `lux-lib` - 2026-05-19

### Added
- *(lua)* restore platform build targets and add freebsd support ([#1514](https://github.com/lumen-oss/lux/pull/1514))

## [0.29.3](https://github.com/lumen-oss/lux/compare/v0.29.2...v0.29.3) `lux-cli` - 2026-05-19

### Other
- updated the following local packages: lux-lib

## [0.38.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.38.1...lux-lib-v0.38.2) `lux-lib` - 2026-05-18

### Dependencies
- *(deps)* bump shlex from 1.3.0 to 2.0.1 ([#1512](https://github.com/lumen-oss/lux/pull/1512))

## [0.29.2](https://github.com/lumen-oss/lux/compare/v0.29.1...v0.29.2) `lux-cli` - 2026-05-18

### Dependencies
- *(deps)* bump octocrab from 0.50.0 to 0.51.0 ([#1511](https://github.com/lumen-oss/lux/pull/1511))

## [0.38.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.38.0...lux-lib-v0.38.1) `lux-lib` - 2026-05-14

### Added
- *(format)* luafmt backend ([#1505](https://github.com/lumen-oss/lux/pull/1505))

## [0.29.1](https://github.com/lumen-oss/lux/compare/v0.29.0...v0.29.1) `lux-cli` - 2026-05-14

### Added
- *(format)* luafmt backend ([#1505](https://github.com/lumen-oss/lux/pull/1505))

## [0.38.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.37.2...lux-lib-v0.38.0) `lux-lib` - 2026-05-09

### Added
- [**breaking**] set user agent header for web requests ([#1481](https://github.com/lumen-oss/lux/pull/1481))

## [0.29.0](https://github.com/lumen-oss/lux/compare/v0.28.9...v0.29.0) `lux-cli` - 2026-05-09

### Added
- [**breaking**] set user agent header for web requests ([#1481](https://github.com/lumen-oss/lux/pull/1481))

## [0.37.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.37.1...lux-lib-v0.37.2) `lux-lib` - 2026-05-06

### Dependencies
- *(deps)* bump chumsky from 0.12.0 to 0.13.0 ([#1489](https://github.com/lumen-oss/lux/pull/1489))

## [0.28.9](https://github.com/lumen-oss/lux/compare/v0.28.8...v0.28.9) `lux-cli` - 2026-05-06

### Other
- update Cargo.lock dependencies

## [0.37.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.37.0...lux-lib-v0.37.1) `lux-lib` - 2026-05-05

### Added
- *(rockspec)* support non-lua file extensions in `install.lua` ([#1487](https://github.com/lumen-oss/lux/pull/1487))

## [0.28.8](https://github.com/lumen-oss/lux/compare/v0.28.7...v0.28.8) `lux-cli` - 2026-05-05

### Dependencies
- *(deps)* bump octocrab from 0.49.7 to 0.50.0 ([#1486](https://github.com/lumen-oss/lux/pull/1486))

## [0.37.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.36.4...lux-lib-v0.37.0) `lux-lib` - 2026-05-04

### Dependencies
- *(deps)* bump diffy from 0.4.2 to 0.5.0 ([#1478](https://github.com/lumen-oss/lux/pull/1478))
- *(deps)* bump zip from 8.5.1 to 8.6.0 ([#1476](https://github.com/lumen-oss/lux/pull/1476))

### Fixed
- *(sync)* flipped expected/got in integrity mismatch error

## [0.28.7](https://github.com/lumen-oss/lux/compare/v0.28.6...v0.28.7) `lux-cli` - 2026-05-04

### Added
- *(fmt)* source editorconfig for emmylua-codestyle ([#1483](https://github.com/lumen-oss/lux/pull/1483))

## [0.28.6](https://github.com/lumen-oss/lux/compare/v0.28.5...v0.28.6) `lux-cli` - 2026-04-26

### Added
- *(fmt)* source editorconfig for stylua ([#1472](https://github.com/lumen-oss/lux/pull/1472))

### Fixed
- *(fmt)* allow specifying relative paths ([#1473](https://github.com/lumen-oss/lux/pull/1473))

## [0.36.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.36.3...lux-lib-v0.36.4) `lux-lib` - 2026-04-25

### Other
- update Cargo.toml dependencies

## [0.28.5](https://github.com/lumen-oss/lux/compare/v0.28.4...v0.28.5) `lux-cli` - 2026-04-25

### Other
- update Cargo.toml dependencies

## [0.28.4](https://github.com/lumen-oss/lux/compare/v0.28.3...v0.28.4) `lux-cli` - 2026-04-24

### Other
- update Cargo.lock dependencies

## [0.36.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.36.2...lux-lib-v0.36.3) `lux-lib` - 2026-04-23

### Dependencies
- *(deps)* bump nix-nar from 0.3.1 to 0.4.0 ([#1459](https://github.com/lumen-oss/lux/pull/1459))

## [0.28.3](https://github.com/lumen-oss/lux/compare/v0.28.2...v0.28.3) `lux-cli` - 2026-04-23

### Other
- update Cargo.lock dependencies

## [0.36.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.36.1...lux-lib-v0.36.2) `lux-lib` - 2026-04-15

### Fixed
- *(build/rust-mlua)* drop lib prefix on Windows

## `lux-lib` - [0.36.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.36.0...lux-lib-v0.36.1) - 2026-04-14

### Added
- `no_prompt` option ([#1441](https://github.com/lumen-oss/lux/pull/1441))

## `lux-lib` - [0.36.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.35.0...lux-lib-v0.36.0) - 2026-04-08

### Added
- *(build)* include `.cargo` directory in project files ([#1436](https://github.com/lumen-oss/lux/pull/1436))
- [**breaking**] reduce `ProjectEditError` enum variant size by boxing ([#1435](https://github.com/lumen-oss/lux/pull/1435))
- [**breaking**] remove From<bool> for BuildBehaviour ([#1425](https://github.com/lumen-oss/lux/pull/1425))

### Dependencies
- *(deps)* bump zip from 8.4.0 to 8.5.0 ([#1431](https://github.com/lumen-oss/lux/pull/1431))
- *(deps)* bulk update ([#1420](https://github.com/lumen-oss/lux/pull/1420))

## `lux-lib` - [0.35.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.34.4...lux-lib-v0.35.0) - 2026-03-29

### Dependencies
- *(deps)* bump insta from 1.46.0 to 1.47.0 ([#1417](https://github.com/lumen-oss/lux/pull/1417))
- *(deps)* bump proptest from 1.10.0 to 1.11.0 ([#1412](https://github.com/lumen-oss/lux/pull/1412))

## `lux-lib` - [0.34.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.34.3...lux-lib-v0.34.4) - 2026-03-24

### Added
- *(sync)* if package files are deleted then redownload the package
- add `lx sync` command

### Dependencies
- *(deps)* bump zip from 8.3.0 to 8.4.0 ([#1405](https://github.com/lumen-oss/lux/pull/1405))
- *(deps)* bump vfs from 0.12.2 to 0.13.0 ([#1401](https://github.com/lumen-oss/lux/pull/1401))
- *(deps)* bump zip from 8.2.0 to 8.3.0 ([#1392](https://github.com/lumen-oss/lux/pull/1392))

## `lux-lib` - [0.34.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.34.2...lux-lib-v0.34.3) - 2026-03-20

### Added
- convert `DisplayAsLuaKV` into a derive macro

## `lux-lib` - [0.34.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.34.1...lux-lib-v0.34.2) - 2026-03-19

### Dependencies
- *(deps)* bump clap from 4.5.60 to 4.6.0 ([#1386](https://github.com/lumen-oss/lux/pull/1386))

### Fixed
- add missing DisplayAsLuaKV implementation for `cargo_extra_args`

## `lux-lib` - [0.34.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.34.0...lux-lib-v0.34.1) - 2026-03-12

### Fixed
- run `harper-cli` on README and fix mistakes

## `lux-lib` - [0.34.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.33.0...lux-lib-v0.34.0) - 2026-03-12

### Added
- port all mlua-specific code to lux-lua
- unify deserialization system to accommodate piccolo
- use `piccolo` for sandboxed evaluation of rockspecs
- hotswap FromLua with Deserialize

### Dependencies
- *(deps)* bump toml and toml_edit ([#1373](https://github.com/lumen-oss/lux/pull/1373))
- *(deps)* bump zip from 8.1.0 to 8.2.0 ([#1365](https://github.com/lumen-oss/lux/pull/1365))

### Other
- move to our fork of piccolo for proper versioning
- update codebase to latest piccolo
- update piccolo to our fork

## `lux-lib` - [0.34.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.33.0...lux-lib-v0.34.0) - 2026-03-12

### Added
- port all mlua-specific code to lux-lua
- unify deserialization system to accommodate piccolo
- use `piccolo` for sandboxed evaluation of rockspecs
- hotswap FromLua with Deserialize

### Dependencies
- *(deps)* bump toml and toml_edit ([#1373](https://github.com/lumen-oss/lux/pull/1373))
- *(deps)* bump zip from 8.1.0 to 8.2.0 ([#1365](https://github.com/lumen-oss/lux/pull/1365))

### Other
- move to our fork of piccolo for proper versioning
- update codebase to latest piccolo
- update piccolo to our fork

## `lux-lib` - [0.33.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.32.2...lux-lib-v0.33.0) - 2026-02-23

### Dependencies
- *(deps)* bump serial_test from 3.3.1 to 3.4.0 ([#1358](https://github.com/lumen-oss/lux/pull/1358))
- *(deps)* bump zip from 8.0.0 to 8.1.0 ([#1351](https://github.com/lumen-oss/lux/pull/1351))
- *(deps)* bump zip from 7.4.0 to 8.0.0 ([#1350](https://github.com/lumen-oss/lux/pull/1350))
- *(deps)* bump bon from 3.8.1 to 3.9.0 ([#1347](https://github.com/lumen-oss/lux/pull/1347))

## `lux-lib` - [0.32.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.32.1...lux-lib-v0.32.2) - 2026-02-09

### Added
- (unofficial) Android compilation target support ([#1338](https://github.com/lumen-oss/lux/pull/1338))

### Other
- *(deps)* bulk update ([#1339](https://github.com/lumen-oss/lux/pull/1339))
- *(readme)* update package badge ([#1336](https://github.com/lumen-oss/lux/pull/1336))
- *(deps)* bump zip from 7.3.0 to 7.4.0 ([#1333](https://github.com/lumen-oss/lux/pull/1333))
- *(deps)* bump proptest from 1.9.0 to 1.10.0 ([#1332](https://github.com/lumen-oss/lux/pull/1332))
- *(deps)* bump zip from 7.2.0 to 7.3.0 ([#1331](https://github.com/lumen-oss/lux/pull/1331))
- *(readme)* add missing Lua 5.5 reference
- *(nix)* don't export `$HOME` ([#1328](https://github.com/lumen-oss/lux/pull/1328))

## `lux-lib` - [0.32.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.32.0...lux-lib-v0.32.1) - 2026-01-30

### Other
- *(readme)* add xtask snippet for Lua 5.5

## `lux-lib` - [0.32.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.31.2...lux-lib-v0.32.0) - 2026-01-29

### Added
- [**breaking**] support lua 5.5 ([#1258](https://github.com/lumen-oss/lux/pull/1258))
- enable luau sandbox mode when loading luarocks manifest
- enable luau sandbox mode when loading remote rockspecs
- enable luau sandbox mode when detecting Lua bin scripts
- enable luau sandbox mode when loading rock manifests
- enable luau sandbox mode when loading `extra.rockspec`
- enable luau sandbox mode when loading rockspecs
- *(lux-cli)* vendor with luau for sandboxing ([#1309](https://github.com/lumen-oss/lux/pull/1309))

### Fixed
- *(build)* substitute variables in rockspec modules ([#1317](https://github.com/lumen-oss/lux/pull/1317))

### Other
- *(readme)* update luacheck url ([#1319](https://github.com/lumen-oss/lux/pull/1319))
- *(build)* simplify Lua script detection ([#1308](https://github.com/lumen-oss/lux/pull/1308))

## `lux-lib` - [0.31.2](https://github.com/lumen-oss/lux/releases/tag/lux-lib-v0.31.2) - 2026-01-21

### Fixed
- *(test/busted-nlua)* unbreak on macOS ([#1304](https://github.com/lumen-oss/lux/pull/1304))

### Other
- release ([#1306](https://github.com/lumen-oss/lux/pull/1306))

## `lux-lib` - [0.31.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.31.1...lux-lib-v0.31.2) - 2026-01-21

### Fixed
- *(test/busted-nlua)* unbreak on macOS ([#1304](https://github.com/lumen-oss/lux/pull/1304))

## `lux-lib` - [0.31.1](https://github.com/lumen-oss/lux/releases/tag/lux-lib-v0.31.1) - 2026-01-21

### Fixed
- *(build/builtin)* pass `LIBFLAG` and `LDFLAGS` to linker ([#1300](https://github.com/lumen-oss/lux/pull/1300))
- *(test/busted-nlua)* ignore lua in `.busted` config file ([#1303](https://github.com/lumen-oss/lux/pull/1303))

### Other
- release ([#1301](https://github.com/lumen-oss/lux/pull/1301))
- *(deps)* bump zip from 7.0.0 to 7.2.0 ([#1299](https://github.com/lumen-oss/lux/pull/1299))

## `lux-lib` - [0.31.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.31.0...lux-lib-v0.31.1) - 2026-01-21

### Fixed
- *(build/builtin)* pass `LIBFLAG` and `LDFLAGS` to linker ([#1300](https://github.com/lumen-oss/lux/pull/1300))
- *(test/busted-nlua)* ignore lua in `.busted` config file ([#1303](https://github.com/lumen-oss/lux/pull/1303))

### Other
- *(deps)* bump zip from 7.0.0 to 7.2.0 ([#1299](https://github.com/lumen-oss/lux/pull/1299))

## `lux-lib` - [0.31.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.30.5...lux-lib-v0.31.0) - 2026-01-17

### Added
- [**breaking**] option to build with vendored directory ([#1283](https://github.com/lumen-oss/lux/pull/1283))
- `vendor` command

## `lux-lib` - [0.30.5](https://github.com/lumen-oss/lux/compare/lux-lib-v0.30.4...lux-lib-v0.30.5) - 2026-01-15

### Other
- split manifest module ([#1287](https://github.com/lumen-oss/lux/pull/1287))

## `lux-lib` - [0.30.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.30.3...lux-lib-v0.30.4) - 2026-01-12

### Fixed
- *(build)* better inferring of `source.dir` ([#1279](https://github.com/lumen-oss/lux/pull/1279))

### Other
- *(deps)* bump insta from 1.45.0 to 1.46.0 ([#1276](https://github.com/lumen-oss/lux/pull/1276))
- *(deps)* bump serde-enum-str from 0.4.0 to 0.5.0 ([#1274](https://github.com/lumen-oss/lux/pull/1274))
- *(deps)* bump serial_test from 3.2.0 to 3.3.1 ([#1272](https://github.com/lumen-oss/lux/pull/1272))
- enable install_binary_rock test only on x86_64-linux ([#1181](https://github.com/lumen-oss/lux/pull/1181))

## `lux-lib` - [0.30.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.30.2...lux-lib-v0.30.3) - 2025-12-24

### Added
- improved logic for `source.dir` auto-detection ([#1262](https://github.com/lumen-oss/lux/pull/1262))
- better error message on copy lua module failure ([#1261](https://github.com/lumen-oss/lux/pull/1261))

### Other
- *(deps)* bump zip from 6.0.0 to 7.0.0 ([#1255](https://github.com/lumen-oss/lux/pull/1255))
- *(deps)* bump insta from 1.44.3 to 1.45.0 ([#1254](https://github.com/lumen-oss/lux/pull/1254))
- *(deps)* bump chumsky from 0.11.2 to 0.12.0 ([#1251](https://github.com/lumen-oss/lux/pull/1251))

## `lux-lib` - [0.30.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.30.1...lux-lib-v0.30.2) - 2025-12-12

### Fixed
- compilation error due to unused import

### Other
- *(deps)* update tree-sitter

## `lux-lib` - [0.30.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.30.0...lux-lib-v0.30.1) - 2025-12-12

### Other
- *(deps)* bump tree-sitter-config from 0.25.10 to 0.26.2 ([#1242](https://github.com/lumen-oss/lux/pull/1242))

## `lux-lib` - [0.30.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.29.0...lux-lib-v0.30.0) - 2025-12-06

### Fixed
- *(exec)* [**breaking**] always build project first ([#1236](https://github.com/lumen-oss/lux/pull/1236))

## `lux-lib` - [0.29.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.28.5...lux-lib-v0.29.0) - 2025-12-03

### Added
- [**breaking**] various error type and message improvements ([#1229](https://github.com/lumen-oss/lux/pull/1229))
- better error message on project lua version mismatch ([#1228](https://github.com/lumen-oss/lux/pull/1228))
- dependencies update + better error messages when failing to parse rockspec ([#1202](https://github.com/lumen-oss/lux/pull/1202))

### Other
- [**breaking**] disallow panic, expect and unwrap ([#1223](https://github.com/lumen-oss/lux/pull/1223))

## `lux-lib` - [0.28.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.28.2...lux-lib-v0.28.3) - 2025-11-30

### Fixed
- *(upload)* broken detection of existing package version
- *(upload)* fail if luarocks.org retruns non-OK status on check
- improve version detection when generating rockspec

### Other
- *(upload)* make `rock_exists` private
- fix clippy warnings
- *(deps)* bump insta from 1.43.2 to 1.44.0 ([#1203](https://github.com/lumen-oss/lux/pull/1203))
- *(deps)* bump bytes from 1.10.1 to 1.11.0 ([#1199](https://github.com/lumen-oss/lux/pull/1199))

## `lux-lib` - [0.28.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.28.1...lux-lib-v0.28.2) - 2025-11-10

### Fixed
- *(install)* quote Lua executable path in bin wrappers ([#1194](https://github.com/lumen-oss/lux/pull/1194))

## `lux-lib` - [0.28.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.28.0...lux-lib-v0.28.1) - 2025-11-05

### Added
- *(git)* add ssh auth callback ([#1152](https://github.com/lumen-oss/lux/pull/1152))

### Fixed
- *(install-lua)* confusing error message when dependency is missing ([#1187](https://github.com/lumen-oss/lux/pull/1187))

## `lux-lib` - [0.28.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.27.2...lux-lib-v0.28.0) - 2025-11-04

### Fixed
- don't generate test table in rockspec ([#1179](https://github.com/lumen-oss/lux/pull/1179))
- *(sync)* prevent trying to uninstall from wrong tree

### Other
- *(uninstall)* [**breaking**] use `bon::Builder`

## `lux-lib` - [0.27.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.27.1...lux-lib-v0.27.2) - 2025-11-03

### Fixed
- *(test)* correct test executable in error message

## `lux-lib` - [0.27.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.26.5...lux-lib-v0.27.0) - 2025-11-02

### Added
- [**breaking**] use `org.lumenlabs.lux` as identifier ([#1163](https://github.com/lumen-oss/lux/pull/1163))

### Fixed
- *(cli/shell)* install Lua version if missing
- *(cli/lua)* install Lua version if missing

## `lux-lib` - [0.26.4](https://github.com/lumen-oss/lux/compare/lux-lib-v0.26.3...lux-lib-v0.26.4) - 2025-10-29

### Other
- *(deps)* bump proptest from 1.8.0 to 1.9.0 ([#1146](https://github.com/lumen-oss/lux/pull/1146))

## `lux-lib` - [0.26.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.26.2...lux-lib-v0.26.3) - 2025-10-21

### Added
- *(run_lua)* detect if lux-lua is available in a lua wrapper ([#1141](https://github.com/lumen-oss/lux/pull/1141))

## `lux-lib` - [0.26.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.26.0...lux-lib-v0.26.1) - 2025-10-15

### Fixed
- *(windows)* unset readonly attribute before cleaning .git directory ([#1124](https://github.com/lumen-oss/lux/pull/1124))

## `lux-lib` - [0.26.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.25.2...lux-lib-v0.26.0) - 2025-10-15

### Added
- [**breaking**] more detailed error messages when failing to fetch sources ([#1121](https://github.com/lumen-oss/lux/pull/1121))

## `lux-lib` - [0.25.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.25.1...lux-lib-v0.25.2) - 2025-10-12

### Fixed
- 'not a tag' panic when generating rockspec ([#1116](https://github.com/lumen-oss/lux/pull/1116))

### Other
- *(deps)* bump bon to 3.8.0 ([#1104](https://github.com/lumen-oss/lux/pull/1104))
- *(deps)* bump zip from 5.1.1 to 6.0.0 ([#1111](https://github.com/lumen-oss/lux/pull/1111))
- update README to reflect .luarc generation

## `lux-lib` - [0.25.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.25.0...lux-lib-v0.25.1) - 2025-09-24

### Fixed
- don't download remote manifest if is there is nothing to install ([#1091](https://github.com/lumen-oss/lux/pull/1091))
- *(lua)* failure to install when path contains spaces ([#1085](https://github.com/lumen-oss/lux/pull/1085))

### Other
- update homepage and PKGBUILD conflicts
- *(deps)* bump proptest from 1.7.0 to 1.8.0 ([#1084](https://github.com/lumen-oss/lux/pull/1084))
- *(readme)* add note about statically linking gpgme

## `lux-lib` - [0.25.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.24.1...lux-lib-v0.25.0) - 2025-09-17

### Added
- [**breaking**] don't expose `git-url-parse` types ([#1073](https://github.com/lumen-oss/lux/pull/1073))

### Other
- *(deps)* replace unmaintained `tempdir` with `tempfile` ([#1074](https://github.com/lumen-oss/lux/pull/1074))

## `lux-lib` - [0.24.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.24.0...lux-lib-v0.24.1) - 2025-09-15

### Other
- *(deps)* bulk update ([#1066](https://github.com/lumen-oss/lux/pull/1066))
- *(docs)* rename nvim-neorocks -> lumen-oss ([#1057](https://github.com/lumen-oss/lux/pull/1057))
- *(deps)* bump zip from 5.0.0 to 5.1.0 ([#1056](https://github.com/lumen-oss/lux/pull/1056))
- *(deps)* bump zip from 4.6.0 to 5.0.0 ([#1053](https://github.com/lumen-oss/lux/pull/1053))
- *(deps)* bump zip from 4.5.0 to 4.6.0 ([#1048](https://github.com/lumen-oss/lux/pull/1048))
- *(readme)* exclude unsupported repos in packaging status badge

## `lux-lib` - [0.21.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.20.0...lux-lib-v0.21.0) - 2025-08-14

### Other
- *(operations)* [**breaking**] rename `Remove` to `Uninstall` for consistent terminology ([#795](https://github.com/lumen-oss/lux/pull/795))

## `lux-lib` - [0.20.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.19.3...lux-lib-v0.20.0) - 2025-08-14

### Other
- [**breaking**] binary package distributions ([#877](https://github.com/lumen-oss/lux/pull/877))

## `lux-lib` - [0.19.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.19.2...lux-lib-v0.19.3) - 2025-08-13

### Fixed
- *(lua)* improvements to detecting/installing ([#976](https://github.com/lumen-oss/lux/pull/976))

### Other
- *(deps)* bump bon from 3.6.3 to 3.7.0 ([#971](https://github.com/lumen-oss/lux/pull/971))

## `lux-lib` - [0.19.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.19.0...lux-lib-v0.19.1) - 2025-08-05

### Added
- `lx check` command for luaCATS typechecks ([#849](https://github.com/lumen-oss/lux/pull/849))

## `lux-lib` - [0.19.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.18.1...lux-lib-v0.19.0) - 2025-08-03

### Added
- *(lockfile)* diff-friendly entrypoints ([#948](https://github.com/lumen-oss/lux/pull/948))
- *(build)* [**breaking**] pass in `LuaInstallation`
- [**breaking**] manage lua installations internally

### Other
- *(build)* [**breaking**] tidy up builder

## `lux-lib` - [0.18.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.17.0...lux-lib-v0.18.0) - 2025-07-31

### Added
- *(cli)* [**breaking**] rename `check` -> `lint` ([#836](https://github.com/lumen-oss/lux/pull/836))

## `lux-lib` - [0.17.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.16.1...lux-lib-v0.17.0) - 2025-07-30

### Fixed
- *(rockspec)* [**breaking**] support list elements in install spec ([#939](https://github.com/lumen-oss/lux/pull/939))

## `lux-lib` - [0.16.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.16.0...lux-lib-v0.16.1) - 2025-07-25

### Added
- expand variables in `source` `.dir`, `.file` and `.tag` ([#915](https://github.com/lumen-oss/lux/pull/915))

### Fixed
- *(build)* support multiline scripts in `command` backend ([#918](https://github.com/lumen-oss/lux/pull/918))
- search upwards when substituting `$(REF)` ([#917](https://github.com/lumen-oss/lux/pull/917))

### Other
- *(readme)* update feature list

## `lux-lib` - [0.16.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.15.1...lux-lib-v0.16.0) - 2025-07-23

### Added
- [**breaking**] auto-generate `.luarc.json` ([#910](https://github.com/lumen-oss/lux/pull/910))

### Other
- move shared dependencies to workspace manifest ([#908](https://github.com/lumen-oss/lux/pull/908))

## `lux-lib` - [0.15.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.15.0...lux-lib-v0.15.1) - 2025-07-23

### Added
- pretty-print generated lua code ([#907](https://github.com/lumen-oss/lux/pull/907))
- more detailed error message when variable substitution fails ([#905](https://github.com/lumen-oss/lux/pull/905))

## `lux-lib` - [0.14.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.14.0...lux-lib-v0.14.1) - 2025-07-22

### Fixed
- incorrect install path when installing packed rock ([#896](https://github.com/lumen-oss/lux/pull/896))
- fall back to unzipped manifest on HEAD request ([#895](https://github.com/lumen-oss/lux/pull/895))

### Other
- *(deps)* bump nonempty from 0.11.0 to 0.12.0 ([#894](https://github.com/lumen-oss/lux/pull/894))
- update flake.lock ([#882](https://github.com/lumen-oss/lux/pull/882))
- clarify cross-compilation comment

## `lux-lib` - [0.14.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.13.2...lux-lib-v0.14.0) - 2025-07-21

### Added
- fall back to unzipped manifest ([#890](https://github.com/lumen-oss/lux/pull/890))
- *(build)* [**breaking**] more output in verbose mode ([#876](https://github.com/lumen-oss/lux/pull/876))

### Fixed
- *(pack)* write `rock_manifest` using luarocks structure ([#887](https://github.com/lumen-oss/lux/pull/887))
- *(install)* don't install build dependencies of binary rocks ([#888](https://github.com/lumen-oss/lux/pull/888))
- [**breaking**] support transitive build dependencies ([#883](https://github.com/lumen-oss/lux/pull/883))

### Other
- *(test-resources)* sample-projects subdirectory
- *(deps)* bump mlua from 0.10.3 to 0.10.5 ([#875](https://github.com/lumen-oss/lux/pull/875))

## `lux-lib` - [0.13.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.13.1...lux-lib-v0.13.2) - 2025-07-15

### Fixed
- *(lux.toml)* bad conversion of deploy spec to lua ([#871](https://github.com/lumen-oss/lux/pull/871))

## `lux-lib` - [0.13.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.12.1...lux-lib-v0.13.0) - 2025-07-14

### Fixed
- *(build)* [**breaking**] always install and use build dependencies ([#865](https://github.com/lumen-oss/lux/pull/865))

## `lux-lib` - [0.12.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.12.0...lux-lib-v0.12.1) - 2025-07-12

### Fixed
- *(build)* relax `source.dir` inferring logic ([#859](https://github.com/lumen-oss/lux/pull/859))
- *(config)* TOML configs overridden by defaults ([#858](https://github.com/lumen-oss/lux/pull/858))

### Other
- *(deps)* bump zip from 4.2.0 to 4.3.0 ([#850](https://github.com/lumen-oss/lux/pull/850))
- *(deps)* bump toml_edit from 0.22.26 to 0.23.0 ([#847](https://github.com/lumen-oss/lux/pull/847))
- *(deps)* bump toml from 0.8.22 to 0.9.0 ([#846](https://github.com/lumen-oss/lux/pull/846))

## `lux-lib` - [0.12.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.11.0...lux-lib-v0.12.0) - 2025-07-08

### Fixed
- *(build)* [**breaking**] `copy_directorys` drops subdirectories ([#842](https://github.com/lumen-oss/lux/pull/842))
- *(build)* install conf files to etc/conf ([#841](https://github.com/lumen-oss/lux/pull/841))

## `lux-lib` - [0.11.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.10.1...lux-lib-v0.11.0) - 2025-07-07

### Added
- *(lux-lua)* state functions and search functionality ([#781](https://github.com/lumen-oss/lux/pull/781))
- use `--verbose` flag to enable compiler warnings ([#833](https://github.com/lumen-oss/lux/pull/833))
- *(install)* support rocks with only .src.rock sources ([#823](https://github.com/lumen-oss/lux/pull/823))

### Fixed
- fix!(cli): `lx pack` broken in projects ([#821](https://github.com/lumen-oss/lux/pull/821))
- *(build/command)* make `_command` fields optional ([#832](https://github.com/lumen-oss/lux/pull/832))

### Other
- *(build)* [**breaking**] don't expose `BuildBackend` trait ([#826](https://github.com/lumen-oss/lux/pull/826))
- *(build)* [**breaking**] use Builder pattern for `BuildBackend` trait ([#825](https://github.com/lumen-oss/lux/pull/825))
- [**breaking**] `_prepended` for `PackagePath`
- *(build)* [**breaking**] `lua_rockspec::Build` -> `build::backend::BuildBackend` ([#824](https://github.com/lumen-oss/lux/pull/824))
- *(deps)* bump tokio from 1.45.0 to 1.46.0 ([#827](https://github.com/lumen-oss/lux/pull/827))

## `lux-lib` - [0.10.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.10.0...lux-lib-v0.10.1) - 2025-06-27

### Added
- *(cli)* set `LUA_INIT` for `lx exec`
- feat!(cli): add `--no-loader` flag to repl and run commands

### Fixed
- only run repl initialisation in repl

### Other
- *(deps)* bump md5 from 0.7.0 to 0.8.0 ([#816](https://github.com/lumen-oss/lux/pull/816))
- *(deps)* bump zip from 4.1.0 to 4.2.0 ([#814](https://github.com/lumen-oss/lux/pull/814))
- *(deps)* bump lua-src from 547.0.0 to 548.1.1 ([#782](https://github.com/lumen-oss/lux/pull/782))

## `lux-lib` - [0.10.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.9.2...lux-lib-v0.10.0) - 2025-06-17

### Added
- *(repl)* add project to welcome message

### Fixed
- [**breaking**] only alias `exit` to `os.exit()` in repl

### Other
- *(deps)* bump zip from 4.0.0 to 4.1.0 ([#800](https://github.com/lumen-oss/lux/pull/800))

## `lux-lib` - [0.9.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.9.0...lux-lib-v0.9.1) - 2025-06-14

### Added
- busted-nlua test backend ([#769](https://github.com/lumen-oss/lux/pull/769))
- *(rockspec)* support `gitrec+` prefixes ([#786](https://github.com/lumen-oss/lux/pull/786))

### Other
- *(licensing)* MIT -> LGPL-3.0+ ([#778](https://github.com/lumen-oss/lux/pull/778))
- *(cargo.toml)* use repository instead of homepage ([#779](https://github.com/lumen-oss/lux/pull/779))

## `lux-lib` - [0.9.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.8.0...lux-lib-v0.9.0) - 2025-06-09

### Added
- [**breaking**] `--test` and `--build` flags for `lx lua` ([#774](https://github.com/lumen-oss/lux/pull/774))
- *(cli)* flag to override variables ([#765](https://github.com/lumen-oss/lux/pull/765))

### Fixed
- fix!(install): properly link transitive dependencies ([#771](https://github.com/lumen-oss/lux/pull/771))
- properly quote complex keys when generating rockspec
- don't set `LUA_INIT` if lux-lua not present ([#763](https://github.com/lumen-oss/lux/pull/763))
- *(build)* lua binaries not wrapped properly ([#766](https://github.com/lumen-oss/lux/pull/766))

### Other
- *(deps)* bump proptest from 1.6.0 to 1.7.0 ([#776](https://github.com/lumen-oss/lux/pull/776))
- *(deps)* bump which from 7.0.3 to 8.0.0 ([#772](https://github.com/lumen-oss/lux/pull/772))
- refactor!(lua-rockspec): split out lua from dependencies ([#730](https://github.com/lumen-oss/lux/pull/730))

## `lux-lib` - [0.8.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.7.0...lux-lib-v0.8.0) - 2025-06-01

### Added
- feat!(test): full test spec implementation ([#759](https://github.com/lumen-oss/lux/pull/759))
- [**breaking**] lux.toml source templates ([#704](https://github.com/lumen-oss/lux/pull/704))
- substitute variables from environment
- [**breaking**] make `HasVariables` trait `pub(crate)`
- add .gitignore to install tree root ([#753](https://github.com/lumen-oss/lux/pull/753))
- feat!(cli/check): respect ignore files by default ([#749](https://github.com/lumen-oss/lux/pull/749))

### Fixed
- [**breaking**] more robust lua binary detection ([#757](https://github.com/lumen-oss/lux/pull/757))
- [**breaking**] always wrap lua bin scripts ([#756](https://github.com/lumen-oss/lux/pull/756))

### Other
- follow-up fix for source url templates

## `lux-lib` - [0.7.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.6.2...lux-lib-v0.7.0) - 2025-05-25

### Fixed
- fix!(build/builtin): use external_dependency info
- properly capture command output
- variable substitution for `LUA_BINDIR`
- external_dependencies variable substitutions
- rock_manifest parsing error
- external dependencies not finding libraries via pkg-config
- fall back to `all.rock` when downloading packed rocks
- add checks to prevent trying to unpack HTML response ([#735](https://github.com/lumen-oss/lux/pull/735))
- [**breaking**] bin scripts installed into tree's root ([#724](https://github.com/lumen-oss/lux/pull/724))

### Other
- add gnum4 to devShell
- *(deps)* bump zip from 3.0.0 to 4.0.0 ([#728](https://github.com/lumen-oss/lux/pull/728))

## `lux-lib` - [0.6.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.6.1...lux-lib-v0.6.2) - 2025-05-21

### Fixed
- unable to parse large luarocks manifest ([#726](https://github.com/lumen-oss/lux/pull/726))

### Other
- *(deps)* upgrade ([#712](https://github.com/lumen-oss/lux/pull/712))

## `lux-lib` - [0.6.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.6.0...lux-lib-v0.6.1) - 2025-05-16

### Fixed
- error when luajit is not aliased to lua ([#707](https://github.com/lumen-oss/lux/pull/707))

### Other
- *(deps)* bump zip from 2.6.0 to 3.0.0 ([#705](https://github.com/lumen-oss/lux/pull/705))

## `lux-lib` - [0.6.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.5.0...lux-lib-v0.6.0) - 2025-05-14

### Added
- more detailed zip error messages ([#701](https://github.com/lumen-oss/lux/pull/701))
- [**breaking**] separate project from config ([#692](https://github.com/lumen-oss/lux/pull/692))

### Fixed
- [**breaking**] luajit version autodetection + prevent manifest download if lua version not detected ([#702](https://github.com/lumen-oss/lux/pull/702))
- remove hash field from `RockSourceInternal` ([#697](https://github.com/lumen-oss/lux/pull/697))

### Other
- *(readme)* add packaging status badge ([#698](https://github.com/lumen-oss/lux/pull/698))
- [**breaking**] unify `Install` tree operations

## `lux-lib` - [0.5.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.4.1...lux-lib-v0.5.0) - 2025-05-13

### Fixed
- [**breaking**] treat unknown string versions as `< SemVer` ([#689](https://github.com/lumen-oss/lux/pull/689))
# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## `lux-lib` - [0.4.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.12...lux-lib-v0.4.0) - 2025-05-10

### Added
- *(cli)* `lx update` for git dependencies ([#671](https://github.com/lumen-oss/lux/pull/671))
- use pkg-config to probe lux-lua
- *(cli)* `lx add` for git dependencies ([#667](https://github.com/lumen-oss/lux/pull/667))

### Fixed
- *(project)* use project tree instead of tree provided in configuration
- *(cli)* fields removed on update

### Other
- [**breaking**] unify `Sync` by making it take in a `Project`

## `lux-lib` - [0.3.12](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.11...lux-lib-v0.3.12) - 2025-05-09

### Added
- more Lua coverage + Lua tests

### Fixed
- *(cli)* rough UX on luajit

### Other
- *(deps)* bump tokio from 1.44.0 to 1.45.0 ([#659](https://github.com/lumen-oss/lux/pull/659))
- add git dependencies to comparison table
- *(deps)* bump luajit-src from 210.5.11+97813fb to 210.5.12+a4f56a4 ([#656](https://github.com/lumen-oss/lux/pull/656))

## `lux-lib` - [0.3.11](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.10...lux-lib-v0.3.11) - 2025-05-01

### Added
- git dependencies for local projects ([#644](https://github.com/lumen-oss/lux/pull/644))
- *(lib/install)* support installing from alternate sources ([#624](https://github.com/lumen-oss/lux/pull/624))

### Fixed
- *(build)* dependencies added as install tree entrypoints ([#651](https://github.com/lumen-oss/lux/pull/651))
- *(build)* unpacking tar archive can panic ([#649](https://github.com/lumen-oss/lux/pull/649))

### Other
- refactor!(lux-lib): builder for `PackageInstallSpec` ([#629](https://github.com/lumen-oss/lux/pull/629))

## `lux-lib` - [0.3.10](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.9...lux-lib-v0.3.10) - 2025-04-29

### Added
- *(lux-lib)* more lenient dev version parsing ([#623](https://github.com/lumen-oss/lux/pull/623))

### Fixed
- parse versions without a contraint prefix as == ([#640](https://github.com/lumen-oss/lux/pull/640))

### Other
- *(deps)* bump insta from 1.42.0 to 1.43.0 ([#642](https://github.com/lumen-oss/lux/pull/642))

## `lux-lib` - [0.3.9](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.8...lux-lib-v0.3.9) - 2025-04-27

### Fixed
- conflicting external dependency spec parse error ([#632](https://github.com/lumen-oss/lux/pull/632))

## `lux-lib` - [0.3.8](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.7...lux-lib-v0.3.8) - 2025-04-21

### Added
- windows msvc toolchain support ([#501](https://github.com/lumen-oss/lux/pull/501))

### Fixed
- *(manifest)* re-download if corrupted

### Other
- update flake.lock ([#615](https://github.com/lumen-oss/lux/pull/615))

## `lux-lib` - [0.3.6](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.5...lux-lib-v0.3.6) - 2025-04-14

### Fixed
- *(pack)* regression in manifest creation ([#599](https://github.com/lumen-oss/lux/pull/599))

### Other
- use compilation target to get platform identifier ([#597](https://github.com/lumen-oss/lux/pull/597))

## `lux-lib` - [0.3.5](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.4...lux-lib-v0.3.5) - 2025-04-14

### Added
- better dev version parsing
- better variable expansion + error on missing variables

### Fixed
- install pre-packaged luarocks on windows ([#584](https://github.com/lumen-oss/lux/pull/584))
- *(build)* wrap binaries ([#583](https://github.com/lumen-oss/lux/pull/583))

### Other
- *(deps)* bump bon from 3.5.0 to 3.6.0 ([#586](https://github.com/lumen-oss/lux/pull/586))

## `lux-lib` - [0.3.1](https://github.com/lumen-oss/lux/compare/lux-lib-v0.3.0...lux-lib-v0.3.1) - 2025-04-10

### Fixed
- `[run]` field overwritten by `extra.rockspec` ([#566](https://github.com/lumen-oss/lux/pull/566))
- unsupported off-spec `install.bin` array field

## `lux-lib` - [0.3.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.2.3...lux-lib-v0.3.0) - 2025-04-08

### Added
- *(debug project)* flag to list included files ([#556](https://github.com/lumen-oss/lux/pull/556))

### Fixed
- *(build)* properly handle legacy rockspecs ([#557](https://github.com/lumen-oss/lux/pull/557))
- [**breaking**] incompatible generated rockspec dependencies

## `lux-lib` - [0.2.3](https://github.com/lumen-oss/lux/compare/lux-lib-v0.2.2...lux-lib-v0.2.3) - 2025-04-08

### Fixed
- *(rockspec)* support undocumented string/array duality

## `lux-lib` - [0.2.2](https://github.com/lumen-oss/lux/compare/lux-lib-v0.2.1...lux-lib-v0.2.2) - 2025-04-07

### Fixed
- fix!(sync): lock constraint changes when syncing with project lockfile

## `lux-lib` - [0.2.0](https://github.com/lumen-oss/lux/compare/lux-lib-v0.1.0...lux-lib-v0.2.0) - 2025-04-06

### Added
- implicitly propagate environment variables to subprocesses
- `lx run` command
- add `operations::run`
- *(`lux.toml`)* add `[run]` support
- *(pin)* operate on lux.toml if in a project ([#486](https://github.com/lumen-oss/lux/pull/486))
- *(build)* respect ignore files when copying source ([#495](https://github.com/lumen-oss/lux/pull/495))
- [**breaking**] allow overriding `etc` tree ([#457](https://github.com/lumen-oss/lux/pull/457))
- feat!(toml): `opt` and `pin` fields ([#456](https://github.com/lumen-oss/lux/pull/456))
- [**breaking**] optional packages ([#453](https://github.com/lumen-oss/lux/pull/453))
- `lux.loader`
- Lua API
- *(build)* treesitter-parser build backend ([#452](https://github.com/lumen-oss/lux/pull/452))
- compute hashes for rockspecs dynamically
- *(update)* `--toml` flag to upgrade packages in lux.toml ([#449](https://github.com/lumen-oss/lux/pull/449))
- *(remove)* operate on projects ([#448](https://github.com/lumen-oss/lux/pull/448))
- *(update)* take an optional list of packages ([#446](https://github.com/lumen-oss/lux/pull/446))
- allow `--tree` to override project tree ([#432](https://github.com/lumen-oss/lux/pull/432))
- *(update)* operate on lux.toml and lux.lock if in a project ([#428](https://github.com/lumen-oss/lux/pull/428))

### Fixed
- use compilation target to get platform identifier ([#512](https://github.com/lumen-oss/lux/pull/512))
- do not include `lua` as part of dependencies in TOML rockspecs
- map between luarocks and semver versions ([#483](https://github.com/lumen-oss/lux/pull/483))
- *(build)* don't fall back to `.src.rock` for local sources ([#494](https://github.com/lumen-oss/lux/pull/494))
- *(`lx new`)* don't search parents for existing project ([#493](https://github.com/lumen-oss/lux/pull/493))
- disallow `lua` in `dependencies` field
- *(uninstall)* properly handle dependencies
- *(build)* copy_directories into etc subdirectories ([#462](https://github.com/lumen-oss/lux/pull/462))
- minimize extraneous compiler output


### Other
- *(deps)* bump zip from 2.5.0 to 2.6.0 ([#514](https://github.com/lumen-oss/lux/pull/514))
- turn `run_lua` into an operation
- [**breaking**] rename `lx run` to `lx exec`
- *(deps)* bump zip from 2.4.1 to 2.5.0 ([#492](https://github.com/lumen-oss/lux/pull/492))
- *(deps)* bump zip from 2.3.0 to 2.4.1
- refactor!(toml): extract `LuaDependency` type ([#454](https://github.com/lumen-oss/lux/pull/454))
- *(lockfile)* hide unnecessarily public structs/methods
- [**breaking**] remove `lua` cargo feature
- *(nix)* fix `nix flake check`
- prepare flake for new build sequence
- [**breaking**] name all lockfiles `lux.lock`
- *(deps)* bump zip from 2.2.0 to 2.3.0 ([#470](https://github.com/lumen-oss/lux/pull/470))
- *(deps)* bump bon from 3.4.0 to 3.5.0 ([#469](https://github.com/lumen-oss/lux/pull/469))
- *(deps)* bump tokio from 1.43.0 to 1.44.0 ([#461](https://github.com/lumen-oss/lux/pull/461))
- *(deps)* bump bon from 3.3.2 to 3.4.0 ([#455](https://github.com/lumen-oss/lux/pull/455))
- [**breaking**] introduce `LocalLuaRockspec` and `RemoteLuaRockspec`
- *(`rocks pack`)* [**breaking**] disallow paths to `lux.toml` files
- [**breaking**] allow building of local rockspecs
- [**breaking**] break apart `ProjectToml` into `LocalProjectToml` and `RemoteProjectToml`
- [**breaking**] break rockspec apart into `LocalRockspec` and `RemoteRockspec`
- use crane for clippy and rustfmt checks ([#450](https://github.com/lumen-oss/lux/pull/450))
- *(deps)* bump flate2 from 1.0.35 to 1.1.0 ([#438](https://github.com/lumen-oss/lux/pull/438))


## [0.28.2](https://github.com/lumen-oss/lux/compare/v0.28.1...v0.28.2) `lux-cli` - 2026-04-15

### Dependencies
- *(deps)* bulk update ([#1446](https://github.com/lumen-oss/lux/pull/1446))

## `lux-cli` - [0.28.1](https://github.com/lumen-oss/lux/compare/v0.28.0...v0.28.1) - 2026-04-14

### Added
- `no_prompt` option ([#1441](https://github.com/lumen-oss/lux/pull/1441))

## `lux-cli` - [0.28.0](https://github.com/lumen-oss/lux/compare/v0.27.0...v0.28.0) - 2026-04-08

### Added
- [**breaking**] remove From<bool> for BuildBehaviour ([#1425](https://github.com/lumen-oss/lux/pull/1425))

## `lux-cli` - [0.26.4](https://github.com/lumen-oss/lux/compare/v0.26.3...v0.26.4) - 2026-03-24

### Added
- add `lx sync` command

## `lux-cli` - [0.26.3](https://github.com/lumen-oss/lux/compare/v0.26.2...v0.26.3) - 2026-03-20

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.26.2](https://github.com/lumen-oss/lux/compare/v0.26.1...v0.26.2) - 2026-03-19

### Dependencies
- *(deps)* bump clap from 4.5.60 to 4.6.0 ([#1386](https://github.com/lumen-oss/lux/pull/1386))
- *(deps)* bump clap_complete from 4.5.61 to 4.6.0 ([#1384](https://github.com/lumen-oss/lux/pull/1384))

## `lux-cli` - [0.26.1](https://github.com/lumen-oss/lux/compare/v0.26.0...v0.26.1) - 2026-03-12

### Fixed
- run `harper-cli` on README and fix mistakes

## `lux-cli` - [0.26.0](https://github.com/lumen-oss/lux/compare/v0.25.3...v0.26.0) - 2026-03-12

### Added
- *(ui)* enable OSC native terminal progress bar support ([#1369](https://github.com/lumen-oss/lux/pull/1369))

### Dependencies
- *(deps)* bump spinners from 4.1.1 to 4.2.0 ([#1368](https://github.com/lumen-oss/lux/pull/1368))

## `lux-cli` - [0.26.0](https://github.com/lumen-oss/lux/compare/v0.25.3...v0.26.0) - 2026-03-12

### Added
- *(ui)* enable OSC native terminal progress bar support ([#1369](https://github.com/lumen-oss/lux/pull/1369))

### Dependencies
- *(deps)* bump spinners from 4.1.1 to 4.2.0 ([#1368](https://github.com/lumen-oss/lux/pull/1368))

## `lux-cli` - [0.25.3](https://github.com/lumen-oss/lux/compare/v0.25.2...v0.25.3) - 2026-02-23

### Dependencies
- *(deps)* bump serial_test from 3.3.1 to 3.4.0 ([#1358](https://github.com/lumen-oss/lux/pull/1358))
- *(deps)* bump termtree from 0.5.1 to 1.0.0 ([#1346](https://github.com/lumen-oss/lux/pull/1346))

## `lux-cli` - [0.25.2](https://github.com/lumen-oss/lux/compare/v0.25.1...v0.25.2) - 2026-02-09

### Added
- (unofficial) Android compilation target support ([#1338](https://github.com/lumen-oss/lux/pull/1338))

### Other
- *(readme)* update package badge ([#1336](https://github.com/lumen-oss/lux/pull/1336))
- *(readme)* add missing Lua 5.5 reference
- *(deps)* bump emmylua_check to 0.20.0 ([#1330](https://github.com/lumen-oss/lux/pull/1330))

## `lux-cli` - [0.25.1](https://github.com/lumen-oss/lux/compare/v0.25.0...v0.25.1) - 2026-01-30

### Fixed
- *(tests)* install vendored project to temp directory

### Other
- *(readme)* add xtask snippet for Lua 5.5

## `lux-cli` - [0.25.0](https://github.com/lumen-oss/lux/compare/v0.24.2...v0.25.0) - 2026-01-29

### Added
- *(fmt)* [**breaking**] format `test` and `tests` directories
- [**breaking**] support lua 5.5 ([#1258](https://github.com/lumen-oss/lux/pull/1258))
- *(fmt)* [**breaking**] format `spec` directory ([#1318](https://github.com/lumen-oss/lux/pull/1318))
- *(lux-cli)* vendor with luau for sandboxing ([#1309](https://github.com/lumen-oss/lux/pull/1309))

### Other
- *(deps)* bump whoami from 2.0.0 to 2.1.0 ([#1320](https://github.com/lumen-oss/lux/pull/1320))
- *(readme)* update luacheck url ([#1319](https://github.com/lumen-oss/lux/pull/1319))

## `lux-cli` - [0.24.2](https://github.com/lumen-oss/lux/releases/tag/v0.24.2) - 2026-01-21

### Fixed
- *(test/busted-nlua)* unbreak on macOS ([#1304](https://github.com/lumen-oss/lux/pull/1304))

### Other
- release ([#1306](https://github.com/lumen-oss/lux/pull/1306))

## `lux-cli` - [0.24.2](https://github.com/lumen-oss/lux/compare/v0.24.1...v0.24.2) - 2026-01-21

### Fixed
- *(test/busted-nlua)* unbreak on macOS ([#1304](https://github.com/lumen-oss/lux/pull/1304))

## `lux-cli` - [0.24.1](https://github.com/lumen-oss/lux/releases/tag/v0.24.1) - 2026-01-21

### Added
- *(fmt)* include file path in error message ([#1302](https://github.com/lumen-oss/lux/pull/1302))

### Other
- release ([#1301](https://github.com/lumen-oss/lux/pull/1301))

## `lux-cli` - [0.24.1](https://github.com/lumen-oss/lux/compare/v0.24.0...v0.24.1) - 2026-01-21

### Added
- *(fmt)* include file path in error message ([#1302](https://github.com/lumen-oss/lux/pull/1302))

## `lux-cli` - [0.24.0](https://github.com/lumen-oss/lux/compare/v0.23.1...v0.24.0) - 2026-01-17

### Added
- [**breaking**] option to build with vendored directory ([#1283](https://github.com/lumen-oss/lux/pull/1283))
- `vendor` command

## `lux-cli` - [0.23.1](https://github.com/lumen-oss/lux/compare/v0.23.0...v0.23.1) - 2026-01-17

### Fixed
- *(install-rockspec)* dependencies not installed ([#1292](https://github.com/lumen-oss/lux/pull/1292))

## `lux-cli` - [0.23.0](https://github.com/lumen-oss/lux/compare/v0.22.5...v0.23.0) - 2026-01-15

### Fixed
- *(lint)* [**breaking**] don't install luacheck to project tree ([#1288](https://github.com/lumen-oss/lux/pull/1288))

## `lux-cli` - [0.22.5](https://github.com/lumen-oss/lux/compare/v0.22.4...v0.22.5) - 2026-01-13

### Fixed
- *(lux-cli)* make `lx config edit` work with `VISUAL="nvim --cmd 'let g:flatten_wait=1'"` ([#1280](https://github.com/lumen-oss/lux/pull/1280))

## `lux-cli` - [0.22.4](https://github.com/lumen-oss/lux/compare/v0.22.3...v0.22.4) - 2026-01-12

### Other
- *(deps)* bump whoami from 1.6.1 to 2.0.0 ([#1275](https://github.com/lumen-oss/lux/pull/1275))
- *(deps)* bump serial_test from 3.2.0 to 3.3.1 ([#1272](https://github.com/lumen-oss/lux/pull/1272))
- *(deps)* bump emmylua_codestyle from 0.5.0 to 0.6.0 ([#1263](https://github.com/lumen-oss/lux/pull/1263))

## `lux-cli` - [0.22.3](https://github.com/lumen-oss/lux/compare/v0.22.2...v0.22.3) - 2025-12-24

### Other
- *(deps)* bump octocrab from 0.48.1 to 0.49.2 ([#1256](https://github.com/lumen-oss/lux/pull/1256))

## `lux-cli` - [0.22.2](https://github.com/lumen-oss/lux/compare/v0.22.1...v0.22.2) - 2025-12-12

### Other
- update Cargo.lock dependencies

## `lux-cli` - [0.22.1](https://github.com/lumen-oss/lux/compare/v0.22.0...v0.22.1) - 2025-12-12

### Other
- update Cargo.lock dependencies

## `lux-cli` - [0.22.0](https://github.com/lumen-oss/lux/compare/v0.21.0...v0.22.0) - 2025-12-06

### Fixed
- *(exec)* [**breaking**] always build project first ([#1236](https://github.com/lumen-oss/lux/pull/1236))

## `lux-cli` - [0.21.0](https://github.com/lumen-oss/lux/compare/v0.20.4...v0.21.0) - 2025-12-03

### Added
- dependencies update + better error messages when failing to parse rockspec ([#1202](https://github.com/lumen-oss/lux/pull/1202))

### Other
- *(deps)* bump spdx from 0.12.0 to 0.13.0 ([#1226](https://github.com/lumen-oss/lux/pull/1226))
- [**breaking**] disallow panic, expect and unwrap ([#1223](https://github.com/lumen-oss/lux/pull/1223))

## `lux-cli` - [0.20.4](https://github.com/lumen-oss/lux/compare/v0.20.3...v0.20.4) - 2025-12-01

### Other
- release ([#1220](https://github.com/lumen-oss/lux/pull/1220))

## `lux-cli` - [0.20.4](https://github.com/lumen-oss/lux/compare/v0.20.3...v0.20.4) - 2025-12-01

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.20.3](https://github.com/lumen-oss/lux/compare/v0.20.2...v0.20.3) - 2025-11-30

### Other
- release ([#1212](https://github.com/lumen-oss/lux/pull/1212))

## `lux-cli` - [0.20.3](https://github.com/lumen-oss/lux/compare/v0.20.2...v0.20.3) - 2025-11-30

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.20.2](https://github.com/lumen-oss/lux/compare/v0.20.1...v0.20.2) - 2025-11-30

### Other
- fix clippy warnings

## `lux-cli` - [0.20.1](https://github.com/lumen-oss/lux/compare/v0.20.0...v0.20.1) - 2025-11-10

### Added
- improve lux loader warning for `lx path` ([#1195](https://github.com/lumen-oss/lux/pull/1195))

## `lux-cli` - [0.20.0](https://github.com/lumen-oss/lux/compare/v0.19.0...v0.20.0) - 2025-11-05

### Added
- *(git)* add ssh auth callback ([#1152](https://github.com/lumen-oss/lux/pull/1152))

### Fixed
- *(cli/fmt)* [**breaking**] `--backend <BACKEND>` flag instead of arg ([#1182](https://github.com/lumen-oss/lux/pull/1182))

## `lux-cli` - [0.19.0](https://github.com/lumen-oss/lux/compare/v0.18.11...v0.19.0) - 2025-11-04

### Other
- *(uninstall)* [**breaking**] use `bon::Builder`

## `lux-cli` - [0.18.11](https://github.com/lumen-oss/lux/compare/v0.18.10...v0.18.11) - 2025-11-03

### Fixed
- *(test)* correct test executable in error message
- *(test)* outdated non-project root error message

### Other
- release ([#1171](https://github.com/lumen-oss/lux/pull/1171))

## `lux-cli` - [0.18.11](https://github.com/lumen-oss/lux/compare/v0.18.10...v0.18.11) - 2025-11-03

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.18.10](https://github.com/lumen-oss/lux/compare/v0.18.9...v0.18.10) - 2025-11-02

### Fixed
- *(cli/shell)* install Lua version if missing
- *(cli/lua)* install Lua version if missing

## `lux-cli` - [0.18.9](https://github.com/lumen-oss/lux/compare/v0.18.8...v0.18.9) - 2025-11-02

### Other
- release ([#1161](https://github.com/lumen-oss/lux/pull/1161))

## `lux-cli` - [0.18.9](https://github.com/lumen-oss/lux/compare/v0.18.8...v0.18.9) - 2025-11-02

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.18.8](https://github.com/lumen-oss/lux/compare/v0.18.7...v0.18.8) - 2025-10-29

### Added
- *(cli)* infer --lua-version 5.1 from --nvim ([#1151](https://github.com/lumen-oss/lux/pull/1151))

## `lux-cli` - [0.18.7](https://github.com/lumen-oss/lux/compare/v0.18.6...v0.18.7) - 2025-10-21

### Other
- *(deps)* bump emmylua_check from 0.15.0 to 0.16.0 ([#1142](https://github.com/lumen-oss/lux/pull/1142))

## `lux-cli` - [0.18.6](https://github.com/lumen-oss/lux/compare/v0.18.5...v0.18.6) - 2025-10-19

### Fixed
- *(lint)* always disable lux loader ([#1136](https://github.com/lumen-oss/lux/pull/1136))

## `lux-cli` - [0.18.5](https://github.com/lumen-oss/lux/compare/v0.18.4...v0.18.5) - 2025-10-16

### Other
- release ([#1128](https://github.com/lumen-oss/lux/pull/1128))

## `lux-cli` - [0.18.5](https://github.com/lumen-oss/lux/compare/v0.18.4...v0.18.5) - 2025-10-16

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.18.4](https://github.com/lumen-oss/lux/compare/v0.18.3...v0.18.4) - 2025-10-15

### Fixed
- *(windows)* unset readonly attribute before cleaning .git directory ([#1124](https://github.com/lumen-oss/lux/pull/1124))

## `lux-cli` - [0.18.3](https://github.com/lumen-oss/lux/compare/v0.18.2...v0.18.3) - 2025-10-15

### Other
- *(deps)* bump emmylua_check from 0.14.0 to 0.15.0 ([#1117](https://github.com/lumen-oss/lux/pull/1117))

## `lux-cli` - [0.18.2](https://github.com/lumen-oss/lux/compare/v0.18.1...v0.18.2) - 2025-10-12

### Other
- *(deps)* bump octocrab from 0.46.0 to 0.47.0 ([#1109](https://github.com/lumen-oss/lux/pull/1109))
- *(deps)* bump octocrab from 0.45.0 to 0.46.0 ([#1096](https://github.com/lumen-oss/lux/pull/1096))
- update README to reflect .luarc generation

## `lux-cli` - [0.18.1](https://github.com/lumen-oss/lux/compare/v0.18.0...v0.18.1) - 2025-09-24

### Other
- update homepage and PKGBUILD conflicts
- *(deps)* bump emmylua_check from 0.13.0 to 0.14.0 ([#1082](https://github.com/lumen-oss/lux/pull/1082))
- *(readme)* add note about statically linking gpgme

## `lux-cli` - [0.18.0](https://github.com/lumen-oss/lux/compare/v0.17.1...v0.18.0) - 2025-09-17

### Added
- [**breaking**] don't expose `git-url-parse` types ([#1073](https://github.com/lumen-oss/lux/pull/1073))

### Other
- *(deps)* replace unmaintained `tempdir` with `tempfile` ([#1074](https://github.com/lumen-oss/lux/pull/1074))
- *(deps)* bump inquire from 0.8.0 to 0.9.1 ([#1069](https://github.com/lumen-oss/lux/pull/1069))

## `lux-cli` - [0.17.1](https://github.com/lumen-oss/lux/compare/v0.17.0...v0.17.1) - 2025-09-15

### Other
- *(deps)* bulk update ([#1066](https://github.com/lumen-oss/lux/pull/1066))
- *(docs)* rename nvim-neorocks -> lumen-oss ([#1057](https://github.com/lumen-oss/lux/pull/1057))
- *(deps)* bump emmylua_check from 0.12.0 to 0.13.0 ([#1055](https://github.com/lumen-oss/lux/pull/1055))
- *(readme)* exclude unsupported repos in packaging status badge

## `lux-cli` - [0.15.1](https://github.com/lumen-oss/lux/compare/v0.15.0...v0.15.1) - 2025-08-16

### Other
- release ([#982](https://github.com/lumen-oss/lux/pull/982))

## `lux-cli` - [0.15.1](https://github.com/lumen-oss/lux/compare/v0.15.0...v0.15.1) - 2025-08-16

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.15.0](https://github.com/lumen-oss/lux/compare/v0.14.0...v0.15.0) - 2025-08-14

### Other
- *(operations)* [**breaking**] rename `Remove` to `Uninstall` for consistent terminology ([#795](https://github.com/lumen-oss/lux/pull/795))

## `lux-cli` - [0.14.0](https://github.com/lumen-oss/lux/compare/v0.13.3...v0.14.0) - 2025-08-14

### Other
- [**breaking**] binary package distributions ([#877](https://github.com/lumen-oss/lux/pull/877))

## `lux-cli` - [0.13.3](https://github.com/lumen-oss/lux/compare/v0.13.2...v0.13.3) - 2025-08-13

### Other
- *(deps)* bump spdx from 0.10.8 to 0.11.0 ([#969](https://github.com/lumen-oss/lux/pull/969))
- *(deps)* bump emmylua_check from 0.10.0 to 0.11.0 ([#970](https://github.com/lumen-oss/lux/pull/970))

## `lux-cli` - [0.13.2](https://github.com/lumen-oss/lux/compare/v0.13.1...v0.13.2) - 2025-08-08

### Other
- release ([#962](https://github.com/lumen-oss/lux/pull/962))

## `lux-cli` - [0.13.2](https://github.com/lumen-oss/lux/compare/v0.13.1...v0.13.2) - 2025-08-08

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.13.1](https://github.com/lumen-oss/lux/compare/v0.13.0...v0.13.1) - 2025-08-05

### Added
- `lx check` command for luaCATS typechecks ([#849](https://github.com/lumen-oss/lux/pull/849))

## `lux-cli` - [0.13.0](https://github.com/lumen-oss/lux/compare/v0.12.1...v0.13.0) - 2025-08-03

### Added
- *(build)* [**breaking**] pass in `LuaInstallation`
- [**breaking**] manage lua installations internally

### Other
- *(build)* [**breaking**] tidy up builder

## `lux-cli` - [0.12.1](https://github.com/lumen-oss/lux/compare/v0.12.0...v0.12.1) - 2025-07-31

### Other
- release ([#943](https://github.com/lumen-oss/lux/pull/943))

## `lux-cli` - [0.12.1](https://github.com/lumen-oss/lux/compare/v0.12.0...v0.12.1) - 2025-07-31

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.12.0](https://github.com/lumen-oss/lux/compare/v0.11.2...v0.12.0) - 2025-07-31

### Added
- *(cli)* [**breaking**] rename `check` -> `lint` ([#836](https://github.com/lumen-oss/lux/pull/836))

## `lux-cli` - [0.11.2](https://github.com/lumen-oss/lux/compare/v0.11.1...v0.11.2) - 2025-07-30

### Other
- update Cargo.toml dependencies

## `lux-cli` - [0.11.1](https://github.com/lumen-oss/lux/compare/v0.11.0...v0.11.1) - 2025-07-25

### Other
- *(readme)* update feature list

## `lux-cli` - [0.11.0](https://github.com/lumen-oss/lux/compare/v0.10.2...v0.11.0) - 2025-07-23

### Added
- [**breaking**] auto-generate `.luarc.json` ([#910](https://github.com/lumen-oss/lux/pull/910))

### Other
- move shared dependencies to workspace manifest ([#908](https://github.com/lumen-oss/lux/pull/908))

## `lux-cli` - [0.10.2](https://github.com/lumen-oss/lux/compare/v0.10.1...v0.10.2) - 2025-07-23

### Other
- release ([#901](https://github.com/lumen-oss/lux/pull/901))

## `lux-cli` - [0.10.2](https://github.com/lumen-oss/lux/compare/v0.10.1...v0.10.2) - 2025-07-22

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.10.1](https://github.com/lumen-oss/lux/compare/v0.10.0...v0.10.1) - 2025-07-22

### Other
- update flake.lock ([#882](https://github.com/lumen-oss/lux/pull/882))

## `lux-cli` - [0.10.0](https://github.com/lumen-oss/lux/compare/v0.9.1...v0.10.0) - 2025-07-21

### Added
- *(build)* [**breaking**] more output in verbose mode ([#876](https://github.com/lumen-oss/lux/pull/876))

### Fixed
- [**breaking**] support transitive build dependencies ([#883](https://github.com/lumen-oss/lux/pull/883))
- *(cli)* typo in help docs ([#872](https://github.com/lumen-oss/lux/pull/872))

### Other
- *(test-resources)* sample-projects subdirectory

## `lux-cli` - [0.9.1](https://github.com/lumen-oss/lux/compare/v0.9.0...v0.9.1) - 2025-07-15

### Other
- release ([#867](https://github.com/lumen-oss/lux/pull/867))

## `lux-cli` - [0.9.1](https://github.com/lumen-oss/lux/compare/v0.9.0...v0.9.1) - 2025-07-14

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.9.0](https://github.com/lumen-oss/lux/compare/v0.8.3...v0.9.0) - 2025-07-14

### Fixed
- *(build)* [**breaking**] always install and use build dependencies ([#865](https://github.com/lumen-oss/lux/pull/865))
- *(uninstall)* prune dangling dependencies ([#864](https://github.com/lumen-oss/lux/pull/864))
- *(uninstall)* don't uninstall if operation is cancelled
- *(cli)* correct --lua-dir documentation

## `lux-cli` - [0.8.3](https://github.com/lumen-oss/lux/compare/v0.8.2...v0.8.3) - 2025-07-12

### Other
- *(deps)* bump toml from 0.8.22 to 0.9.0 ([#846](https://github.com/lumen-oss/lux/pull/846))

## `lux-cli` - [0.8.2](https://github.com/lumen-oss/lux/compare/v0.8.1...v0.8.2) - 2025-07-08

### Added
- expose shell completions in main binary ([#837](https://github.com/lumen-oss/lux/pull/837))

### Other
- *(cli/completion)* auto-detect shell ([#845](https://github.com/lumen-oss/lux/pull/845))

## `lux-cli` - [0.8.1](https://github.com/lumen-oss/lux/compare/v0.8.0...v0.8.1) - 2025-07-08

### Added
- *(cli)* allow passing path to `fmt` ([#835](https://github.com/lumen-oss/lux/pull/835))

## `lux-cli` - [0.8.0](https://github.com/lumen-oss/lux/compare/v0.7.4...v0.8.0) - 2025-07-07

### Added
- *(cli)* lx shell ([#817](https://github.com/lumen-oss/lux/pull/817))
- add help for `lx lua` flags

### Fixed
- fix!(cli): `lx pack` broken in projects ([#821](https://github.com/lumen-oss/lux/pull/821))

### Other
- [**breaking**] `_prepended` for `PackagePath`
- `lx shell` cleanup
- *(deps)* bump tokio from 1.45.0 to 1.46.0 ([#827](https://github.com/lumen-oss/lux/pull/827))

## `lux-cli` - [0.7.4](https://github.com/lumen-oss/lux/compare/v0.7.3...v0.7.4) - 2025-06-27

### Added
- *(cli)* set `LUA_INIT` for `lx exec`
- feat!(cli): add `--no-loader` flag to repl and run commands

### Fixed
- only run repl initialisation in repl

### Other
- *(deps)* bump lua-src from 547.0.0 to 548.1.1 ([#782](https://github.com/lumen-oss/lux/pull/782))

## `lux-cli` - [0.7.3](https://github.com/lumen-oss/lux/compare/v0.7.2...v0.7.3) - 2025-06-17

### Added
- *(repl)* add project to welcome message

### Fixed
- broken `lx lua --help`

## `lux-cli` - [0.7.2](https://github.com/lumen-oss/lux/compare/v0.7.1...v0.7.2) - 2025-06-16

### Other
- release ([#792](https://github.com/lumen-oss/lux/pull/792))

## `lux-cli` - [0.7.2](https://github.com/lumen-oss/lux/compare/v0.7.1...v0.7.2) - 2025-06-15

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.7.1](https://github.com/lumen-oss/lux/compare/v0.7.0...v0.7.1) - 2025-06-14

### Added
- busted-nlua test backend ([#769](https://github.com/lumen-oss/lux/pull/769))

### Other
- *(licensing)* MIT -> LGPL-3.0+ ([#778](https://github.com/lumen-oss/lux/pull/778))

## `lux-cli` - [0.7.0](https://github.com/lumen-oss/lux/compare/v0.6.0...v0.7.0) - 2025-06-09

### Added
- [**breaking**] `--test` and `--build` flags for `lx lua` ([#774](https://github.com/lumen-oss/lux/pull/774))
- *(cli)* flag to override variables ([#765](https://github.com/lumen-oss/lux/pull/765))

### Fixed
- don't set `LUA_INIT` if lux-lua not present ([#763](https://github.com/lumen-oss/lux/pull/763))

### Other
- *(deps)* bump which from 7.0.3 to 8.0.0 ([#772](https://github.com/lumen-oss/lux/pull/772))
- refactor!(lua-rockspec): split out lua from dependencies ([#730](https://github.com/lumen-oss/lux/pull/730))

## `lux-cli` - [0.6.0](https://github.com/lumen-oss/lux/compare/v0.5.3...v0.6.0) - 2025-06-01

### Added
- feat!(test): full test spec implementation ([#759](https://github.com/lumen-oss/lux/pull/759))
- [**breaking**] lux.toml source templates ([#704](https://github.com/lumen-oss/lux/pull/704))
- add .gitignore to install tree root ([#753](https://github.com/lumen-oss/lux/pull/753))
- keep lux-cli and lux-lua versions in sync ([#751](https://github.com/lumen-oss/lux/pull/751))
- feat!(cli/check): respect ignore files by default ([#749](https://github.com/lumen-oss/lux/pull/749))
- *(cli)* Allow passing args into `lx check` ([#746](https://github.com/lumen-oss/lux/pull/746))

### Fixed
- [**breaking**] more robust lua binary detection ([#757](https://github.com/lumen-oss/lux/pull/757))

## `lux-cli` - [0.5.3](https://github.com/lumen-oss/lux/compare/v0.5.2...v0.5.3) - 2025-05-25

### Fixed
- fix!(build/builtin): use external_dependency info
- properly capture command output

## `lux-cli` - [0.5.2](https://github.com/lumen-oss/lux/compare/v0.5.1...v0.5.2) - 2025-05-21

### Fixed
- unable to parse large luarocks manifest ([#726](https://github.com/lumen-oss/lux/pull/726))

### Other
- *(deps)* upgrade ([#712](https://github.com/lumen-oss/lux/pull/712))

## `lux-cli` - [0.5.1](https://github.com/lumen-oss/lux/compare/v0.5.0...v0.5.1) - 2025-05-16

### Other
- update Cargo.lock dependencies

## `lux-cli` - [0.5.0](https://github.com/lumen-oss/lux/compare/v0.4.5...v0.5.0) - 2025-05-14

### Added
- [**breaking**] separate project from config ([#692](https://github.com/lumen-oss/lux/pull/692))

### Fixed
- [**breaking**] luajit version autodetection + prevent manifest download if lua version not detected ([#702](https://github.com/lumen-oss/lux/pull/702))

### Other
- *(readme)* add packaging status badge ([#698](https://github.com/lumen-oss/lux/pull/698))
- [**breaking**] unify `Install` tree operations

## `lux-cli` - [0.4.5](https://github.com/lumen-oss/lux/compare/v0.4.4...v0.4.5) - 2025-05-13

### Added
- *(cli)* autogenerate a .gitignore file ([#684](https://github.com/lumen-oss/lux/pull/684))

## `lux-cli` - [0.4.1](https://github.com/lumen-oss/lux/compare/v0.4.0...v0.4.1) - 2025-05-11

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.4.0](https://github.com/lumen-oss/lux/compare/v0.3.15...v0.4.0) - 2025-05-10

### Added
- use pkg-config to probe lux-lua
- *(cli)* `lx add` for git dependencies ([#667](https://github.com/lumen-oss/lux/pull/667))

### Other
- [**breaking**] unify `Sync` by making it take in a `Project`

## `lux-cli` - [0.3.15](https://github.com/lumen-oss/lux/compare/v0.3.14...v0.3.15) - 2025-05-09

### Added
- *(cli)* nicer error messages

### Fixed
- *(cli)* rough UX on luajit

### Other
- *(deps)* bump tokio from 1.44.0 to 1.45.0 ([#659](https://github.com/lumen-oss/lux/pull/659))
- add git dependencies to comparison table

## `lux-cli` - [0.3.14](https://github.com/lumen-oss/lux/compare/v0.3.13...v0.3.14) - 2025-05-01

### Added
- git dependencies for local projects ([#644](https://github.com/lumen-oss/lux/pull/644))
- *(lib/install)* support installing from alternate sources ([#624](https://github.com/lumen-oss/lux/pull/624))

### Fixed
- *(build)* dependencies added as install tree entrypoints ([#651](https://github.com/lumen-oss/lux/pull/651))
- *(build)* transitive dependencies added as dependencies of main package

### Other
- refactor!(lux-lib): builder for `PackageInstallSpec` ([#629](https://github.com/lumen-oss/lux/pull/629))

## `lux-cli` - [0.3.13](https://github.com/lumen-oss/lux/compare/v0.3.12...v0.3.13) - 2025-04-29

### Other
- update Cargo.lock dependencies

## `lux-cli` - [0.3.12](https://github.com/lumen-oss/lux/compare/v0.3.11...v0.3.12) - 2025-04-27

### Fixed
- *(cli)* suggest `--no-lock` instead of `--ignore-lockfile`

## `lux-cli` - [0.3.11](https://github.com/lumen-oss/lux/compare/v0.3.10...v0.3.11) - 2025-04-27

### Fixed
- conflicting external dependency spec parse error ([#632](https://github.com/lumen-oss/lux/pull/632))

## `lux-cli` - [0.3.10](https://github.com/lumen-oss/lux/compare/v0.3.9...v0.3.10) - 2025-04-23

### Other
- *(deps)* bump stylua from 2.0.2 to 2.1.0 ([#621](https://github.com/lumen-oss/lux/pull/621))

## `lux-cli` - [0.3.9](https://github.com/lumen-oss/lux/compare/v0.3.8...v0.3.9) - 2025-04-22

### Other
- *(deps)* bump stylua from 2.0.0 to 2.0.2 ([#619](https://github.com/lumen-oss/lux/pull/619))

## `lux-cli` - [0.3.8](https://github.com/lumen-oss/lux/compare/v0.3.7...v0.3.8) - 2025-04-21

### Added
- windows msvc toolchain support ([#501](https://github.com/lumen-oss/lux/pull/501))
- `lx generate-rockspec`

### Fixed
- lockfile entries removed after `lx add` ([#617](https://github.com/lumen-oss/lux/pull/617))

## `lux-cli` - [0.3.7](https://github.com/lumen-oss/lux/compare/v0.3.6...v0.3.7) - 2025-04-16

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.3.6](https://github.com/lumen-oss/lux/compare/v0.3.5...v0.3.6) - 2025-04-14

### Other
- use compilation target to get platform identifier ([#597](https://github.com/lumen-oss/lux/pull/597))

## `lux-cli` - [0.3.5](https://github.com/lumen-oss/lux/compare/v0.3.4...v0.3.5) - 2025-04-14

### Fixed
- *(cli/install-rockspec)* ensure luarocks is installed
- *(build)* wrap binaries ([#583](https://github.com/lumen-oss/lux/pull/583))

## `lux-cli` - [0.3.4](https://github.com/lumen-oss/lux/compare/v0.3.3...v0.3.4) - 2025-04-13

### Other
- updated the following local packages: lux-lib
## `lux-cli` - [0.3.3](https://github.com/lumen-oss/lux/compare/v0.3.2...v0.3.3) - 2025-04-11

### Other
- updated the following local packages: lux-lib
## `lux-cli` - [0.3.2](https://github.com/lumen-oss/lux/compare/v0.3.1...v0.3.2) - 2025-04-10

### Other
- updated the following local packages: lux-lib
## `lux-cli` - [0.3.1](https://github.com/lumen-oss/lux/compare/v0.3.0...v0.3.1) - 2025-04-10

### Other
- update Cargo.lock dependencies
## `lux-cli` - [0.3.0](https://github.com/lumen-oss/lux/compare/v0.2.4...v0.3.0) - 2025-04-08

### Added
- *(debug project)* flag to list included files ([#556](https://github.com/lumen-oss/lux/pull/556))

### Fixed
- [**breaking**] incompatible generated rockspec dependencies

### Other
- make `lx debug`'s description more obvious

## `lux-cli` - [0.2.4](https://github.com/lumen-oss/lux/compare/v0.2.3...v0.2.4) - 2025-04-08

### Fixed
- *(help)* remove [UNIMPLEMENTED] from `lx doc` help

## `lux-cli` - [0.2.3](https://github.com/lumen-oss/lux/compare/v0.2.2...v0.2.3) - 2025-04-07

### Added
- *(build)* flag to build only dependencies

### Fixed
- fix!(sync): lock constraint changes when syncing with project lockfile
- *(build)* project not added to lockfile

## `lux-cli` - [0.2.2](https://github.com/lumen-oss/lux/compare/v0.2.1...v0.2.2) - 2025-04-07

### Other
- updated the following local packages: lux-lib

## `lux-cli` - [0.2.1](https://github.com/lumen-oss/lux/compare/lux-cli-v0.2.0...lux-cli-v0.2.1) - 2025-04-06

### Other
- add `repository` for `lux-cli` so that `cargo binstall` works

## `lux-cli` - [0.2.0](https://github.com/lumen-oss/lux/compare/lux-cli-v0.1.0...lux-cli-v0.2.0) - 2025-04-06

### Added
- implicitly propagate environment variables to subprocesses
- enable vim mode for `lx new` selections
- `lx run` command
- *(`lx new`)* create `src` directory automatically
- *(pin)* operate on lux.toml if in a project ([#486](https://github.com/lumen-oss/lux/pull/486))
- build project on `lx lua` ([#485](https://github.com/lumen-oss/lux/pull/485))
- [**breaking**] allow overriding `etc` tree ([#457](https://github.com/lumen-oss/lux/pull/457))
- feat!(toml): `opt` and `pin` fields ([#456](https://github.com/lumen-oss/lux/pull/456))
- [**breaking**] optional packages ([#453](https://github.com/lumen-oss/lux/pull/453))
- `lux.loader`
- compute hashes for rockspecs dynamically
- *(update)* `--toml` flag to upgrade packages in lux.toml ([#449](https://github.com/lumen-oss/lux/pull/449))
- *(remove)* operate on projects ([#448](https://github.com/lumen-oss/lux/pull/448))
- *(update)* take an optional list of packages ([#446](https://github.com/lumen-oss/lux/pull/446))
- feat!(cli): remove `sync` command
- *(update)* operate on lux.toml and lux.lock if in a project ([#428](https://github.com/lumen-oss/lux/pull/428))

### Fixed
- use compilation target to get platform identifier ([#512](https://github.com/lumen-oss/lux/pull/512))
- `lx run` does not rebuild the project
- *(`lx new`)* don't search parents for existing project ([#493](https://github.com/lumen-oss/lux/pull/493))
- `no such file or directory` when running `lx fmt`
- *(uninstall)* properly handle dependencies

### Other
- turn `run_lua` into an operation
- [**breaking**] rename `lx run` to `lx exec`
- *(deps)* bump octocrab from 0.43.0 to 0.44.0 ([#499](https://github.com/lumen-oss/lux/pull/499))
- *(build)* add case for local project with no source ([#490](https://github.com/lumen-oss/lux/pull/490))
- inconsistent naming in `lx debug project`
- refactor!(toml): extract `LuaDependency` type ([#454](https://github.com/lumen-oss/lux/pull/454))
- prepare flake for new build sequence
- *(deps)* bump tokio from 1.43.0 to 1.44.0 ([#461](https://github.com/lumen-oss/lux/pull/461))
- [**breaking**] introduce `LocalLuaRockspec` and `RemoteLuaRockspec`
- [**breaking**] allow building of local rockspecs
- [**breaking**] break apart `ProjectToml` into `LocalProjectToml` and `RemoteProjectToml`
- [**breaking**] break rockspec apart into `LocalRockspec` and `RemoteRockspec`


