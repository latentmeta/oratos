//! Deterministic audit rules for website visibility.

mod rules;
mod run;
mod target;
mod timing;

pub use rules::Rule;
pub use run::{audit_pages, audit_pages_with};
pub use target::resolve_target;
pub use timing::{timing_findings, TimingOptions};
