# GhostRC

**GhostRC** is an all-in-one command-line code formatter written in Rust. It formats files and directories using language-aware profiles and configurable style rules, with preview, check, copy, and in-place write modes.

[![Rust CI](https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml/badge.svg)](https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/ghostrc.svg)](https://crates.io/crates/ghostrc)
[![Downloads](https://img.shields.io/crates/d/ghostrc.svg)](https://crates.io/crates/ghostrc)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

![GhostRC](public/images/grc.png)

## Features

- **68 supported language profiles** covering programming languages, markup, configuration, and text formats.
- Format individual files, directories, or standard input; recursive directory discovery is enabled by default.
- Select languages, exclude matching paths, and disable recursion when needed.
- Preview output, check formatting, write formatted copies, or update files in place with optional backups.
- Inspect diffs, watch for file changes, and process files in parallel.
- Configure shared defaults and per-language profiles with `.ghostrc` or `.ghostrc.json`.
- Run locally without an external formatting service or runtime dependencies.

Formatting behavior varies by language profile. GhostRC is not a compiler and does not guarantee that source code is syntactically or semantically valid. Review output before applying changes to important files.

## Install

Install the published crate from [crates.io](https://crates.io/crates/ghostrc):

```sh
cargo install ghostrc
```

This installs the `ghostrc` executable. Verify the installation and see available language profiles:

```sh
ghostrc -version
ghostrc -list-supported
ghostrc -help
```

To install the latest source from GitHub instead:

```sh
cargo install --git https://github.com/MatrixTM26/ghostrc.git
```

## Supported languages

The built-in profiles are: Assembly, Astro, Batch, C, C++, C#, CMake, Clojure, CSS, Dart, DeviceTree, Dockerfile, Elixir, Erlang, Fish, Fortran, GLSL, Go, GraphQL, Groovy, Haskell, HLSL, HTML, Java, JavaScript, JavaScript React (JSX), Julia, JSON, Kotlin, LinkerScript, Lisp, Lua, Makefile, Markdown, Nim, Nix, Objective-C, Pascal, Perl, PHP, PowerShell, Prisma, Properties, Protobuf, Python, R, Ruby, Rust, Scala, SCSS, Shell, Solidity, SQL, Suricata, Svelte, Swift, Terraform, TOML, TypeScript, TypeScript React (TSX), VHDL, Verilog, Vim, XML, Yaml, Yara, and Zig.

Run `ghostrc -list-supported` to see each profile's formatting engine and recognized file extensions.

## Quick start

Preview formatting for a directory. Preview is the default and does not modify source files:

```sh
ghostrc -target-dir src -diff
```

Check whether files need formatting. The command exits with status `1` when formatting changes are needed, `0` when files are already formatted, and `2` when an error occurs:

```sh
ghostrc -target-dir src -check
```

Write formatted results in place. Add `-backup` to keep a `.Backup` copy of each original file:

```sh
ghostrc -target-dir src -overwrite -backup
```

Write copies to a separate directory instead of changing originals:

```sh
ghostrc -target-dir src -copy -output-dir formatted-output
```

Select languages or individual files:

```sh
ghostrc -target-dir . -language Rust,JavaScript
ghostrc -target-file src/main.rs,src/Application.rs
```

Format standard input by providing a filename so GhostRC can select the matching profile:

```sh
printf 'fn main(){println!("hello");}' | ghostrc -stdin example.rs
```

## Configuration

Create a starter `.ghostrc.json` in the current directory:

```sh
ghostrc -init-config
```

GhostRC discovers `.ghostrc` or `.ghostrc.json` in the target directory or its ancestors. Use `-config <file>` to specify a configuration file, `-no-config` to ignore discovered configuration, or `-set Key=Value` to override a setting for one run. Common shortcuts include `-indent-size`, `-line-width`, `-use-tabs`, and `-end-of-line`.

See the [configuration guide](docs/CONFIGURATION.md) for examples and language profile options. `ghostrc -help` lists every command-line option.

## Build from source

Requirements: the stable Rust toolchain and Cargo.

```sh
git clone https://github.com/MatrixTM26/ghostrc.git
cd ghostrc
cargo build --locked --release
```

The executable is written to `target/release/ghostrc` (`target/release/ghostrc.exe` on Windows).

## Releases and packages

Before a new release, update `version` in `Cargo.toml` to a version that has not already been published, commit the change, and push a matching version tag such as `v0.3.0`. Version tags matching `v*` run the release workflow. It validates the tag against `Cargo.toml`, checks and packages the crate, publishes it to crates.io, and creates a GitHub Release with Linux, macOS, and Windows binaries. Repository maintainers must configure the `CARGO_REGISTRY_TOKEN` repository Actions secret with a crates.io publish token before publishing a new version.

Install the crate from crates.io with `cargo install ghostrc`, or download a prebuilt archive from the [GitHub Releases](https://github.com/MatrixTM26/ghostrc/releases) page.

### Docker / GitHub Container Registry

Every version tag also builds and publishes a multi-platform image (`linux/amd64` and `linux/arm64`) to GitHub Container Registry:

```sh
docker pull ghcr.io/matrixtm26/ghostrc:latest
```

Preview files in the current directory by mounting it at `/workspace`:

```sh
docker run --rm \
  --user "$(id -u):$(id -g)" \
  -v "$PWD:/workspace" \
  ghcr.io/matrixtm26/ghostrc:latest \
  -target-dir src -diff
```

Use the same pattern with `-check`, `-copy`, or `-overwrite` to select another output mode. `-overwrite` changes files in the mounted directory, so review a preview first and ensure the mount is writable. The image runs as a non-root user by default; `--user` lets it write files using the host user's UID and GID. Pin a version tag such as `:0.3.0` instead of `:latest` for reproducible builds.

The first published GHCR package may be private by default. To make the image publicly pullable, open the `ghostrc` package settings under the GitHub account's Packages and change package visibility to **Public**.

## Development

Run the checks used by continuous integration:

```sh
cargo check --all-targets --locked
cargo test --all-targets --locked
cargo package --locked --no-verify
```

Contributions should follow [CONTRIBUTING.md](.github/CONTRIBUTING.md). Please report suspected vulnerabilities privately according to [SECURITY.md](SECURITY.md), not in a public issue.

## License

GhostRC is distributed under the [MIT License](LICENSE).

## Contact

[CONTACT](mailto:anonymous.matrixtm26.dev@gmail.com)

<p align="center">Copyright &copy; 2023-2026 MatrixTM26 &middot; All Rights Reserved</p>
