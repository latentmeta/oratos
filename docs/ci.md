# CI/CD

Oratos is a command-line tool for CI/CD. Add it as one step in the pipeline that builds your website, so every build is checked for SEO, accessibility, structured data and AI readiness before it ships. **It needs no Rust toolchain:** install a release binary.

Install options: [install.md](install.md).

## Where Oratos fits

Run it after the step that produces the HTML (a static build, a Phoenix prerender, a `dist/` folder) and before deploy:

```text
checkout → build site → oratos audit → test → deploy
```

- **Local output:** audit the built directory (`./dist`, `./priv/static`, `public/`). This is fast and needs no network.
- **Live site:** audit a URL after deploy to staging or preview, with `--crawl` for several pages. This also records download timing (see [Download timing regression in CI](#download-timing-regression-in-ci)).

Oratos exits with status `1` when a gate fails (`--fail-under`, `--strict`) or when the audit itself errors. That is what makes the job red. Reports are written with `--format sarif`, `json`, `html` or `markdown` and uploaded as artifacts.

## GitHub Actions

```yaml
- uses: actions/checkout@v4
- name: Install Oratos
  uses: latentmeta/oratos/.github/actions/setup-oratos@v0.4.0
  with:
    version: "0.4.0"   # omit for latest
- name: Build site
  run: npm ci && npm run build
- name: Oratos audit
  run: oratos audit ./dist --fail-under 85 --strict
```

A complete example workflow is in [`.github/workflows/oratos-audit-example.yml`](../.github/workflows/oratos-audit-example.yml). It runs in the Oratos repo and uses the local action from the checkout. When you copy it, replace that `uses:` line with the pinned `latentmeta/oratos/.github/actions/setup-oratos@v0.4.0` form shown above.

## GitLab CI

This assumes an earlier `build` job wrote the site to `public/` and passed it on as an artifact. The install script needs `curl` and `tar`, so the job uses an image that has them. Change the image if your runners already provide them.

```yaml
oratos-audit:
  stage: test
  image: debian:bookworm-slim
  dependencies: [build]
  before_script:
    - apt-get update && apt-get install -y --no-install-recommends curl ca-certificates
    - curl -fsSL https://raw.githubusercontent.com/latentmeta/oratos/v0.4.0/scripts/install.sh | ORATOS_VERSION=v0.4.0 ORATOS_INSTALL_DIR=/usr/local/bin sh
  script:
    - oratos audit public --fail-under 85 --format sarif --output oratos.sarif
  artifacts:
    when: always
    paths:
      - oratos.sarif
```

## Any other CI (shell)

The same two steps work in Jenkins, Buildkite, CircleCI, Azure Pipelines or a plain server cron job:

```bash
curl -fsSL https://raw.githubusercontent.com/latentmeta/oratos/v0.4.0/scripts/install.sh | ORATOS_VERSION=v0.4.0 sh
export PATH="$HOME/.local/bin:$PATH"   # the installer's default directory
oratos audit ./dist --fail-under 85 --strict
```

Set `ORATOS_INSTALL_DIR` to change the install location. Use `--format sarif --output <file>` to produce a report file for your CI's artifact step.

## Pinning the version

Pin the action and install script to a release tag (`@v0.4.0`), so a new Oratos release cannot change your build. Use `@main` only to test unreleased changes. Bump the tag when you upgrade. Check the [CHANGELOG](../CHANGELOG.md) for behavior changes first.

## Oratos project CI workflows

| Workflow | File | Purpose |
|----------|------|---------|
| **CI** | [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) | Format, Clippy, cross-platform tests, coverage (90% line gate), `cargo audit`, release builds, crates.io dry-run |
| **Code Quality** | [`.github/workflows/code-quality.yml`](../.github/workflows/code-quality.yml) | Format, Clippy, `cargo doc` (warnings denied), `cargo deny` |
| **Dependencies** | [`.github/workflows/dependencies.yml`](../.github/workflows/dependencies.yml) | Weekly security audit; optional PRs for dependency updates |
| **Release** | [`.github/workflows/release.yml`](../.github/workflows/release.yml) | Multi-arch binaries + `SHA256SUMS`, GitHub Release, crates.io publish |
| **Post-release** | [`.github/workflows/post-release.yml`](../.github/workflows/post-release.yml) | Homebrew/Scoop checksums, tap and bucket publish, install smoke tests |
| **PyPI** | [`.github/workflows/publish-pypi.yml`](../.github/workflows/publish-pypi.yml) | maturin wheels / sdist |
| **Test Setup** | [`.github/workflows/test-setup.yml`](../.github/workflows/test-setup.yml) | Smoke test after workflow changes |

## Fail thresholds

Fail the job when the overall score drops below a threshold:

```bash
oratos audit ./priv/static --fail-under 85
```

Fail the job when any warnings or errors exist:

```bash
oratos audit ./priv/static --strict
```

## SARIF in CI

```bash
oratos audit ./priv/static --format sarif --output reports/oratos.sarif
```

Upload the report as a workflow artifact (or feed it to GitHub Code Scanning when configured):

```yaml
- uses: latentmeta/oratos/.github/actions/setup-oratos@v0.4.0
- name: Oratos audit
  run: oratos audit ./priv/static --format sarif --output oratos.sarif

- name: Upload Oratos SARIF
  uses: actions/upload-artifact@v4
  with:
    name: oratos-sarif
    path: oratos.sarif
    if-no-files-found: error
```

## Score badges in CI

Regenerate committed badges (or upload them as artifacts) in the same job as the audit. `--badge-output` is independent of `--format`:

```yaml
- name: Oratos audit + badges
  run: |
    oratos audit ./priv/static \
      --format sarif --output oratos.sarif \
      --badge-output docs/badges

- name: Upload Oratos badges
  uses: actions/upload-artifact@v4
  with:
    name: oratos-badges
    path: docs/badges/
```

Optionally commit regenerated SVGs so the README embed stays current, or host `oratos-shields.json` (written next to the SVGs) for a [shields.io endpoint](https://shields.io/badges/endpoint-badge) badge. See [reports.md](reports.md#score-badges).

## Download timing regression in CI

URL audits report per-page download time and can warn when a page is slower than a previous run. Store the JSON report as an artifact and pass the last one as `--baseline`:

```yaml
- name: Download previous Oratos report
  uses: dawidd6/action-download-artifact@v6
  continue-on-error: true
  with:
    name: oratos-baseline
    workflow: oratos.yml
    path: baseline

- name: Oratos audit with timing baseline
  run: |
    BASELINE=""
    if [ -f baseline/oratos.json ]; then BASELINE="--baseline baseline/oratos.json"; fi
    oratos audit https://example.com --crawl --format json --output oratos.json $BASELINE

- name: Upload Oratos report as next baseline
  uses: actions/upload-artifact@v4
  with:
    name: oratos-baseline
    path: oratos.json
```

A missing or unreadable baseline only prints a warning. Findings are advisory (`perf.slow-response`, `perf.slow-ttfb`, `perf.slower-than-baseline`) and never change scores; they fail the run only with `--strict`, so ignore them via `ignore_rules` if you gate on `--strict`. CI and CDN noise is real: keep baselines from the same runner type and treat a single warning as a prompt to re-run.

For human-readable PR review, add a JSON or HTML report the same way:

```yaml
- name: Oratos HTML report
  run: oratos audit ./priv/static --format html --output oratos.html

- name: Upload Oratos HTML report
  uses: actions/upload-artifact@v4
  with:
    name: oratos-report
    path: oratos.html
```

## Coverage gate

The CI workflow enforces **90% line coverage** with `cargo-llvm-cov`:

```yaml
- name: Install cargo-llvm-cov
  uses: taiki-e/install-action@cargo-llvm-cov

- name: Coverage (minimum 90%)
  run: cargo llvm-cov --workspace --all-features --lcov --output-path lcov.info --ignore-filename-regex 'crates/oratos/src/(main|changed)\.rs' --fail-under-lines 90
```

The CLI entrypoint files (`main.rs`, `changed.rs`) are excluded from this aggregate metric because they are exercised through process-level integration tests (`assert_cmd`) rather than in-process unit coverage.

## Release secrets

Tag pushes (`v*`) trigger the release workflow. Configure:

- `CRATES_IO_TOKEN` — API token for `cargo publish` (repository secret)
- `HEX_API_KEY` — Hex.pm API key for `mix hex.publish` of [`packaging/hex`](../packaging/hex) (optional; job no-ops if unset)
- `NPM_TOKEN` — npm **Automation** access token with publish rights on `@latentmeta` (optional; job no-ops if unset)
- `PACKAGING_TOKEN` — fine-grained PAT with **Contents: write** on [`latentmeta/homebrew-tap`](https://github.com/latentmeta/homebrew-tap) and [`latentmeta/scoop-bucket`](https://github.com/latentmeta/scoop-bucket). The post-release workflow uses it to push `Formula/oratos.rb` and `oratos.json`.
- PyPI uses **Trusted Publishing** (no API token secret): GitHub Environment `pypi` + pending publisher on pypi.org for workflow `publish-pypi.yml`. See [docs/publishing.md](publishing.md#pypi-oratos).

## After the GitHub Release

[`.github/workflows/post-release.yml`](../.github/workflows/post-release.yml) starts when a release is published. It runs [`scripts/post-release.sh`](../scripts/post-release.sh), which:

1. Reads `SHA256SUMS` from the release and writes the digests into [`packaging/homebrew/oratos.rb`](../packaging/homebrew/oratos.rb) and [`packaging/scoop/oratos.json`](../packaging/scoop/oratos.json).
2. Commits those files to `main` (or opens a pull request if branch protection rejects the push).
3. Copies the formula to `latentmeta/homebrew-tap` as `Formula/oratos.rb` and the manifest to `latentmeta/scoop-bucket` as `oratos.json`.
4. Smoke-tests the published install channels: the release binary, crates.io, PyPI, npm, and Hex on Linux; Homebrew on macOS; Scoop on Windows. Registry checks wait up to about 10 minutes.

Run the same steps locally after the release assets exist:

```bash
./scripts/post-release.sh --version 0.4.0 --checksums
./scripts/post-release.sh --version 0.4.0 --publish-taps
./scripts/post-release.sh --version 0.4.0 --smoke
```

`--commit` and `--push-to main` record the checksums in this repo. With no step flags, the script updates checksums, publishes the tap and bucket, and runs the smoke tests. It does not commit unless you pass `--commit`.
