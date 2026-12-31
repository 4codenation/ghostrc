# GhostRC

**GhostRC (GhostFormatter)** is a local, all-in-one code formatter written in Rust. It formats files and directories using language-aware profiles and configurable style rules, with preview, check, copy, and in-place write modes.

[![Rust CI](https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml/badge.svg)](https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-blue.svg)](LICENSE)

![GhostRC](public/images/grc.png)

## Features

- **68 supported language profiles** covering common programming languages, markup, configuration, and text formats.
- Format individual files, directories, or standard input; recursively discover supported files by default.
- Select languages, exclude matching paths, and control recursive discovery.
- Choose a safe preview, a check-only run, formatted copies, or in-place writes with optional backups.
- Review changes with a diff, watch files for updates, and process files in parallel.
- Configure shared defaults and per-language profiles with `.ghostrc` or `.ghostrc.json`.
- Run entirely on your machine; GhostRC does not require an external formatting service.

Formatting behavior varies by language profile. GhostRC is a formatter, not a compiler or a guarantee that source code is syntactically or semantically valid. Review changes before applying them to important files.

## Supported languages

The built-in profiles are: Assembly, Astro, Batch, C, C++, C#, CMake, Clojure, CSS, Dart, DeviceTree, Dockerfile, Elixir, Erlang, Fish, Fortran, GLSL, Go, GraphQL, Groovy, Haskell, HLSL, HTML, Java, JavaScript, JavaScript React (JSX), Julia, JSON, Kotlin, LinkerScript, Lisp, Lua, Makefile, Markdown, Nim, Nix, Objective-C, Pascal, Perl, PHP, PowerShell, Prisma, Properties, Protobuf, Python, R, Ruby, Rust, Scala, SCSS, Shell, Solidity, SQL, Suricata, Svelte, Swift, Terraform, TOML, TypeScript, TypeScript React (TSX), VHDL, Verilog, Vim, XML, Yaml, Yara, and Zig.

Run `-list-supported` to see each profile's formatting engine and recognized file extensions.

## Requirements

- Rust stable toolchain with Cargo.

## Build from source

```sh
git clone https://github.com/MatrixTM26/ghostrc.git
cd ghostrc
cargo build --release
```

The executable is `target/release/GhostFormatter` (on Windows, `target/release/GhostFormatter.exe`). Check the available profiles and CLI help:

```sh
./target/release/GhostFormatter -list-supported
./target/release/GhostFormatter -help
```

## Quick start

Preview formatting for a directory. Preview is the default and does not modify the source files:

```sh
./target/release/GhostFormatter -target-dir src -diff
```

Check whether files need formatting. The command exits with status `1` when changes are needed and `0` when they are already formatted; a processing error exits with status `2`:

```sh
./target/release/GhostFormatter -target-dir src -check
```

Write formatted results in place. Add `-backup` to keep a `.Backup` copy of each original file:

```sh
./target/release/GhostFormatter -target-dir src -overwrite -backup
```

Write copies to a separate directory instead of changing the originals:

```sh
./target/release/GhostFormatter -target-dir src -copy -output-dir formatted-output
```

Format selected languages or individual files:

```sh
./target/release/GhostFormatter -target-dir . -language Rust,JavaScript
./target/release/GhostFormatter -target-file src/main.rs,src/Application.rs
```

Format source from standard input by providing a filename so GhostRC can choose the matching profile:

```sh
printf 'fn main(){println!("hello");}' | ./target/release/GhostFormatter -stdin example.rs
```

## Configuration

Create a starter `.ghostrc.json` in the current directory:

```sh
./target/release/GhostFormatter -init-config
```

GhostRC loads `.ghostrc` or `.ghostrc.json` from the target directory or its ancestors. Use `-config <file>` to provide an explicit configuration file, `-no-config` to ignore discovered configuration, or `-set Key=Value` to override a setting for one run. Command-line options such as `-indent-size`, `-line-width`, `-use-tabs`, and `-end-of-line` provide shortcuts for common overrides.

See the [configuration guide](docs/CONFIGURATION.md) for examples and the options available to language profiles. `Resources/Help.txt` lists all command-line options.

## Development

Run the same checks used by the GitHub Actions workflow:

```sh
cargo check --all-targets --locked
cargo test --all-targets --locked
```

Contributions should follow [CONTRIBUTING.md](.github/CONTRIBUTING.md). Please report suspected vulnerabilities privately according to [SECURITY.md](SECURITY.md), not in a public issue.

## License

GhostRC is distributed under the [GNU Affero General Public License v3.0](LICENSE).

## Contact

[CONTACT](mailto:anonymous.matrixtm26.dev@gmail.com)

<p align="center">Copyright &copy; 2023-2026 MatrixTM26 &middot; All Rights Reserved</p>
