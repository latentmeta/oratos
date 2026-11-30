# JSON report schema (stable)

Oratos JSON output serializes `AuditReport` from `oratos::core`.

Top-level keys:

- `core_version` (string)
- `target` (object)
  - `path_or_url` (string)
  - `kind` (`directory` | `file` | `url` | `missing`)
- `pages` (array of page audits)
- `findings` (array of flattened findings)
- `scores` (object: `seo`, `accessibility`, `structured_data`, `llm_readiness`, `overall`)
- `page_count` (number)

Page audit object keys (`pages[]`):

- `page` (object)
  - `url_or_path` (string)
  - `title` (optional string)
  - `fetch` (optional object; URL targets only, omitted for local files)
    - `ttfb_ms` (number: milliseconds until response headers arrived)
    - `total_ms` (number: milliseconds until the body was fully read)
    - `bytes` (number: decoded body size)
    - `status` (number: HTTP status code)
- `findings` (array)
- `scores` (object)

Timing is advisory and varies with network conditions. A previous JSON report can be passed to `oratos audit --baseline` to flag pages that got slower.

Finding object keys:

- `rule_id` (string)
- `severity` (`info` | `warning` | `error`)
- `category` (`seo` | `accessibility` | `structured_data` | `llm_readiness` | `performance_hint`)
- `message` (string)
- `location` (optional object)
- `recommendation` (optional string)
- `docs_url` (optional string)

Stability guarantee:

- The `oratos::report` module includes an insta snapshot test for empty-report JSON shape.
- Additive fields may be introduced in minor releases, but existing fields should not be removed or renamed without a major-version migration note.
