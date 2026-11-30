# Release roadmap

High-level plan from v0.1.0 onward. See [CHANGELOG.md](../CHANGELOG.md) for shipped versions and [install.md](install.md) for multi-ecosystem distribution.

## v0.1.0 (shipped 2026-05-27)

CLI audit, reports, generators, crates.io, GitHub releases, CI with coverage gate.

## v0.2.0 (shipped 2026-06-08)

- `oratos.toml` configuration
- Rule ignores, changed-only audits
- HTTP crawl, robots.txt, sitemap discovery
- Richer JSON-LD hints (Article, Organization)
- `oratos prompt phoenix`

## v0.3.0 (shipped 2026-06-10)

- Single `oratos` crate (library modules + CLI)
- Petrify-style CI/CD workflows, `cargo deny`, docs.rs README
- Windows site-root path fixes; `scraper` 0.27

## v0.3.1 (shipped 2026-07-13)

- Multi-ecosystem install without Rust (`install.sh`, expanded release matrix + `SHA256SUMS`)
- Packaging: Homebrew / Scoop / asdf / npm / Hex / PyPI
- `setup-oratos` GitHub Action; Hex publish on `v*` tags
- Security dependency upgrades (`quick-xml` 0.41, etc.)

## v0.3.2 (shipped 2026-08-24)

- Finish distribution last mile: live Brew/Scoop/asdf/npm/PyPI; Hex Req download; npm `@latentmeta/oratos`
- Security: `h2` 0.4.19 (`RUSTSEC-2026-0258`)
- Docs: Phoenix Hex usage, mise `tool_alias`, PyPI Trusted Publishing

## v0.3.3 (shipped 2026-11-29)

- Score badges: `--badge-output` / `[audit] badge_output` (local SVG + shields.io endpoint JSON)
- Security: lockfile refresh for `rustls`, `rustls-webpki`, `webpki-roots`, `url`, `quinn-*`, `tokio`, `rustix`
- Later: GitHub Action to publish `oratos-shields.json` for dynamic shields.io badges

## v0.4.0 (shipped 2026-11-30)

- Page download timing for URL audits: per-page `fetch` timing (first byte, total, size, status) in reports
- `perf.slow-response` (default 3000 ms), `perf.slow-ttfb` (default 800 ms), and `perf.slower-than-baseline` findings via `--baseline <previous-report.json>`
- HTTP connect and request timeouts (`--timeout-secs`, `[timing]` config); advisory only, scores unchanged
- Later: browser-based metrics (LCP, INP, CLS) would need a headless browser and are not planned yet

## v0.5.0 (planned)

- LLM provider trait wired to CLI (`[llm]` config)
- Ollama and OpenAI-compatible backends
- Alt-text / caption review workflows (no auto-write)

## v0.6.0 (planned)

- `phoenix_seo` recommendation generator
- Expanded Phoenix tutorials
- Official pre-commit hook repo (pip-based)
- winget package
