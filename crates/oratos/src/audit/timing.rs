//! Advisory download-timing findings (`performance_hint` category; never affect scores).

use crate::core::{BaselineTimings, Category, FetchTiming, Finding, Severity};

pub const RULE_SLOW_RESPONSE: &str = "perf.slow-response";
pub const RULE_SLOWER_THAN_BASELINE: &str = "perf.slower-than-baseline";
pub const RULE_SLOW_TTFB: &str = "perf.slow-ttfb";

/// Thresholds for timing findings.
#[derive(Debug, Clone)]
pub struct TimingOptions {
    /// Total download time (ms) above which a page is flagged slow. `0` disables the check.
    pub slow_ms: u64,
    /// Time to first byte (ms) above which a page gets an info finding. `0` disables the check.
    pub slow_ttfb_ms: u64,
    /// A page regresses only when slower than the baseline by at least this ratio...
    pub regression_ratio: f64,
    /// ...and by at least this many milliseconds (avoids noise on fast pages).
    pub regression_min_ms: u64,
    /// Per-URL baseline from a previous JSON report.
    pub baseline: Option<BaselineTimings>,
}

impl TimingOptions {
    pub const DEFAULT_SLOW_MS: u64 = 3000;
    /// Google's "good" TTFB threshold (800 ms).
    pub const DEFAULT_SLOW_TTFB_MS: u64 = 800;
    pub const DEFAULT_REGRESSION_RATIO: f64 = 1.5;
    pub const DEFAULT_REGRESSION_MIN_MS: u64 = 300;
}

impl Default for TimingOptions {
    fn default() -> Self {
        Self {
            slow_ms: Self::DEFAULT_SLOW_MS,
            slow_ttfb_ms: Self::DEFAULT_SLOW_TTFB_MS,
            regression_ratio: Self::DEFAULT_REGRESSION_RATIO,
            regression_min_ms: Self::DEFAULT_REGRESSION_MIN_MS,
            baseline: None,
        }
    }
}

