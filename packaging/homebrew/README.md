# Homebrew formula

Source of truth for the formula lives here. Publish by copying to
[`latentmeta/homebrew-tap`](https://github.com/latentmeta/homebrew-tap) as `Formula/oratos.rb`.

Checksums for the current version come from the GitHub Release `SHA256SUMS` file. [`scripts/post-release.sh`](../../scripts/post-release.sh) writes them into this formula and publishes it to the tap:

```bash
./scripts/post-release.sh --version 0.4.0 --checksums --publish-taps
```

Users:

```bash
brew install latentmeta/tap/oratos
```
