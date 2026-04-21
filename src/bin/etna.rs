// ETNA workload runner for slotmap.
//
// Usage: cargo run --release --bin etna -- <tool> <property>
//   tool:     etna | proptest | quickcheck | crabcheck | hegel
//   property: KeyDataDebugFormat
//           | SparseSecondaryNullInsertIgnored
//           | SecondaryEntryDoesNotDoubleCount
//           | SlotmapCloneFromDropsOverwrittenSlot
//           | All
//
// Every invocation prints exactly one JSON line to stdout and exits 0
// (except argv parsing, which exits 2). Etna reads status from JSON —
// not the exit code — so framework-level failures (counterexamples,
// timeouts) still produce exit 0.

use slotmap::etna::{
    property_key_data_debug_format, property_secondary_entry_does_not_double_count,
    property_slotmap_clone_from_drops_overwritten_slot,
    property_sparse_secondary_null_insert_ignored, PropertyResult,
};

use crabcheck::quickcheck as crabcheck_qc;
use crabcheck::quickcheck::Arbitrary as CcArbitrary;
use hegel::{generators as hgen, HealthCheck, Hegel, Settings as HegelSettings, TestCase};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestCaseError, TestError};
use quickcheck::{QuickCheck, ResultStatus, TestResult};
use rand::Rng;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Default, Clone, Copy)]
struct Metrics {
    inputs: u64,
    elapsed_us: u128,
}

impl Metrics {
    fn combine(self, other: Metrics) -> Metrics {
        Metrics {
            inputs: self.inputs + other.inputs,
            elapsed_us: self.elapsed_us + other.elapsed_us,
        }
    }
}

type Outcome = (Result<(), String>, Metrics);

fn to_err(r: PropertyResult) -> Result<(), String> {
    match r {
        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
        PropertyResult::Fail(m) => Err(m),
    }
}

const ALL_PROPERTIES: &[&str] = &[
    "KeyDataDebugFormat",
    "SparseSecondaryNullInsertIgnored",
    "SecondaryEntryDoesNotDoubleCount",
    "SlotmapCloneFromDropsOverwrittenSlot",
];

fn cases_budget() -> u64 {
    std::env::var("ETNA_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200)
}

fn run_all<F: FnMut(&str) -> Outcome>(mut f: F) -> Outcome {
    let mut total = Metrics::default();
    let mut final_status: Result<(), String> = Ok(());
    for p in ALL_PROPERTIES {
        let (r, m) = f(p);
        total = total.combine(m);
        if r.is_err() && final_status.is_ok() {
            final_status = r;
        }
    }
    (final_status, total)
}

// ============================================================================
// Canonical witness inputs — keep in sync with tests/etna_witnesses.rs.
// ============================================================================

fn canonical_key_data_debug_format() -> (u32, u32) {
    // witness_key_data_debug_format_case_null_default
    (u32::MAX, 0)
}

fn canonical_sparse_secondary_null_insert() -> u64 {
    // witness_sparse_secondary_null_insert_ignored_case_small_value
    42
}

fn canonical_secondary_entry_double_count() -> (u32, u32) {
    // witness_secondary_entry_does_not_double_count_case_basic
    (100, 200)
}

fn canonical_slotmap_clone_from() -> (u8, u8) {
    // witness_slotmap_clone_from_drops_overwritten_slot_case_small
    (3, 1)
}

fn check_key_data_debug_format() -> Result<(), String> {
    let (idx, ver) = canonical_key_data_debug_format();
    to_err(property_key_data_debug_format(idx, ver))
}

fn check_sparse_secondary_null_insert() -> Result<(), String> {
    let v = canonical_sparse_secondary_null_insert();
    to_err(property_sparse_secondary_null_insert_ignored(v))
}

fn check_secondary_entry_double_count() -> Result<(), String> {
    let (a, b) = canonical_secondary_entry_double_count();
    to_err(property_secondary_entry_does_not_double_count(a, b))
}

fn check_slotmap_clone_from() -> Result<(), String> {
    let (n, r) = canonical_slotmap_clone_from();
    to_err(property_slotmap_clone_from_drops_overwritten_slot(n, r))
}

// ============================================================================
// Biased inputs for KeyDataDebugFormat.
//
// The null path in `property_key_data_debug_format` only fires when
// idx == u32::MAX. Uniform u32 generation hits that value with probability
// 1/2^32, so under default proptest/crabcheck strategies the null branch is
// effectively unreachable. `KdIdx` biases ~10% of draws to `u32::MAX` so every
// framework still has a chance to exercise both branches within the default
// 200-case budget. quickcheck's built-in u32 Arbitrary already includes
// `u32::MAX` as a problem value at a 1/10 rate, so we only wrap for proptest
// and crabcheck.
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct KdIdx(u32);

impl<R: Rng> CcArbitrary<R> for KdIdx {
    fn generate(rng: &mut R, _n: usize) -> Self {
        if rng.random_range(0..10) == 0 {
            KdIdx(u32::MAX)
        } else {
            KdIdx(rng.random())
        }
    }
}

fn kd_idx_strategy() -> BoxedStrategy<u32> {
    prop_oneof![
        1 => Just(u32::MAX),
        9 => any::<u32>(),
    ]
    .boxed()
}

// ============================================================================
// etna tool — deterministic canonical replay.
// ============================================================================

fn run_etna_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_etna_property);
    }
    let t0 = Instant::now();
    let result = match property {
        "KeyDataDebugFormat" => check_key_data_debug_format(),
        "SparseSecondaryNullInsertIgnored" => check_sparse_secondary_null_insert(),
        "SecondaryEntryDoesNotDoubleCount" => check_secondary_entry_double_count(),
        "SlotmapCloneFromDropsOverwrittenSlot" => check_slotmap_clone_from(),
        _ => {
            return (
                Err(format!("Unknown property for etna: {property}")),
                Metrics::default(),
            );
        }
    };
    (
        result,
        Metrics {
            inputs: 1,
            elapsed_us: t0.elapsed().as_micros(),
        },
    )
}

