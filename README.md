<div align="center">
  <img src="public/images/grc.svg" width="180" alt="ghostrc logo" />
  <h1>ghostrc</h1>
  <p><strong>Write Freely. Format Beautifully.</strong></p>
  <p>A configurable, multi-language code formatter written in Rust.</p>
  <a href="https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml"><img src="https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
</div>

ghostrc (the `GhostFormatter` CLI) formats files and directories using built-in language profiles and an optional `.ghostrc.json` configuration. It is under active development; formatting behavior and language coverage may evolve.

## Features

- Format individual files, recursively discovered directories, or standard input.
- Preview formatted output, write changes in place, or check formatting in CI.
- Configure indentation, whitespace, language profiles, and ignored paths.
- Run file formatting in parallel.

## Supported languages

The default configuration currently includes:

| Group | Languages |
| --- | --- |
| Curly-brace and markup | C, C++, Objective-C, C#, Java, Rust, Go, JavaScript, JSX, TypeScript, TSX, Kotlin, Swift, Dart, Scala, Groovy, PHP, Zig, Protocol Buffers, CSS, SCSS/Less, JSON/JSONC, HTML/Vue, XML |
| Other formats | Python, Shell, YAML, Markdown, TOML, SQL, Lua, Ruby, Makefile, Dockerfile, PowerShell, Properties/INI |

This describes configured profiles, not a guarantee of complete language parsing or compatibility with every language feature. See [`Resources/DefaultConfiguration.json`](Resources/DefaultConfiguration.json) for file extensions and profile settings.

## Requirements

- Rust stable toolchain and Cargo.

## Build

```sh
git clone https://github.com/MatrixTM26/ghostrc.git
cd ghostrc
cargo build --release
```

The executable is written to `target/release/GhostFormatter` (`GhostFormatter.exe` on Windows). You can also run it directly with `cargo run -- <options>`.

## Usage

```sh
# Show help or list configured languages
cargo run -- --Help
cargo run -- --Languages

# Print formatted output without modifying the input file
cargo run -- path/to/file.rs

# Format files in place, or check them in CI
cargo run -- --Write path/to/file.rs path/to/source/
cargo run -- --Check path/to/source/

# Format stdin according to the supplied filename's language
cat path/to/file.rs | cargo run -- --StandardInput file.rs

# Create the default .ghostrc.json in a directory without an existing config
cargo run -- --Initialize
```

`--Write` and `--Check` cannot be used together. Exit codes are `0` for success, `1` when `--Check` finds files that need formatting, and `2` for errors. Without either option, formatted output is written to standard output. Run `cargo run -- --Help` for the complete option list.

## Configuration

ghostrc discovers `.ghostrc` or `.ghostrc.json` from the input directory and its ancestors. Use `--Configuration <file>` to select a configuration explicitly. The default configuration is embedded in the program; a project config overrides the options it specifies. Start with `cargo run -- --Initialize` and see the [configuration guide](docs/CONFIGURATION.md) for available settings and examples.

## Project layout

```text
.
├── .github/       Issue/PR templates, automation, and CI
├── docs/          Contributor and configuration guides
├── Resources/     Built-in configuration and CLI help text
├── src/           Rust implementation
└── public/images/ Project artwork
```

## Contributing

Bug reports, feature requests, and pull requests are welcome. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request. By participating, you agree to follow the [Code of Conduct](CODE-OF-CONDUCT.md).

## License

ghostrc is distributed under the [GNU Affero General Public License v3.0](LICENSE).
