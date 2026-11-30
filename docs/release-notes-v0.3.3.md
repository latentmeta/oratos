# Oratos v0.3.3

Score badges for READMEs and CI, plus a full refresh of vulnerable transitive dependencies.

## Highlights

### Score badges (new)

`oratos audit` can now write self-contained, shields-style SVG badges. No CDN or hosted service is required, so badges work on private forges and GitHub Enterprise.

```bash
# Overall badge only
oratos audit ./dist --badge-output docs/badges/oratos.svg

# Directory: overall + category badges + shields.io sidecar files
oratos audit ./dist --badge-output docs/badges
```

Embed the committed badge in your README:

```markdown
![Oratos](docs/badges/oratos.svg)
```

Directory mode writes:

| File | Contents |
|------|----------|
| `oratos.svg` | Overall score |
| `oratos-seo.svg` | SEO |
| `oratos-accessibility.svg` | Accessibility |
| `oratos-structured.svg` | Structured data |
| `oratos-llm.svg` | LLM readiness |
| `oratos-shields.json` | [shields.io endpoint](https://shields.io/badges/endpoint-badge) JSON (`schemaVersion` 1) |
| `oratos-shields.md` | Paste-ready Markdown (local SVG and static shields.io URL) |

Details:

- Color bands: score ≥ 80 green, ≥ 50 yellow, otherwise red.
- Badges reflect the final scores, after `ignore_rules` are applied.
- Badge output is independent of `--format` / `--output`, so a SARIF CI run can still emit a badge.
- A static `https://img.shields.io/badge/oratos-<score>%2F100-<color>` URL is printed to stderr.
- Configure it once in `oratos.toml` with `[audit] badge_output = "docs/badges"`. The CLI flag takes precedence.
- Library users can call `oratos::write_badges` and the individual SVG helpers.

See [docs/reports.md](https://github.com/latentmeta/oratos/blob/main/docs/reports.md#score-badges) and [docs/ci.md](https://github.com/latentmeta/oratos/blob/main/docs/ci.md#score-badges-in-ci).

### Security

All open advisories reported by `cargo audit` and `cargo deny` are resolved by refreshing `Cargo.lock` within existing semver ranges (no `Cargo.toml` dependency changes):

| Crate | From | To | Advisories |
|-------|------|----|------------|
| `rustls` | 0.23.40 | 0.23.46 | RUSTSEC-2026-0285, -0346, -0348, -0349 |
| `rustls-webpki` | 0.103.13 | 0.103.17 | RUSTSEC-2026-0382 |
| `webpki-roots` | 1.0.7 | 1.0.12 | RUSTSEC-2026-0381 |
| `url` | 2.5.8 | 2.5.9 | RUSTSEC-2026-0592 |
| `quinn-proto` | 0.11.16 | 0.11.19 | RUSTSEC-2026-0338, -0339, -0340, -0341, -0342, -0523, -0524 |
| `quinn-udp` | 0.5.14 | 0.5.16 | RUSTSEC-2026-0538 |
| `tokio` | 1.52.3 | 1.54.1 | RUSTSEC-2026-0386 |
| `rustix` | 1.1.4 | 1.1.6 | RUSTSEC-2026-0486 |
| `chacha20` | 0.10.1 (yanked) | 0.10.2 | yanked release |

## Upgrading

No breaking changes. `--badge-output` is opt-in; default behavior is unchanged. Report `core_version` is now `0.3.3`.

Install channels (after the release workflow finishes): crates.io (`cargo install oratos --version 0.3.3`), Homebrew, Scoop, asdf/mise, npm (`@latentmeta/oratos`), PyPI (`oratos`), Hex (`:oratos`). See [docs/install.md](https://github.com/latentmeta/oratos/blob/main/docs/install.md).