/// Timing findings for one page. Pages without timing (local files) produce none.
pub fn timing_findings(
    url: &str,
    fetch: Option<&FetchTiming>,
    options: &TimingOptions,
) -> Vec<Finding> {
    let Some(fetch) = fetch else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    let total = fetch.total_ms;

    if options.slow_ms > 0 {
        if total > options.slow_ms {
            findings.push(
                Finding::new(
                    RULE_SLOW_RESPONSE,
                    Severity::Warning,
                    Category::PerformanceHint,
                    format!(
                        "Page took {total} ms to download (first byte after {} ms), over the {} ms threshold.",
                        fetch.ttfb_ms, options.slow_ms
                    ),
                )
                .with_recommendation(
                    "Check server response time, caching, compression, and page weight. \
                     Timing is advisory and can vary with network and CDN conditions.",
                ),
            );
        } else if total > options.slow_ms / 2 {
            findings.push(Finding::new(
                RULE_SLOW_RESPONSE,
                Severity::Info,
                Category::PerformanceHint,
                format!(
                    "Page took {total} ms to download, over half of the {} ms threshold.",
                    options.slow_ms
                ),
            ));
        }
    }

    if options.slow_ttfb_ms > 0 && fetch.ttfb_ms > options.slow_ttfb_ms {
        findings.push(
            Finding::new(
                RULE_SLOW_TTFB,
                Severity::Info,
                Category::PerformanceHint,
                format!(
                    "Server took {} ms to send the first byte, over the {} ms TTFB guidance.",
                    fetch.ttfb_ms, options.slow_ttfb_ms
                ),
            )
            .with_recommendation(
                "Check server processing, caching, and proximity to users. Timing is advisory and varies with network conditions.",
            ),
        );
    }

    if let Some(baseline_ms) = options.baseline.as_ref().and_then(|b| b.total_ms(url)) {
        let slower_by = total.saturating_sub(baseline_ms);
        if (total as f64) > (baseline_ms as f64) * options.regression_ratio
            && slower_by >= options.regression_min_ms
        {
            findings.push(
                Finding::new(
                    RULE_SLOWER_THAN_BASELINE,
                    Severity::Warning,
                    Category::PerformanceHint,
                    format!(
                        "Page took {total} ms to download, {slower_by} ms slower than the baseline of {baseline_ms} ms."
                    ),
                )
                .with_recommendation(
                    "Compare against a baseline from the same runner type; re-run to rule out network noise.",
                ),
            );
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fetch(total_ms: u64) -> FetchTiming {
        FetchTiming {
            // Keep TTFB under the 800 ms guidance so these tests only cover total-time logic.
            ttfb_ms: 10,
            total_ms,
            bytes: 100,
            status: 200,
        }
    }

    fn baseline(url: &str, ms: u64) -> BaselineTimings {
        let json = format!(
            r#"{{"pages":[{{"page":{{"url_or_path":"{url}","fetch":{{"ttfb_ms":1,"total_ms":{ms},"bytes":1,"status":200}}}}}}]}}"#
        );
        BaselineTimings::from_report_json(&json).unwrap()
    }

    #[test]
    fn local_pages_produce_no_findings() {
        assert!(timing_findings("a.html", None, &TimingOptions::default()).is_empty());
    }

    #[test]
    fn fast_page_is_clean() {
        assert!(timing_findings("u", Some(&fetch(100)), &TimingOptions::default()).is_empty());
    }

    #[test]
    fn slow_page_warns_and_half_threshold_is_info() {
        let opts = TimingOptions::default();
        let warn = timing_findings("u", Some(&fetch(3001)), &opts);
        assert_eq!(warn.len(), 1);
        assert_eq!(warn[0].severity, Severity::Warning);
        assert_eq!(warn[0].rule_id, RULE_SLOW_RESPONSE);

        let info = timing_findings("u", Some(&fetch(2000)), &opts);
        assert_eq!(info[0].severity, Severity::Info);

        assert!(timing_findings("u", Some(&fetch(1500)), &opts).is_empty());
    }

    #[test]
    fn slow_ms_zero_disables_slow_check() {
        let opts = TimingOptions {
            slow_ms: 0,
            slow_ttfb_ms: 0,
            ..Default::default()
        };
        assert!(timing_findings("u", Some(&fetch(60_000)), &opts).is_empty());
    }

    #[test]
    fn slow_ttfb_is_info_and_above_800ms_only() {
        let opts = TimingOptions {
            slow_ms: 0,
            ..Default::default()
        };
        let slow = FetchTiming {
            ttfb_ms: 801,
            total_ms: 900,
            bytes: 100,
            status: 200,
        };
        let f = timing_findings("u", Some(&slow), &opts);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].rule_id, RULE_SLOW_TTFB);
        assert_eq!(f[0].severity, Severity::Info);
        assert_eq!(f[0].category, Category::PerformanceHint);

        let ok = FetchTiming {
            ttfb_ms: 800,
            total_ms: 900,
            bytes: 100,
            status: 200,
        };
        assert!(timing_findings("u", Some(&ok), &opts).is_empty());
    }

    #[test]
    fn regression_needs_both_ratio_and_absolute_increase() {
        let opts = TimingOptions {
            slow_ms: 0,
            baseline: Some(baseline("u", 1000)),
            ..Default::default()
        };
        // 1.5x ratio exactly: not over.
        assert!(timing_findings("u", Some(&fetch(1500)), &opts).is_empty());
        // Over ratio and over 300 ms.
        let f = timing_findings("u", Some(&fetch(1600)), &opts);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].rule_id, RULE_SLOWER_THAN_BASELINE);
        assert_eq!(f[0].category, Category::PerformanceHint);
    }

    #[test]
    fn regression_ignored_when_absolute_increase_is_small() {
        let opts = TimingOptions {
            slow_ms: 0,
            baseline: Some(baseline("u", 50)),
            ..Default::default()
        };
        // 4x slower but only 150 ms more.
        assert!(timing_findings("u", Some(&fetch(200)), &opts).is_empty());
    }

    #[test]
    fn missing_baseline_page_is_ignored() {
        let opts = TimingOptions {
            slow_ms: 0,
            baseline: Some(baseline("other", 10)),
            ..Default::default()
        };
        assert!(timing_findings("u", Some(&fetch(5000)), &opts).is_empty());
    }

    #[test]
    fn faster_than_baseline_is_clean() {
        let opts = TimingOptions {
            slow_ms: 0,
            baseline: Some(baseline("u", 5000)),
            ..Default::default()
        };
        assert!(timing_findings("u", Some(&fetch(100)), &opts).is_empty());
    }
}
