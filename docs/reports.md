# Reports

Oratos supports five report formats in v0.1.0:

- Console
- JSON
- Markdown
- HTML
- SARIF

## Console

The console report is optimized for local iteration and CI logs:

```bash
oratos audit ./dist --format console
```

## JSON

The JSON output is a stable `AuditReport` model intended for CI and tooling integrations:

```bash
oratos audit ./dist --format json --output report.json
```

See [`docs/json-schema.md`](json-schema.md) for the documented stable shape.

## Markdown / HTML

Use Markdown for PR comments and HTML for human-friendly browsing:

```bash
oratos audit ./dist --format markdown --output report.md
oratos audit ./dist --format html --output report.html
```

## SARIF

SARIF is useful for CI pipelines and code scanning tools:

```bash
oratos audit ./dist --format sarif --output report.sarif
```

### GitHub code scanning (optional)

If you want to upload SARIF to GitHub code scanning, you can add a step using `github/codeql-action/upload-sarif@v4`.

## Download timing

URL audits record how long each page took to download (first byte, total, size, HTTP status). Console, Markdown, and HTML reports show a "Download timing" section, and JSON includes `pages[].page.fetch` (see [json-schema.md](json-schema.md)). Local files and directories have no timing.

Three advisory findings (category `performance_hint`, never counted in scores):

- `perf.slow-response`: warning when the total download time exceeds `--slow-ms` (default 3000), info above half of that
- `perf.slow-ttfb`: info when the time to first byte exceeds 800 ms (Google's "good" TTFB guidance; `slow_ttfb_ms` in `[timing]`)
- `perf.slower-than-baseline`: warning when a page is at least 1.5x and 300 ms slower than in a previous JSON report passed with `--baseline`

```bash
oratos audit https://example.com --format json --output baseline.json
# later
oratos audit https://example.com --baseline baseline.json
```

Oratos measures HTTP download time of the HTML document. It does not measure rendering metrics such as LCP, INP, or CLS, which need a real browser.

Thresholds and timeouts live in the `[timing]` section of [configuration.md](configuration.md#timing-section-url-targets). Timing is a hint, not a benchmark: compare against a baseline from the same runner type and re-run before acting on a single warning.

## Score badges

Oratos can emit **self-contained SVG badges** (shields-style layout, no CDN) after an audit. Badges are opt-in and independent of `--format` / `--output`, so you can emit SARIF for CI and still write a badge for the README.

```bash
# Overall badge only
oratos audit ./dist --badge-output docs/badges/oratos.svg

# Directory: overall + category SVGs + shields sidecar
oratos audit ./dist --badge-output docs/badges
```

Directory mode writes:

| File | Contents |
|------|----------|
| `oratos.svg` | Overall score |
| `oratos-seo.svg` | SEO |
| `oratos-accessibility.svg` | Accessibility |
| `oratos-structured.svg` | Structured data |
| `oratos-llm.svg` | LLM readiness |
| `oratos-shields.json` | [shields.io endpoint](https://shields.io/badges/endpoint-badge) JSON (`schemaVersion: 1`) |
| `oratos-shields.md` | Ready-to-paste markdown (local SVG + static shields URL) |

Embed a committed local badge in Markdown:

```markdown
![Oratos](docs/badges/oratos.svg)
```

### shields.io (optional)

**Static URL** — score baked into the URL (printed to stderr when badges are written; also in `oratos-shields.md`):

```markdown
![Oratos](https://img.shields.io/badge/oratos-85%2F100-brightgreen)
```

**Dynamic endpoint** — host `oratos-shields.json` at a stable HTTPS URL (GitHub Pages, gist, etc.), then:

```markdown
![Oratos](https://img.shields.io/endpoint?url=https://USER.github.io/REPO/oratos-shields.json)
```

Local SVGs are best for private forges and air-gapped docs; no shields.io dependency is required for the primary path.

