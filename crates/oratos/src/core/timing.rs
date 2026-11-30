//! Page download timing and baseline comparison data (URL targets only).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Download timing for a single URL fetch. Advisory only; not a precise benchmark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchTiming {
    /// Milliseconds until response headers were received (time to first byte).
    pub ttfb_ms: u64,
    /// Milliseconds until the full response body was read.
    pub total_ms: u64,
    /// Decoded response body size in bytes.
    pub bytes: u64,
    /// HTTP status code.
    pub status: u16,
}

/// Per-URL download times parsed from a previous JSON audit report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaselineTimings {
    totals: HashMap<String, u64>,
}

impl BaselineTimings {
    /// Parse a previous `oratos audit --format json` report.
    ///
    /// Parsing is lenient: pages without `page.fetch.total_ms` are skipped. An error is returned
    /// only when the input is not JSON or has no `pages` array.
    pub fn from_report_json(json: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("not valid JSON: {e}"))?;
        let pages = value
            .get("pages")
            .and_then(|p| p.as_array())
            .ok_or_else(|| "missing `pages` array (is this an oratos JSON report?)".to_string())?;

        let mut totals = HashMap::new();
        for entry in pages {
            let page = entry.get("page");
            let url = page
                .and_then(|p| p.get("url_or_path"))
                .and_then(|u| u.as_str());
            let total = page
                .and_then(|p| p.get("fetch"))
                .and_then(|f| f.get("total_ms"))
                .and_then(|t| t.as_u64());
            if let (Some(url), Some(total)) = (url, total) {
                totals.insert(url.to_string(), total);
            }
        }
        Ok(Self { totals })
    }

    /// Baseline total download time for a page URL, if recorded.
    pub fn total_ms(&self, url: &str) -> Option<u64> {
        self.totals.get(url).copied()
    }

    pub fn len(&self) -> usize {
        self.totals.len()
    }

    pub fn is_empty(&self) -> bool {
        self.totals.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_totals_and_skips_pages_without_timing() {
        let json = r#"{
            "pages": [
                {"page": {"url_or_path": "https://a.test/", "fetch": {"ttfb_ms": 10, "total_ms": 120, "bytes": 5, "status": 200}}},
                {"page": {"url_or_path": "/local/index.html"}}
            ]
        }"#;
        let b = BaselineTimings::from_report_json(json).unwrap();
        assert_eq!(b.len(), 1);
        assert_eq!(b.total_ms("https://a.test/"), Some(120));
        assert_eq!(b.total_ms("/local/index.html"), None);
    }

    #[test]
    fn rejects_non_report_input() {
        assert!(BaselineTimings::from_report_json("not json").is_err());
        assert!(BaselineTimings::from_report_json("{}").is_err());
    }
}