// ============================================================================
// proptest adapter
// ============================================================================

fn run_proptest_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_proptest_property);
    }
    let counter = Arc::new(AtomicU64::new(0));
    let t0 = Instant::now();
    let cfg = ProptestConfig {
        cases: cases_budget().min(u32::MAX as u64) as u32,
        max_shrink_iters: 32,
        failure_persistence: None,
        ..ProptestConfig::default()
    };
    let mut runner = proptest::test_runner::TestRunner::new(cfg);
    let result: Result<(), String> = match property {
        "KeyDataDebugFormat" => {
            let c = counter.clone();
            runner
                .run(&(kd_idx_strategy(), any::<u32>()), move |(idx, ver)| {
                    c.fetch_add(1, Ordering::Relaxed);
                    let cex = format!("(idx={} version_seed={})", idx, ver);
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        property_key_data_debug_format(idx, ver)
                    }));
                    match out {
                        Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                        Ok(PropertyResult::Fail(_)) | Err(_) => Err(TestCaseError::fail(cex)),
                    }
                })
                .map_err(|e| match e {
                    TestError::Fail(reason, _) => reason.to_string(),
                    other => other.to_string(),
                })
        }
        "SparseSecondaryNullInsertIgnored" => {
            let c = counter.clone();
            runner
                .run(&any::<u64>(), move |value| {
                    c.fetch_add(1, Ordering::Relaxed);
                    let cex = format!("(value={})", value);
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        property_sparse_secondary_null_insert_ignored(value)
                    }));
                    match out {
                        Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                        Ok(PropertyResult::Fail(_)) | Err(_) => Err(TestCaseError::fail(cex)),
                    }
                })
                .map_err(|e| match e {
                    TestError::Fail(reason, _) => reason.to_string(),
                    other => other.to_string(),
                })
        }
        "SecondaryEntryDoesNotDoubleCount" => {
            let c = counter.clone();
            runner
                .run(&(any::<u32>(), any::<u32>()), move |(a, b)| {
                    c.fetch_add(1, Ordering::Relaxed);
                    let cex = format!("(first_value={} second_value={})", a, b);
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        property_secondary_entry_does_not_double_count(a, b)
                    }));
                    match out {
                        Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                        Ok(PropertyResult::Fail(_)) | Err(_) => Err(TestCaseError::fail(cex)),
                    }
                })
                .map_err(|e| match e {
                    TestError::Fail(reason, _) => reason.to_string(),
                    other => other.to_string(),
                })
        }
        "SlotmapCloneFromDropsOverwrittenSlot" => {
            let c = counter.clone();
            runner
                .run(&(any::<u8>(), any::<u8>()), move |(n, r)| {
                    c.fetch_add(1, Ordering::Relaxed);
                    let cex = format!("(n_raw={} remove_raw={})", n, r);
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        property_slotmap_clone_from_drops_overwritten_slot(n, r)
                    }));
                    match out {
                        Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                        Ok(PropertyResult::Fail(_)) | Err(_) => Err(TestCaseError::fail(cex)),
                    }
                })
                .map_err(|e| match e {
                    TestError::Fail(reason, _) => reason.to_string(),
                    other => other.to_string(),
                })
        }
        _ => {
            return (
                Err(format!("Unknown property for proptest: {property}")),
                Metrics::default(),
            );
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = counter.load(Ordering::Relaxed);
    (result, Metrics { inputs, elapsed_us })
}

