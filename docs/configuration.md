# Configuration

Oratos **v0.2.0** supports an optional project file `oratos.toml`. CLI flags override file values.

## Discovery

Oratos searches for `oratos.toml` starting at the audit target (file or directory) and walks up parent directories. Use `--config path/to/oratos.toml` to load a specific file.

Copy [examples/oratos.toml.example](../examples/oratos.toml.example) to your site root as `oratos.toml`.

## Audit section

```toml
[audit]
fail_under = 85.0
strict = false
format = "console"   # console | json | markdown | html | sarif
ignore_rules = ["seo.missing-twitter-card"]
changed_only = false
# badge_output = "docs/badges"
```

| Key | Description |
|-----|-------------|
| `fail_under` | Exit non-zero if overall score is below threshold (0–100) |
| `strict` | Exit non-zero on any warning or error |
| `format` | Default report format |
| `ignore_rules` | Suppress findings with these `rule_id`s |
| `changed_only` | Only audit HTML files changed in `git diff HEAD` (directory targets) |
| `badge_output` | Write score badge SVG(s) to a `.svg` file (overall) or a directory (overall + categories + shields sidecar) |

CLI equivalents: `--fail-under`, `--strict`, `--format`, `--changed-only`, `--badge-output`.

## Crawl section (URL targets)

```toml
[crawl]
enabled = true
max_pages = 25
max_depth = 2
respect_robots = true
use_sitemap = true
```

| Key | Description |
|-----|-------------|
| `enabled` | When `true`, fetch multiple same-origin pages from a URL seed |
| `max_pages` | Maximum pages to fetch |
| `max_depth` | Link depth from seed |
| `respect_robots` | Skip paths disallowed in `/robots.txt` |
| `use_sitemap` | Seed URLs from `/sitemap.xml` |

CLI: `--crawl` enables crawl for a URL audit (uses `[crawl]` limits from config when present).

## Timing section (URL targets)

Download timing is recorded for every URL page. Slow pages and slowdowns against a baseline are reported as `performance_hint` findings, which never change scores. Timing is advisory: CI runners, CDNs, and cold caches add noise.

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

| Key | Description |
|-----|-------------|
| `slow_ms` | `perf.slow-response`: warning above this total download time, info above half of it (`0` disables; default 3000) |
| `slow_ttfb_ms` | `perf.slow-ttfb`: info when the time to first byte exceeds this (`0` disables; default 800) |
| `regression_ratio` | `perf.slower-than-baseline` needs the page to be at least this many times slower than the baseline (default 1.5) |
| `regression_min_ms` | ...and at least this many ms slower (default 300), so fast pages do not flag on noise |
| `connect_timeout_secs` | TCP connect timeout (default 10) |
| `timeout_secs` | Overall request timeout (default 30) |
| `baseline` | Path to a previous `--format json` report to compare against |

CLI equivalents: `--baseline <REPORT_JSON>`, `--slow-ms <MS>`, `--timeout-secs <SECS>`.

Timeout failures stop a single-URL audit with an error; during a crawl the page is skipped. Warnings fail the run only under `--strict`; to keep `--strict` but ignore timing, add `ignore_rules = ["perf.slow-response", "perf.slow-ttfb", "perf.slower-than-baseline"]`.

**v0.1.x behavior:** without `oratos.toml` and without `--crawl`, a URL target still audits **one page** only.

## Future (v0.3+)

LLM provider settings, custom scoring weights, and per-rule severity overrides are planned; see [docs/roadmap.md](roadmap.md).
