# Packaging

Helpers for distributing Oratos **without requiring Rust**.

| Path | Purpose |
|------|---------|
| [`homebrew/oratos.rb`](homebrew/oratos.rb) | Homebrew formula (checksums filled by [`scripts/post-release.sh`](../scripts/post-release.sh)) |
| [`scoop/oratos.json`](scoop/oratos.json) | Scoop manifest (checksum filled by the same script) |
| [`asdf-oratos/`](asdf-oratos/) | asdf plugin (GitHub Releases) |
| [`npm/`](npm/) | npm package with `postinstall` binary download |
| [`hex/`](hex/) | Hex/Mix package (`mix oratos.audit`); published on `v*` tags via `HEX_API_KEY` |

Also:

- [`scripts/install.sh`](../scripts/install.sh) — curl installer
- [`.github/actions/setup-oratos`](../.github/actions/setup-oratos) — GitHub Actions composite action
- [`pyproject.toml`](../pyproject.toml) — PyPI / maturin `bindings = "bin"`

User docs: [docs/install.md](../docs/install.md).