// ============================================================================
// quickcheck adapter (fork with `etna` feature — fn-pointer API)
// ============================================================================

static QC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn qc_key_data_debug_format(idx: u32, ver: u32) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        property_key_data_debug_format(idx, ver)
    }));
    match out {
        Ok(PropertyResult::Pass) => TestResult::passed(),
        Ok(PropertyResult::Discard) => TestResult::discard(),
        Ok(PropertyResult::Fail(_)) | Err(_) => TestResult::failed(),
    }
}

fn qc_sparse_secondary_null_insert(value: u64) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        property_sparse_secondary_null_insert_ignored(value)
    }));
    match out {
        Ok(PropertyResult::Pass) => TestResult::passed(),
        Ok(PropertyResult::Discard) => TestResult::discard(),
        Ok(PropertyResult::Fail(_)) | Err(_) => TestResult::failed(),
    }
}

fn qc_secondary_entry_double_count(a: u32, b: u32) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        property_secondary_entry_does_not_double_count(a, b)
    }));
    match out {
        Ok(PropertyResult::Pass) => TestResult::passed(),
        Ok(PropertyResult::Discard) => TestResult::discard(),
        Ok(PropertyResult::Fail(_)) | Err(_) => TestResult::failed(),
    }
}

fn qc_slotmap_clone_from(n: u8, r: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        property_slotmap_clone_from_drops_overwritten_slot(n, r)
    }));
    match out {
        Ok(PropertyResult::Pass) => TestResult::passed(),
        Ok(PropertyResult::Discard) => TestResult::discard(),
        Ok(PropertyResult::Fail(_)) | Err(_) => TestResult::failed(),
    }
}

