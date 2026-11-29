//! Enterprise-friendly static SVG badges (no external CDN).
//!
//! Shields-style flat badges for Oratos scores, plus a shields.io endpoint JSON
//! sidecar for optional dynamic badges.

use std::path::Path;

use anyhow::{bail, Context, Result};

use crate::core::CategoryScores;

/// Color for a score band (shields-style).
pub fn score_color(score: f64) -> &'static str {
    if score >= 80.0 {
        "#4c1"
    } else if score >= 50.0 {
        "#dfb317"
    } else {
        "#e05d44"
    }
}

/// shields.io color name for static badge URLs.
pub fn score_shields_color(score: f64) -> &'static str {
    if score >= 80.0 {
        "brightgreen"
    } else if score >= 50.0 {
        "yellow"
    } else {
        "red"
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Approximate text width for DejaVu Sans-like metrics (shields heuristic).
fn text_width(s: &str) -> f64 {
    s.chars()
        .map(|c| if c.is_ascii() { 6.5 } else { 9.0 })
        .sum()
}

fn segment_width(label: &str) -> f64 {
    (text_width(label) + 10.0).max(24.0)
}

/// Single flat badge: left label, right value.
pub fn flat_badge_svg(label: &str, message: &str, color: &str) -> String {
    let label_w = segment_width(label);
    let msg_w = segment_width(message);
    let total = label_w + msg_w;
    let label_cx = label_w / 2.0;
    let msg_cx = label_w + msg_w / 2.0;
    let label_esc = escape_xml(label);
    let msg_esc = escape_xml(message);
    let color_esc = escape_xml(color);

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total:.0}" height="20" role="img" aria-label="{label_esc}: {msg_esc}">
  <title>{label_esc}: {msg_esc}</title>
  <linearGradient id="s" x2="0" y2="100%">
    <stop offset="0" stop-color="#bbb" stop-opacity=".1"/>
    <stop offset="1" stop-opacity=".1"/>
  </linearGradient>
  <clipPath id="r"><rect width="{total:.0}" height="20" rx="3" fill="#fff"/></clipPath>
  <g clip-path="url(#r)">
    <rect width="{label_w:.0}" height="20" fill="#555"/>
    <rect x="{label_w:.0}" width="{msg_w:.0}" height="20" fill="{color_esc}"/>
    <rect width="{total:.0}" height="20" fill="url(#s)"/>
  </g>
  <g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" text-rendering="geometricPrecision" font-size="110">
    <text aria-hidden="true" x="{label_cx:.1}" y="150" fill="#010101" fill-opacity=".3" transform="scale(.1)" textLength="{label_tl:.0}">{label_esc}</text>
    <text x="{label_cx:.1}" y="140" transform="scale(.1)" textLength="{label_tl:.0}">{label_esc}</text>
    <text aria-hidden="true" x="{msg_cx:.1}" y="150" fill="#010101" fill-opacity=".3" transform="scale(.1)" textLength="{msg_tl:.0}">{msg_esc}</text>
    <text x="{msg_cx:.1}" y="140" transform="scale(.1)" textLength="{msg_tl:.0}">{msg_esc}</text>
  </g>
</svg>
"##,
        total = total,
        label_w = label_w,
        msg_w = msg_w,
        label_cx = label_cx * 10.0,
        msg_cx = msg_cx * 10.0,
        label_tl = text_width(label) * 10.0,
        msg_tl = text_width(message) * 10.0,
        label_esc = label_esc,
        msg_esc = msg_esc,
        color_esc = color_esc,
    )
}

/// Overall Oratos score badge (`oratos` · `{score}/100`).
pub fn overall_badge_svg(scores: &CategoryScores) -> String {
    let message = format!("{:.0}/100", scores.overall);
    flat_badge_svg("oratos", &message, score_color(scores.overall))
}

/// Category score badge.
pub fn category_badge_svg(label: &str, score: f64) -> String {
    let message = format!("{score:.0}/100");
    flat_badge_svg(label, &message, score_color(score))
}

/// shields.io endpoint JSON (schemaVersion 1) for the overall score.
pub fn shields_endpoint_json(scores: &CategoryScores) -> String {
    let message = format!("{:.0}/100", scores.overall);
    let color = score_shields_color(scores.overall);
    serde_json::json!({
        "schemaVersion": 1,
        "label": "oratos",
        "message": message,
        "color": color,
    })
    .to_string()
}

/// Static shields.io badge URL for the overall score (score baked into the URL).
pub fn static_shields_url(scores: &CategoryScores) -> String {
    let score = format!("{:.0}", scores.overall);
    let color = score_shields_color(scores.overall);
    // message is SCORE/100 → SCORE%2F100
    format!("https://img.shields.io/badge/oratos-{score}%2F100-{color}")
}

/// Markdown snippet for embedding the local overall badge.
pub fn shields_markdown_snippet(scores: &CategoryScores) -> String {
    format!(
        "![Oratos](oratos.svg)\n\nStatic shields.io (score baked into URL):\n\n\
         ![Oratos]({})\n",
        static_shields_url(scores)
    )
}

