# Contributing

Thanks for helping improve ghostrc. For substantial changes, open an issue first to discuss the approach. Keep pull requests focused and explain user-visible behavior changes.

## Development setup

Install the stable Rust toolchain, then clone the repository and run the project checks:

```sh
git clone https://github.com/MatrixTM26/ghostrc.git
cd ghostrc
cargo check --all-targets
cargo test --all-targets
```

The GitHub Actions workflow runs these checks for pushes and pull requests. Add focused tests when changing formatter behavior.

## Pull requests

1. Create a branch for your change.
2. Update relevant documentation, examples, or the default configuration.
3. Run the checks above and include the results in the pull request.
4. Use the pull request template and link any related issue.

Please do not include generated build output from `target/`. By contributing, you agree to follow the [Code of Conduct](CODE-OF-CONDUCT.md).