fn run_quickcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_quickcheck_property);
    }
    QC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let budget = cases_budget();
    let qc_builder = || {
        QuickCheck::new()
            .tests(budget)
            .max_tests(budget.saturating_mul(4))
            .max_time(Duration::from_secs(86_400))
    };
    let result = match property {
        "KeyDataDebugFormat" => {
            qc_builder().quicktest(qc_key_data_debug_format as fn(u32, u32) -> TestResult)
        }
        "SparseSecondaryNullInsertIgnored" => {
            qc_builder().quicktest(qc_sparse_secondary_null_insert as fn(u64) -> TestResult)
        }
        "SecondaryEntryDoesNotDoubleCount" => {
            qc_builder().quicktest(qc_secondary_entry_double_count as fn(u32, u32) -> TestResult)
        }
        "SlotmapCloneFromDropsOverwrittenSlot" => {
            qc_builder().quicktest(qc_slotmap_clone_from as fn(u8, u8) -> TestResult)
        }
        _ => {
            return (
                Err(format!("Unknown property for quickcheck: {property}")),
                Metrics::default(),
            );
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = QC_COUNTER.load(Ordering::Relaxed);
    let status = match result.status {
        ResultStatus::Finished => Ok(()),
        ResultStatus::Failed { arguments } => Err(format!("({})", arguments.join(" "))),
        ResultStatus::Aborted { err } => Err(format!("quickcheck aborted: {err:?}")),
        ResultStatus::TimedOut => Err("quickcheck timed out".to_string()),
        ResultStatus::GaveUp => Err(format!(
            "quickcheck gave up after {} tests",
            result.n_tests_passed
        )),
    };
    (status, Metrics { inputs, elapsed_us })
}

// ============================================================================
// crabcheck adapter (fn-pointer API)
// ============================================================================

static CC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn cc_key_data_debug_format(args: (KdIdx, u32)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_key_data_debug_format(args.0 .0, args.1) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_sparse_secondary_null_insert(value: u64) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_sparse_secondary_null_insert_ignored(value) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_secondary_entry_double_count(args: (u32, u32)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_secondary_entry_does_not_double_count(args.0, args.1) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_slotmap_clone_from(args: (u8, u8)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_slotmap_clone_from_drops_overwritten_slot(args.0, args.1) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn run_crabcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_crabcheck_property);
    }
    CC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let cc_config = crabcheck::quickcheck::Config {
        tests: cases_budget(),
    };
    let result = match property {
        "KeyDataDebugFormat" => crabcheck::quickcheck::quickcheck_with_config(
            cc_config,
            cc_key_data_debug_format as fn((KdIdx, u32)) -> Option<bool>,
        ),
        "SparseSecondaryNullInsertIgnored" => crabcheck::quickcheck::quickcheck_with_config(
            cc_config,
            cc_sparse_secondary_null_insert as fn(u64) -> Option<bool>,
        ),
        "SecondaryEntryDoesNotDoubleCount" => crabcheck::quickcheck::quickcheck_with_config(
            cc_config,
            cc_secondary_entry_double_count as fn((u32, u32)) -> Option<bool>,
        ),
        "SlotmapCloneFromDropsOverwrittenSlot" => crabcheck::quickcheck::quickcheck_with_config(
            cc_config,
            cc_slotmap_clone_from as fn((u8, u8)) -> Option<bool>,
        ),
        _ => {
            return (
                Err(format!("Unknown property for crabcheck: {property}")),
                Metrics::default(),
            );
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = CC_COUNTER.load(Ordering::Relaxed);
    let status = match result.status {
        crabcheck_qc::ResultStatus::Finished => Ok(()),
        crabcheck_qc::ResultStatus::Failed { arguments } => {
            Err(format!("({})", arguments.join(" ")))
        }
        crabcheck_qc::ResultStatus::TimedOut => Err("crabcheck timed out".to_string()),
        crabcheck_qc::ResultStatus::GaveUp => Err(format!(
            "crabcheck gave up: passed={}, discarded={}",
            result.passed, result.discarded
        )),
        crabcheck_qc::ResultStatus::Aborted { error } => {
            Err(format!("crabcheck aborted: {error}"))
        }
    };
    (status, Metrics { inputs, elapsed_us })
}

// ============================================================================
// hegel adapter (real hegeltest 0.3.7 — panic-on-cex API)
// ============================================================================

static HG_COUNTER: AtomicU64 = AtomicU64::new(0);

fn hegel_settings() -> HegelSettings {
    HegelSettings::new()
        .test_cases(cases_budget())
        .suppress_health_check(HealthCheck::all())
}

fn hg_draw_u32(tc: &TestCase) -> u32 {
    tc.draw(hgen::integers::<u64>().min_value(0).max_value(u32::MAX as u64)) as u32
}

// Biased idx generator for property_key_data_debug_format: ~10% chance of
// returning the null sentinel u32::MAX, otherwise a uniform u32. Without this
// bias hegel virtually never hits the null path (1/2^32 uniform probability).
fn hg_draw_kd_idx(tc: &TestCase) -> u32 {
    let sel = tc.draw(hgen::integers::<u64>().min_value(0).max_value(9));
    if sel == 0 {
        u32::MAX
    } else {
        hg_draw_u32(tc)
    }
}

fn hg_draw_u64(tc: &TestCase) -> u64 {
    tc.draw(hgen::integers::<u64>().min_value(0).max_value(u64::MAX))
}

fn hg_draw_u8(tc: &TestCase) -> u8 {
    tc.draw(hgen::integers::<u64>().min_value(0).max_value(u8::MAX as u64)) as u8
}

fn run_hegel_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_hegel_property);
    }
    HG_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let settings = hegel_settings();
    let run_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match property {
        "KeyDataDebugFormat" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let idx = hg_draw_kd_idx(&tc);
                let ver = hg_draw_u32(&tc);
                let cex = format!("(idx={} version_seed={})", idx, ver);
                let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_key_data_debug_format(idx, ver)
                }));
                match out {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{}", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "SparseSecondaryNullInsertIgnored" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let value = hg_draw_u64(&tc);
                let cex = format!("(value={})", value);
                let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_sparse_secondary_null_insert_ignored(value)
                }));
                match out {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{}", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "SecondaryEntryDoesNotDoubleCount" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let a = hg_draw_u32(&tc);
                let b = hg_draw_u32(&tc);
                let cex = format!("(first_value={} second_value={})", a, b);
                let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_secondary_entry_does_not_double_count(a, b)
                }));
                match out {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{}", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "SlotmapCloneFromDropsOverwrittenSlot" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let n = hg_draw_u8(&tc);
                let r = hg_draw_u8(&tc);
                let cex = format!("(n_raw={} remove_raw={})", n, r);
                let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_slotmap_clone_from_drops_overwritten_slot(n, r)
                }));
                match out {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{}", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        _ => panic!("__unknown_property:{}", property),
    }));
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = HG_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match run_result {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "hegel panicked with non-string payload".to_string()
            };
            if let Some(rest) = msg.strip_prefix("__unknown_property:") {
                return (
                    Err(format!("Unknown property for hegel: {rest}")),
                    Metrics::default(),
                );
            }
            Err(msg
                .strip_prefix("Property test failed: ")
                .unwrap_or(&msg)
                .to_string())
        }
    };
    (status, metrics)
}