/// Write badge artifacts to `path`.
///
/// - If `path` ends with `.svg`, write the overall badge only (no sidecar).
/// - Otherwise treat as a directory and write overall + category SVGs,
///   `oratos-shields.json`, and `oratos-shields.md`.
///
/// Returns paths written.
pub fn write_badges(path: &Path, scores: &CategoryScores) -> Result<Vec<std::path::PathBuf>> {
    let is_svg_file = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));

    if is_svg_file {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("create badge parent {}", parent.display()))?;
            }
        }
        let svg = overall_badge_svg(scores);
        std::fs::write(path, svg).with_context(|| format!("write badge {}", path.display()))?;
        eprintln!("badge: {}", path.display());
        eprintln!("badge: shields URL {}", static_shields_url(scores));
        return Ok(vec![path.to_path_buf()]);
    }

    // Directory mode (path may not exist yet).
    if path.exists() && path.is_file() {
        bail!(
            "badge-output path exists and is a file without .svg extension: {}",
            path.display()
        );
    }
    std::fs::create_dir_all(path)
        .with_context(|| format!("create badge directory {}", path.display()))?;

    let mut written = Vec::new();
    let files: [(&str, String); 5] = [
        ("oratos.svg", overall_badge_svg(scores)),
        ("oratos-seo.svg", category_badge_svg("seo", scores.seo)),
        (
            "oratos-accessibility.svg",
            category_badge_svg("accessibility", scores.accessibility),
        ),
        (
            "oratos-structured.svg",
            category_badge_svg("structured", scores.structured_data),
        ),
        (
            "oratos-llm.svg",
            category_badge_svg("llm", scores.llm_readiness),
        ),
    ];

    for (name, contents) in files {
        let out = path.join(name);
        std::fs::write(&out, contents).with_context(|| format!("write badge {}", out.display()))?;
        written.push(out);
    }

    let json_path = path.join("oratos-shields.json");
    std::fs::write(&json_path, shields_endpoint_json(scores))
        .with_context(|| format!("write {}", json_path.display()))?;
    written.push(json_path);

    let md_path = path.join("oratos-shields.md");
    std::fs::write(&md_path, shields_markdown_snippet(scores))
        .with_context(|| format!("write {}", md_path.display()))?;
    written.push(md_path);

    for p in &written {
        eprintln!("badge: {}", p.display());
    }
    eprintln!("badge: shields URL {}", static_shields_url(scores));

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_scores() -> CategoryScores {
        CategoryScores {
            seo: 90.0,
            accessibility: 72.0,
            structured_data: 40.0,
            llm_readiness: 85.0,
            // weighted: 90*0.3 + 72*0.25 + 40*0.25 + 85*0.2 = 27+18+10+17 = 72
            overall: 72.0,
        }
    }

    #[test]
    fn score_bands() {
        assert_eq!(score_color(90.0), "#4c1");
        assert_eq!(score_color(80.0), "#4c1");
        assert_eq!(score_color(50.0), "#dfb317");
        assert_eq!(score_color(49.9), "#e05d44");
    }

    #[test]
    fn shields_color_names() {
        assert_eq!(score_shields_color(90.0), "brightgreen");
        assert_eq!(score_shields_color(50.0), "yellow");
        assert_eq!(score_shields_color(10.0), "red");
    }

    #[test]
    fn overall_svg_contains_label_and_score() {
        let svg = overall_badge_svg(&sample_scores());
        assert!(svg.contains("oratos"));
        assert!(svg.contains("72/100"));
        assert!(svg.contains("#dfb317"));
        assert!(svg.contains("aria-label=\"oratos: 72/100\""));
        assert!(svg.starts_with("<svg"));
    }

    #[test]
    fn overall_badge_snapshot() {
        insta::assert_snapshot!(overall_badge_svg(&sample_scores()));
    }

    #[test]
    fn category_svg() {
        let svg = category_badge_svg("seo", 90.0);
        assert!(svg.contains("seo"));
        assert!(svg.contains("90/100"));
        assert!(svg.contains("#4c1"));
    }

    #[test]
    fn shields_endpoint_json_shape() {
        let raw = shields_endpoint_json(&sample_scores());
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["schemaVersion"], 1);
        assert_eq!(v["label"], "oratos");
        assert_eq!(v["message"], "72/100");
        assert_eq!(v["color"], "yellow");
    }

    #[test]
    fn static_shields_url_encodes_slash() {
        let url = static_shields_url(&sample_scores());
        assert_eq!(url, "https://img.shields.io/badge/oratos-72%2F100-yellow");
    }

    #[test]
    fn write_badges_svg_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("score.svg");
        let written = write_badges(&path, &sample_scores()).unwrap();
        assert_eq!(written.len(), 1);
        let body = std::fs::read_to_string(&path).unwrap();
        assert!(body.contains("72/100"));
    }

    #[test]
    fn write_badges_directory() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("badges");
        let written = write_badges(&out, &sample_scores()).unwrap();
        assert_eq!(written.len(), 7);
        assert!(out.join("oratos.svg").is_file());
        assert!(out.join("oratos-seo.svg").is_file());
        assert!(out.join("oratos-accessibility.svg").is_file());
        assert!(out.join("oratos-structured.svg").is_file());
        assert!(out.join("oratos-llm.svg").is_file());
        assert!(out.join("oratos-shields.json").is_file());
        assert!(out.join("oratos-shields.md").is_file());
        let json: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(out.join("oratos-shields.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(json["message"], "72/100");
    }
}
