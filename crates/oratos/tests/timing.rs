use std::time::Duration;

use assert_cmd::Command;
use oratos::html::{load_pages, HttpTimeouts, LoadOptions};
use oratos::{
    audit_pages, audit_pages_with, BaselineTimings, Category, PageRef, Severity, TimingOptions,
};
use predicates::prelude::*;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head><title>Timing Page</title></head>
<body><main><h1>Hello</h1><p>Content served by the mock HTTP server for timing tests.</p></main>
</body></html>"#;

async fn mount(server: &MockServer, route: &str, delay: Duration) {
    Mock::given(method("GET"))
        .and(path(route))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(HTML)
                .set_delay(delay),
        )
        .mount(server)
        .await;
}

#[tokio::test]
async fn url_fetch_records_ordered_timing() {
    let server = MockServer::start().await;
    mount(&server, "/slowish", Duration::from_millis(300)).await;

    let url = format!("{}/slowish", server.uri());
    let pages = load_pages(&url, &LoadOptions::default()).await.unwrap();
    let fetch = pages[0].fetch.expect("URL pages carry timing");

    assert!(fetch.ttfb_ms >= 250, "ttfb {}", fetch.ttfb_ms);
    assert!(fetch.total_ms >= fetch.ttfb_ms);
    assert_eq!(fetch.status, 200);
    assert_eq!(fetch.bytes, HTML.len() as u64);

    let report = audit_pages(&url, &pages);
    assert_eq!(report.pages[0].page.fetch, Some(fetch));
}

#[tokio::test]
async fn fast_page_has_no_slow_response_finding() {
    let server = MockServer::start().await;
    mount(&server, "/fast", Duration::ZERO).await;

    let url = format!("{}/fast", server.uri());
    let pages = load_pages(&url, &LoadOptions::default()).await.unwrap();
    let report = audit_pages(&url, &pages);

    assert!(report
        .pages
        .iter()
        .flat_map(|p| &p.findings)
        .all(|f| f.category != Category::PerformanceHint));
}

#[tokio::test]
async fn slow_page_gets_warning_without_changing_scores() {
    let server = MockServer::start().await;
    mount(&server, "/slow", Duration::from_millis(300)).await;

    let url = format!("{}/slow", server.uri());
    let pages = load_pages(&url, &LoadOptions::default()).await.unwrap();

    let relaxed = audit_pages_with(
        &url,
        &pages,
        &TimingOptions {
            slow_ms: 60_000,
            ..Default::default()
        },
    );
    let strict = audit_pages_with(
        &url,
        &pages,
        &TimingOptions {
            slow_ms: 100,
            ..Default::default()
        },
    );

    let finding = strict.pages[0]
        .findings
        .iter()
        .find(|f| f.rule_id == "perf.slow-response")
        .expect("slow-response finding");
    assert_eq!(finding.severity, Severity::Warning);
    assert_eq!(finding.category, Category::PerformanceHint);
    assert!((strict.scores.overall - relaxed.scores.overall).abs() < f64::EPSILON);
}

#[tokio::test]
async fn baseline_regression_is_reported() {
    let server = MockServer::start().await;
    mount(&server, "/regress", Duration::from_millis(600)).await;

    let url = format!("{}/regress", server.uri());
    let pages = load_pages(&url, &LoadOptions::default()).await.unwrap();

    let baseline_json = format!(
        r#"{{"pages":[{{"page":{{"url_or_path":"{url}","fetch":{{"ttfb_ms":5,"total_ms":10,"bytes":1,"status":200}}}}}}]}}"#
    );
    let options = TimingOptions {
        slow_ms: 0,
        baseline: Some(BaselineTimings::from_report_json(&baseline_json).unwrap()),
        ..Default::default()
    };
    let report = audit_pages_with(&url, &pages, &options);
    assert!(report.pages[0]
        .findings
        .iter()
        .any(|f| f.rule_id == "perf.slower-than-baseline"));
}

#[tokio::test]
async fn request_timeout_fails_load() {
    let server = MockServer::start().await;
    mount(&server, "/hang", Duration::from_secs(5)).await;

    let url = format!("{}/hang", server.uri());
    let options = LoadOptions {
        timeouts: HttpTimeouts::from_secs(5, 1),
        ..Default::default()
    };
    let started = std::time::Instant::now();
    let err = load_pages(&url, &options).await.unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(4));
    assert!(format!("{err:#}").contains("HTTP request failed"));
}

#[tokio::test]
async fn local_files_have_no_timing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), HTML).unwrap();
    let pages = load_pages(dir.path().to_str().unwrap(), &LoadOptions::default())
        .await
        .unwrap();
    assert!(pages[0].fetch.is_none());
    let report = audit_pages(dir.path().to_str().unwrap(), &pages);
    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains("\"fetch\""));
}

#[test]
fn page_ref_without_fetch_deserializes() {
    let page: PageRef = serde_json::from_str(r#"{"url_or_path":"a.html"}"#).unwrap();
    assert!(page.fetch.is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_baseline_roundtrip() {
    let server = MockServer::start().await;
    mount(&server, "/fast", Duration::ZERO).await;
    mount(&server, "/slow", Duration::from_millis(600)).await;
    let fast_url = format!("{}/fast", server.uri());
    let slow_url = format!("{}/slow", server.uri());

    let dir = tempfile::tempdir().unwrap();
    let report_path = dir.path().join("first.json");

    // First run writes a JSON report that includes timing.
    Command::cargo_bin("oratos")
        .unwrap()
        .args([
            "audit",
            &fast_url,
            "--format",
            "json",
            "--output",
            report_path.to_str().unwrap(),
        ])
        .assert()
        .success();
    let first = std::fs::read_to_string(&report_path).unwrap();
    assert!(first.contains("\"total_ms\""));

    // Using that report as the baseline: no regression.
    Command::cargo_bin("oratos")
        .unwrap()
        .args([
            "audit",
            &fast_url,
            "--baseline",
            report_path.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("perf.slower-than-baseline").not())
        .stdout(predicate::str::contains("Download timing"));

    // A tiny hand-written baseline for the slow URL: regression warning, exit 0 unless --strict.
    let slow_baseline = dir.path().join("slow.json");
    std::fs::write(
        &slow_baseline,
        format!(
            r#"{{"pages":[{{"page":{{"url_or_path":"{slow_url}","fetch":{{"ttfb_ms":5,"total_ms":10,"bytes":1,"status":200}}}}}}]}}"#
        ),
    )
    .unwrap();

    Command::cargo_bin("oratos")
        .unwrap()
        .args([
            "audit",
            &slow_url,
            "--baseline",
            slow_baseline.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("perf.slower-than-baseline"));

    Command::cargo_bin("oratos")
        .unwrap()
        .args([
            "audit",
            &slow_url,
            "--baseline",
            slow_baseline.to_str().unwrap(),
            "--strict",
        ])
        .assert()
        .failure();

    // A missing baseline is only a warning.
    Command::cargo_bin("oratos")
        .unwrap()
        .args([
            "audit",
            &fast_url,
            "--baseline",
            "/nonexistent/baseline.json",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("warning: cannot read baseline"));
}
