<div align="center">
  <img src="public/images/grc.svg" width="160" alt="ghostrc logo">

  <h1>ghostrc</h1>
  <p><strong>Write Freely. Format Beautifully.</strong></p>
  <p>A configurable, multi-language code formatter written in Rust.</p>

  <a href="https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml">
    <img src="https://github.com/MatrixTM26/ghostrc/actions/workflows/ci.yml/badge.svg" alt="CI status">
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-AGPL--3.0-blue.svg" alt="AGPL-3.0 license">
  </a>
</div>

<br>

ghostrc (`GhostFormatter`) brings everyday formatting tasks into one small CLI. Format a file, check a whole project in CI, or tune language profiles with a `.ghostrc.json` configuration.

> **Early development:** ghostrc is actively evolving. Language profiles are configurable formatter rules—not a promise of complete parsing or compatibility with every language feature.

## Why ghostrc?

| Strength | What it means |
| --- | --- |
| **One CLI, many formats** | Work across source code, markup, configuration, and text formats. |
| **Fits your workflow** | Preview output, write changes in place, or check formatting without modifying files. |
| **Made to customize** | Override shared style options or individual language profiles. |
| **Ready for larger trees** | Discover files recursively, respect ignore settings, and process files in parallel. |

## Get started

You'll need the [Rust stable toolchain](https://www.rust-lang.org/tools/install) and Cargo.

```sh
git clone https://github.com/MatrixTM26/ghostrc.git
cd ghostrc
cargo build --release
```

The executable is at `target/release/GhostFormatter` (`GhostFormatter.exe` on Windows). During development, run it with `cargo run -- <options>`.

## Use it

```sh
# See available options and configured language profiles
cargo run -- --Help
cargo run -- --Languages

# Preview formatted output; the source file is left untouched
cargo run -- path/to/file.rs

# Format files in place
cargo run -- --Write path/to/file.rs path/to/source/

# Check formatting in a CI job (exit code 1 means formatting is needed)
cargo run -- --Check path/to/source/

# Format stdin using the language profile for the given filename
cat path/to/file.rs | cargo run -- --StandardInput file.rs
```

Without `--Write` or `--Check`, formatted content is sent to standard output. `--Write` and `--Check` cannot be combined.

<details>
<summary><strong>CLI options and exit codes</strong></summary>

| Option | What it does |
| --- | --- |
| `--Write` | Format files in place. |
| `--Check` | Report files needing formatting; exit with `1` if any do. |
| `--Configuration <file>` | Load a specific configuration file. |
| `--StandardInput <file>` | Format standard input using the language of the supplied filename. |
| `--Initialize` | Create `.ghostrc.json` in the current directory; refuses to overwrite an existing config. |
| `--Languages` | List configured language profiles. |
| `--Verbose` | Also show unchanged files. |
| `--Debug` | Show the language and formatter engine selected for each file. |
| `--Version` | Print the program version. |
| `--Help` | Print usage information. |

| Exit code | Meaning |
| --- | --- |
| `0` | Success; no formatting changes are needed when checking. |
| `1` | `--Check` found files that need formatting. |
| `2` | An error occurred. |

</details>

## Language profiles

The built-in configuration currently includes these profiles:

| Category | Profiles |
| --- | --- |
| Systems & application languages | C, C++, Objective-C, C#, Java, Rust, Go, Kotlin, Swift, Dart, Scala, Groovy, PHP, Zig |
| Web & markup | JavaScript, JSX, TypeScript, TSX, CSS, SCSS, Less, HTML, Vue, XML |
| Data & configuration | JSON, JSONC, Protocol Buffers, YAML, TOML, Properties, INI, CONF, CFG |
| Scripts & text | Python, Shell, Markdown, SQL, Lua, Ruby, Makefile, Dockerfile, PowerShell |

The exact extensions and profile rules are listed in [`Resources/DefaultConfiguration.json`](Resources/DefaultConfiguration.json). Check the active configuration with `cargo run -- --Languages`.

## Make it yours

Create a starter config in a directory that doesn't already contain `.ghostrc` or `.ghostrc.json`:

```sh
cargo run -- --Initialize
```

Then customize the generated `.ghostrc.json`, or start with a small override:

```json
{
  "IndentSize": 2,
  "UseTabs": false,
  "PrintWidth": 100,
  "Languages": {
    "Python": {
      "IndentSize": 4
    }
  }
}
```

ghostrc searches the input directory and its ancestors for `.ghostrc` or `.ghostrc.json`. Pass `--Configuration <file>` to select a config explicitly. User settings override built-in defaults; a language-specific value overrides the corresponding shared option. See the [configuration guide](docs/CONFIGURATION.md) for details.

## Contributing

Issues, ideas, and pull requests are welcome. Start with the [contributor guide](CONTRIBUTING.md), and please follow our [Code of Conduct](CODE-OF-CONDUCT.md).

## License

Licensed under the [GNU Affero General Public License v3.0](LICENSE).
