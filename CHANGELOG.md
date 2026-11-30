# Changelog

All notable changes to this project will be documented in this file.

## [0.4.0] - 2026-11-30

### Added

- **Page download timing:** URL audits record per-page `fetch` timing (`ttfb_ms`, `total_ms`, `bytes`, `status`) in JSON (`pages[].page.fetch`) and in the console, Markdown, and HTML reports; local files and directories are unchanged
- **Timing findings** (category `performance_hint`, never counted in scores): `perf.slow-response` (warning above `--slow-ms`, default 3000; info above half), `perf.slow-ttfb` (info above 800 ms time to first byte), and `perf.slower-than-baseline` (at least 1.5x and 300 ms slower than the baseline)
- `oratos audit --baseline <REPORT_JSON>` compares URL download times with a previous JSON report; a missing or malformed baseline is a warning, not an error
- `--slow-ms`, `--timeout-secs`, and a `[timing]` section in `oratos.toml` (`slow_ms`, `slow_ttfb_ms`, `regression_ratio`, `regression_min_ms`, `connect_timeout_secs`, `timeout_secs`, `baseline`)
- Library API: `audit_pages_with`, `TimingOptions`, `timing_findings`, `BaselineTimings`, `FetchTiming`, `HttpTimeouts`, `TimingConfig`; `LoadOptions` gains `timeouts`
- Console report: the "Download timing" block sits in the summary directly under the scores
- Hex wrapper docs list `--baseline`, `--slow-ms`, and `--timeout-secs`
- Docs: `perf.*` rules in the [rule catalog](docs/rules.md); timing sections in [reports](docs/reports.md), [configuration](docs/configuration.md), [CI](docs/ci.md), and [JSON schema](docs/json-schema.md)

### Changed

- HTTP fetches now have a 10 s connect timeout and a 30 s overall timeout by default (previously none)
- Roadmap: LLM provider work moves to v0.5.0; Phoenix and packaging items move to v0.6.0
- Report `core_version` is now `0.4.0`

## [0.3.3] - 2026-11-29

### Added