// ============================================================================
// dispatch + main
// ============================================================================

fn run(tool: &str, property: &str) -> Outcome {
    match tool {
        "etna" => run_etna_property(property),
        "proptest" => run_proptest_property(property),
        "quickcheck" => run_quickcheck_property(property),
        "crabcheck" => run_crabcheck_property(property),
        "hegel" => run_hegel_property(property),
        _ => (Err(format!("Unknown tool: {tool}")), Metrics::default()),
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn emit_json(
    tool: &str,
    property: &str,
    status: &str,
    metrics: Metrics,
    counterexample: Option<&str>,
    error: Option<&str>,
) {
    let cex = counterexample.map_or("null".to_string(), json_str);
    let err = error.map_or("null".to_string(), json_str);
    println!(
        "{{\"status\":{},\"tests\":{},\"discards\":0,\"time\":{},\"counterexample\":{},\"error\":{},\"tool\":{},\"property\":{}}}",
        json_str(status),
        metrics.inputs,
        json_str(&format!("{}us", metrics.elapsed_us)),
        cex,
        err,
        json_str(tool),
        json_str(property),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <tool> <property>", args[0]);
        eprintln!("Tools: etna | proptest | quickcheck | crabcheck | hegel");
        eprintln!(
            "Properties: KeyDataDebugFormat | SparseSecondaryNullInsertIgnored | \
             SecondaryEntryDoesNotDoubleCount | SlotmapCloneFromDropsOverwrittenSlot | All"
        );
        std::process::exit(2);
    }
    let (tool, property) = (args[1].as_str(), args[2].as_str());

    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(tool, property)));
    std::panic::set_hook(previous_hook);

    let (result, metrics) = match caught {
        Ok(outcome) => outcome,
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = payload.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "panic with non-string payload".to_string()
            };
            emit_json(tool, property, "aborted", Metrics::default(), None, Some(&msg));
            return;
        }
    };

    match result {
        Ok(()) => emit_json(tool, property, "passed", metrics, None, None),
        Err(e) => emit_json(tool, property, "failed", metrics, Some(&e), None),
    }
}
