# Oratos v0.4.0

Download timing for URL audits: an early warning when a page is slow, or slower than it used to be.

## Highlights

### Page download timing (new)

Oratos is often used as a regression check for SEO and accessibility. v0.4.0 adds the same kind of check for page speed. When you audit a URL, each page now records how long it took to download:

```text
Scores:
  Overall:         77.3
  SEO:             54.0
  ...

Download timing:
  https://example.com/  412 ms total, first byte 380 ms, 18432 bytes, HTTP 200
```

JSON reports carry the same data under `pages[].page.fetch` (`ttfb_ms`, `total_ms`, `bytes`, `status`). Markdown and HTML reports get a "Download timing" section. Local files and directories have no timing, and their output is unchanged.

This is advisory, not a benchmark. It measures the HTTP download of the HTML document, not rendering metrics such as LCP, INP, or CLS (those need a real browser).

### Early-warning findings

Three new findings in the `performance_hint` category. They **never change scores**.

| Rule | Severity | When |
|------|----------|------|
| `perf.slow-response` | Warning (Info above half) | Total download over 3000 ms (`--slow-ms`, `slow_ms`) |
| `perf.slow-ttfb` | Info | Time to first byte over 800 ms (`slow_ttfb_ms`) |
| `perf.slower-than-baseline` | Warning | At least 1.5x **and** 300 ms slower than the baseline |

Requiring both a ratio and an absolute increase keeps fast pages from flagging on noise.

### Regression check with `--baseline`

Save a JSON report, then compare against it on the next run:

```bash
oratos audit https://example.com --format json --output baseline.json
# later, e.g. in CI
oratos audit https://example.com --baseline baseline.json
```

A missing or malformed baseline only prints a warning, and pages absent from the baseline are skipped. In CI, store the JSON report as an artifact and feed it back in as the next run's baseline. See [docs/ci.md](https://github.com/latentmeta/oratos/blob/main/docs/ci.md#download-timing-regression-in-ci).

### HTTP timeouts

URL fetches now use a 10 s connect timeout and a 30 s overall timeout. Before this release there was no timeout, so a hung server could hang the audit. Tune them with `--timeout-secs` or `[timing] connect_timeout_secs` / `timeout_secs`.

### Configuration

```toml
[timing]
slow_ms = 3000
slow_ttfb_ms = 800
regression_ratio = 1.5
regression_min_ms = 300
connect_timeout_secs = 10
timeout_secs = 30
# baseline = "oratos-baseline.json"
```

New flags: `--baseline <REPORT_JSON>`, `--slow-ms <MS>`, `--timeout-secs <SECS>`. See [docs/configuration.md](https://github.com/latentmeta/oratos/blob/main/docs/configuration.md#timing-section-url-targets) and [docs/reports.md](https://github.com/latentmeta/oratos/blob/main/docs/reports.md#download-timing).

### Library API

`audit_pages_with`, `TimingOptions`, `timing_findings`, `BaselineTimings`, `FetchTiming`, `HttpTimeouts`, and `TimingConfig` are exported. `audit_pages` keeps its signature and uses default thresholds. `LoadOptions` gains a `timeouts` field (it implements `Default`).

## Upgrading

No breaking changes to flags or the JSON report: `fetch` is an additive, optional field that is omitted for local targets.

- **`--strict` and URL audits:** `perf.slow-response` and `perf.slower-than-baseline` are warnings, and `--strict` fails on warnings. If you gate URL audits with `--strict` and do not want timing to fail the build, add them to `ignore_rules`:

  ```toml
  [audit]
  ignore_rules = ["perf.slow-response", "perf.slower-than-baseline"]
  ```

- **Timeouts:** pages slower than 30 s now fail a single-URL audit with an error (they are skipped in a crawl) instead of waiting indefinitely.
- **Rust library users:** `PageRef` and `HtmlPage` gain an optional `fetch` field. Code that builds them with struct literals must add `fetch: None`.
- **Hex users:** `~> 0.3.x` constraints do not match 0.4.0. Use `{:oratos, "~> 0.4.0"}`.
- Report `core_version` is now `0.4.0`.

## Roadmap shift

The LLM provider work (provider trait, Ollama and OpenAI-compatible backends, alt-text review) moves to **v0.5.0**. The `phoenix_seo` generator, pre-commit hook repo, and winget package move to **v0.6.0**. See [docs/roadmap.md](https://github.com/latentmeta/oratos/blob/main/docs/roadmap.md).

Install channels (after the release workflow finishes): crates.io (`cargo install oratos --version 0.4.0`), Homebrew, Scoop, asdf/mise, npm (`@latentmeta/oratos`), PyPI (`oratos`), Hex (`:oratos`). See [docs/install.md](https://github.com/latentmeta/oratos/blob/main/docs/install.md).