- **Score badges:** `oratos audit --badge-output <PATH>` writes self-contained, shields-style SVG badges (no CDN) after ignore rules are applied; independent of `--format` / `--output`
  - `PATH` ending in `.svg` writes the overall badge only
  - any other `PATH` is a directory: `oratos.svg`, `oratos-seo.svg`, `oratos-accessibility.svg`, `oratos-structured.svg`, `oratos-llm.svg`, plus `oratos-shields.json` ([shields.io endpoint](https://shields.io/badges/endpoint-badge), `schemaVersion` 1) and `oratos-shields.md` (paste-ready snippet)
  - color bands: ≥80 green, ≥50 yellow, otherwise red; a static `img.shields.io` URL is printed to stderr
- `oratos.toml` key `[audit] badge_output`; the CLI flag takes precedence
- Public library API: `write_badges`, `overall_badge_svg`, `category_badge_svg`, `flat_badge_svg`, `score_color`, `score_shields_color`, `shields_endpoint_json`, `static_shields_url`
- Docs: score badge sections in [reports](docs/reports.md) and [CI](docs/ci.md); `badge_output` in [configuration](docs/configuration.md)

### Fixed

- Security: refresh `Cargo.lock` to clear all open RustSec advisories (`cargo audit` and `cargo deny` clean):
  - `rustls` 0.23.40 → 0.23.46 (RUSTSEC-2026-0285, -0346, -0348, -0349)
  - `rustls-webpki` 0.103.13 → 0.103.17 (RUSTSEC-2026-0382)
  - `webpki-roots` 1.0.7 → 1.0.12 (RUSTSEC-2026-0381)
  - `url` 2.5.8 → 2.5.9 (RUSTSEC-2026-0592)
  - `quinn-proto` 0.11.16 → 0.11.19 (RUSTSEC-2026-0338, -0339, -0340, -0341, -0342, -0523, -0524) and `quinn-udp` 0.5.14 → 0.5.16 (RUSTSEC-2026-0538)
  - `tokio` 1.52.3 → 1.54.1 (RUSTSEC-2026-0386, unsound `AsyncFd`) and `rustix` 1.1.4 → 1.1.6 (RUSTSEC-2026-0486)
  - `chacha20` 0.10.1 (yanked) → 0.10.2

### Changed

- Report `core_version` is now `0.3.3`

## [0.3.2] - 2026-08-24

### Added

- Live multi-ecosystem install paths: Homebrew tap, Scoop bucket, asdf plugin repo, `@latentmeta/oratos` on npm, PyPI wheels
- Hex package docs aimed at Phoenix developers; Mix dep documented as `only: [:dev, :test], runtime: false`
- Hex CLI download via Req + `Req.Tar` / `Req.ZIP` (no `curl`/`tar`/`unzip` shell-outs)
- Release workflow publishes `@latentmeta/oratos` to npm (`NPM_TOKEN`)
- PyPI Trusted Publishing docs; sdist includes `LICENSE` for PEP 639

### Fixed

- Security: upgrade transitive `h2` to 0.4.19 (`RUSTSEC-2026-0258`)
- PyPI sdist rejected for missing `License-File`; maturin `include` + `license-files`
- mise docs: `oratos` is not in the registry — use `github:latentmeta/oratos` or a `tool_alias`

### Changed

- Report `core_version` is now `0.3.2`
- npm package scoped to `@latentmeta/oratos`

## [0.3.1] - 2026-07-13

### Added

- Multi-ecosystem install without Rust: [`scripts/install.sh`](scripts/install.sh), expanded release matrix (linux/macOS x86_64+aarch64, Windows) + `SHA256SUMS`
- Packaging: Homebrew formula, Scoop manifest, asdf plugin, npm wrapper, Hex/Mix package, PyPI maturin config
- Composite action [`.github/actions/setup-oratos`](.github/actions/setup-oratos)
- [docs/install.md](docs/install.md); README Install section leads with no-Rust paths
- Release workflow publishes Hex package (`packaging/hex`) via `HEX_API_KEY` after GitHub Release assets are up

### Fixed

- Security: upgrade `quick-xml` to 0.41 (RUSTSEC DoS advisories), `anyhow` to 1.0.103, `quinn-proto` to 0.11.16
- Hex package: architecture detection no longer uses `String` functions in guards (`mix compile`)
- crates.io / docs.rs README links use absolute GitHub URLs so documentation links resolve outside the repo

### Changed

- Report `core_version` is now `0.3.1`

## [0.3.0] - 2026-06-10

### Added

- **Single `oratos` crate** — library modules (`oratos::core`, `oratos::html`, `oratos::audit`, `oratos::report`, `oratos::generate`) plus the `oratos` CLI binary
- Petrify-style CI/CD workflows: CI, code quality, dependencies, release, test setup
- `cargo deny` policy ([`deny.toml`](deny.toml))
- Cross-platform site-root path helpers (`is_site_root_path`) for Windows backslash paths
- docs.rs crate documentation includes the full [README](README.md)

### Changed

- **Breaking:** former workspace crates (`oratos-core`, `oratos-html`, `oratos-audit`, `oratos-generate`, `oratos-report`) are no longer published separately — use `oratos = "0.3"` and `use oratos::{audit_pages, load_pages, ...}`
- `scraper` upgraded to 0.27 (drops unmaintained `fxhash` transitive dependency)
- Release workflow publishes to crates.io on `v*` tag push (`CRATES_IO_TOKEN`); Windows assets ship as `.zip`
- Report `core_version` is now `0.3.0`

### Fixed

- Windows: `structured.missing-organization` and other site-root rules failed on `\index.html` paths
- `cargo publish --dry-run` failed when rustdoc included README from outside the crate package

## [0.2.0] - 2026-06-08

### Added

- `oratos.toml` configuration (`[audit]`, `[crawl]`) with CLI override
- `--config`, `--crawl`, `--changed-only` audit flags
- Rule ignore list via `ignore_rules` in config
- HTTP crawl with robots.txt and sitemap.xml discovery (URL targets, `[crawl] enabled = true`)
- `oratos prompt phoenix` for Phoenix static export workflows
- JSON-LD hints: `structured.missing-article`, `structured.missing-organization`
- LLM provider trait preview in `oratos::generate` (not wired to CLI yet)
- ADRs 0002–0006, [roadmap](docs/roadmap.md), integration docs (pre-commit, Node/Python, GitHub Action example)

### Changed

- Workspace version 0.2.0; report headers use `core_version` 0.2.0

## [0.1.0] - 2026-05-27

### Added

- Workspace crates: `oratos-core`, `oratos-html`, `oratos-audit`, `oratos-generate`, `oratos-report`, `oratos` (CLI)
- `oratos audit` for local directories, single HTML files, and URLs
- Report formats: console, JSON, Markdown, HTML, SARIF
- `oratos generate llms` and `oratos generate metadata`
- `oratos prompt html` remediation prompts
- CI flags: `--fail-under`, `--strict`, `--output`
- Documentation: architecture, reports, scoring, JSON schema, rule catalog, tutorials (outlines)

### Fixed

- UTF-8-safe text truncation in generators
- Performance-hint category scoring for image dimension findings
- Site-level `llm.missing-llms-txt` (fires once per site, not per page)
- SARIF driver rules deduplication and empty location omission
- Internal link resolution for relative and root-relative paths
