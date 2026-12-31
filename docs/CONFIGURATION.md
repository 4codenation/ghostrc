# Configuration

ghostrc embeds its default settings from [`Resources/Settings.json`](../Resources/Settings.json) and its language profiles from [`Resources/Languages.json`](../Resources/Languages.json). A project configuration can override defaults or define additional language profiles.

## Discovery and precedence

For each input file or directory, `ghostrc` searches that directory and its ancestors for `.ghostrc` or `.ghostrc.json`. An explicit `-config <file>` path takes precedence over discovery. Configuration values are combined with the built-in defaults; a setting in a language profile overrides the same top-level setting.

Run `ghostrc -init-config` from a directory without an existing config to create `.ghostrc.json` with all default options. It will fail rather than overwrite an existing `.ghostrc` or `.ghostrc.json`. When developing from a checkout, use `cargo run -- -init-config`.

## Common options

| Option | Type | Purpose |
| --- | --- | --- |
| `IndentSize` | number | Number of spaces used for indentation. |
| `TabWidth` | number | Display width used when handling tabs. |
| `UseTabs` | boolean | Indent with tabs instead of spaces. |
| `PrintWidth` | number | Preferred maximum line width for wrapping. |
| `WrapLongLines` | boolean | Enable wrapping of supported long lines. |
| `TrimTrailingWhitespace` | boolean | Remove trailing whitespace. |
| `InsertFinalNewline` | boolean | Ensure output ends with a newline. |
| `EndOfLine` | string | Line ending style, such as `LineFeed`. |
| `MaxBlankLines` | number | Maximum consecutive blank lines. |
| `IgnorePaths` | string array | Directory names not traversed during recursive formatting. |
| `IgnoreSuffixes` | string array | File-name suffixes excluded during discovery. |

Individual language profiles may override applicable common options and define engine-specific behavior. Inspect the built-in configuration for all available keys; unknown keys in user configuration produce warnings.

## Example

This project config uses two-space indentation and adds `*.mydsl` as a file extension for a custom profile:

```json
{
  "IndentSize": 2,
  "UseTabs": false,
  "Languages": {
    "MyDsl": {
      "Engine": "Whitespace",
      "Extensions": ["mydsl"],
      "LineComments": ["#"]
    }
  }
}
```

Profile names and engine names must match the supported implementation. Existing profiles can be customized by using their name under `Languages`; for example, set `"IndentSize": 2` inside `"Python"` to override only Python's indentation setting. Available engines and options are defined by the built-in profiles in `Resources/Languages.json` and the formatter source.
