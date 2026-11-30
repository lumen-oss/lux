# Contributing guide

Contributions are more than welcome!

We label issues that we think should be easy for first-time contributors
with [`good-first-issue`](https://github.com/lumen-oss/lux/issues?q=is%3Aissue%20state%3Aopen%20label%3A%22good%20first%20issue%22).

This document assumes that you already know how to use GitHub and Git.
If that's not the case, we recommend [learning about it first here](https://docs.github.com/en/get-started/quickstart/hello-world).

## Invisible LLM Policy

We do not discriminate contributions based on if they were aided by AI tools or not.

Our standard is simple: if we cannot tell (or do not need to care) whether a
contribution was aided with LLMs, it is acceptable. As long as the contribution
meets our quality expectations, are correct, maintainable and show effort in
trying to solve the problem, we don't mind what tools you used.

We reserve the right to reject any issue, pull request or discussion that shows
any signs of low effort and noticeable LLM output.

## Creating pull requests

Please ensure your pull request title conforms to [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/),
as they may end up in our [generated changelog](./CHANGELOG.md).

> [!TIP]
>
> Look at our commit history for some examples for conventional commit
> prefixes and scopes we've used.

## Code style

See [docs/STYLEGUIDE.md](./docs/STYLEGUIDE.md) for module design and import style.

## CI

Our CI checks are run using [`nix`](https://nixos.org/download.html#download-nix).

## Development

You don't have to use `nix`.
But we recommend it, because it is easier to reproduce CI build/test failures
and our [nix dev shell](#nix-dev-shell) provides everything you need
to build Lux out of the box.

### Dev environment

See [README.md/Building from source](./README.md#wrench-building-from-source)
for build dependencies.
We use the following tools:

#### Formatting

- [`rustfmt`](https://github.com/rust-lang/rustfmt) [Rust]
- [`alejandra`](https://github.com/kamadorueda/alejandra) [Nix]

#### Linting

- [`cargo check`](https://doc.rust-lang.org/cargo/commands/cargo-check.html)
- [`clippy`](https://doc.rust-lang.org/clippy/)

### Nix dev shell

> [!IMPORTANT]
>
> Requires [flakes](https://nixos.wiki/wiki/Flakes) to be enabled.

For Nix users, we provide a `devShell` that can bootstrap
everything needed to build, format and lint Lux.

To enter a development shell:

```console
nix develop ".#lua51-ci"
```

To apply formatting and run linters, run

```console
nix fmt
```

Optionally, you can use [`direnv`](https://direnv.net/) to auto-load
the development shell. Just run `direnv allow`.

### Testing

We value proof of functionality in the form of automated tests.
For that, we rely on

- Unit/property tests, in a `tests` submodule of the respective modules to be tested.
- Integration tests: Modules in a `tests` directory.

We recommend [test driven development](https://martinfowler.com/bliki/TestDrivenDevelopment.html),
but that is up to you.

> [!NOTE]
>
> Impure unit tests that require a network connection cannot be built with Nix.
> So we try to avoid them if possible (this is not the case for integration tests,
> which we don't run with Nix).
> If a unit test absolutely needs a network connection, please gate it behind
> the `impure_tests` cargo feature:
>
> ```rust
> #[cfg(all(test, feature = "impure_tests"))]
> mod tests {
>     // ...
> }
> ```
>
> or, for a single test:
>
> ```rust
> #[cfg(feature = "impure_tests")]
> #[flaky_test(tokio, times = 5)]
> async fn test_that_needs_network() {
>     // ...
> }
> ```
>
> Impure tests are run in CI, so please mark them as flaky with
> [`flaky_test`](https://crates.io/crates/flaky_test) using `flaky_test(tokio, times = 5)`
> for async tests and `flaky_test(times = 5)` for sync ones.

#### Running tests without Nix

For reproducibility, we only run tests that can be sandboxed with `nix`,
skipping integration tests and impure tests that need a network connection.

Running `cargo test` locally will run all tests, including integration tests.

Or, if you are using [cargo-nextest](https://nexte.st/), we provide an alias:

```bash
cargo tt
```

To run lux-lua API tests:

```bash
cargo ttl
```

To run impure tests that require a network connection:

```bash
cargo tti
```

#### Running tests and checks with Nix

If you just want to run all checks that are available, run:

```console
nix flake check -Lv
```

To run individual checks, using Nix:

```console
nix build .#checks.<your-system>.<check> -Lv
```

For example:

```console
nix build .#checks.x86_64-linux.tests -Lv
nix build .#checks.x86_64-linux.lua-tests -Lv
```

For formatting and linting:

```console
nix build .#checks.<your-system>.git-hooks-check -Lv
```

#### Testing Lux manually

For convenience, we provide a `cargo lx` alias,
which will build Lux in debug mode and invoke its CLI with any arguments
you pass to it.

Example:

```conseole
cargo lx --help
```

> [!NOTE]
>
> If your contribution was tested manually, we will likely ask you to write some tests :)

### Workspace hack

We use [a hakari-managed workspace hack](https://docs.rs/cargo-hakari/latest/cargo_hakari/about/) to speed up compilation times.
When adding, updating or modifying dependencies, make sure to run

```console
cargo hakari generate
```

> [!IMPORTANT]
>
> Dependencies that can have mutually exclusive features
> (e.g. vendored vs. non-vendored) must be excluded via [the hakari config](./config/hakari.toml).

### Tracing

We instrument Lux with the [`tracing`](https://docs.rs/tracing/) crate.
When adding traces, be sure to [instrument async code properly](https://docs.rs/tracing/latest/tracing/struct.Span.html#in-asynchronous-code).
In general, prefer the [`#[instrument]` attribute macro](https://docs.rs/tracing/latest/tracing/attr.instrument.html),
as it automatically generates correct code when used on an async function.

### Profiling

Use [`samply`](https://github.com/mstange/samply) to record a CPU profile and
open it in the Firefox Profiler. `scripts/profile.sh` builds `lx` with debug
info and profiles a command in one go:

```console
# runs `lx install busted --force` as a default test
scripts/profile.sh

# any other invocation
scripts/profile.sh install busted --force --tree /tmp/lux-tree
```

### Schema generation

We generate JSON Schema for `config.toml` and `lux.toml` from their Rust types
using [`schemars`](https://github.com/GREsau/schemars).
The generated schemas are [published on the documentation site](https://lux.lumen-labs.org/reference).

The schema's `description` fields are populated from the doc comments on the
TOML-facing structs, e.g. `ConfigBuilder` in
[`lux-lib/src/config/mod.rs`](./lux-lib/src/config/mod.rs) and
`rockspec::toml::Partial` in
[`lux-lib/src/rockspec/toml/mod.rs`](./lux-lib/src/rockspec/toml/mod.rs),
as well as the build/test/source structs they nest.

> [!IMPORTANT]
>
> Doc comments on these fields are user-facing documentation.
> Write them with that in mind:
>
> - Describe the TOML option, not the Rust implementation.
> - Keep them concise, and mention the default (`Default: ...`) where one exists.
> - Use double quotes for string values (e.g. `">= 5.1"`).
> - Use backticks for identifiers, field names, commands and crates
>   (e.g. `version`, `make`, `diffy`).
> - Use `#[schemars(extend("x-lux-toml-example" = "..."))]` for TOML examples.
>   They are rendered as code blocks on the documentation site.

To preview the generated documentation:

```console
cargo lx util schema --kind lux-toml --output-format text
cargo lx util schema --kind config --output-format text
```
