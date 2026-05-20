//! Fault-localization integration tests for slotmap.

use std::fmt;

use crabcheck::quickcheck::{Arbitrary, Mutate};
use rand::Rng;
use slotmap::etna::{
    property_key_data_debug_format, property_secondary_entry_does_not_double_count,
    property_slotmap_clone_from_drops_overwritten_slot,
    property_sparse_secondary_null_insert_ignored, PropertyResult,
};

#[derive(Clone, Copy)]
struct KdIdx(u32);
impl fmt::Debug for KdIdx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}

impl<R: Rng> Arbitrary<R> for KdIdx {
    fn generate(rng: &mut R, _n: usize) -> Self {
        if rng.random_range(0..10) == 0 { KdIdx(u32::MAX) } else { KdIdx(rng.random()) }
    }
}

impl<R: Rng> Mutate<R> for KdIdx {
    fn mutate(&self, rng: &mut R, _n: usize) -> Self {
        let bit = rng.random_range(0u32..32);
        KdIdx(self.0 ^ (1u32 << bit))
    }
}

fn to_opt(r: PropertyResult) -> Option<bool> {
    match r {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn property_key_data_debug_format_test(input: (KdIdx, usize)) -> Option<bool> {
    let (KdIdx(idx), version_seed) = input;
    to_opt(property_key_data_debug_format(idx, version_seed as u32))
}

fn property_sparse_secondary_null_insert_ignored_test(value: usize) -> Option<bool> {
    to_opt(property_sparse_secondary_null_insert_ignored(value as u64))
}

fn property_secondary_entry_does_not_double_count_test(input: (usize, usize)) -> Option<bool> {
    let (a, b) = input;
    to_opt(property_secondary_entry_does_not_double_count(a as u32, b as u32))
}

fn property_slotmap_clone_from_drops_overwritten_slot_test(input: (usize, usize)) -> Option<bool> {
    let (a, b) = input;
    to_opt(property_slotmap_clone_from_drops_overwritten_slot(a as u8, b as u8))
}

fn emit_locate_json(r: &crabcheck::profiling::LocateResult) {
    use crabcheck::quickcheck::ResultStatus;
    let status = match &r.run.status {
        ResultStatus::Failed { .. } => "Failed",
        ResultStatus::Finished => "Finished",
        ResultStatus::GaveUp => "GaveUp",
        ResultStatus::TimedOut => "TimedOut",
        ResultStatus::Aborted { .. } => "Aborted",
    };
    let top = if let Some(s) = r.top() {
        serde_json::json!({
            "rank": s.rank, "file": s.region.file, "function": s.region.function,
            "start_line": s.region.start_line, "end_line": s.region.end_line,
            "ochiai": s.region.suspiciousness.ochiai, "delta": s.region.delta,
            "panic_overlap": s.panic_overlap,
            "confidence": format!("{}", s.confidence),
            "confidence_rule": s.confidence_rule,
        })
    } else { serde_json::Value::Null };
    let top_5: Vec<_> = r.suspects.iter().take(5).map(|s| serde_json::json!({
        "rank": s.rank, "file": s.region.file, "function": s.region.function,
        "start_line": s.region.start_line, "end_line": s.region.end_line,
        "confidence": format!("{}", s.confidence),
        "confidence_rule": s.confidence_rule,
        "panic_overlap": s.panic_overlap,
    })).collect();
    let diags: Vec<_> = r.diagnostics.iter().map(|d| d.tag()).collect();
    let out = serde_json::json!({
        "status": status, "passed": r.run.passed, "discarded": r.run.discarded,
        "n_panics": r.n_panics, "n_suspects": r.suspects.len(),
        "top": top, "top_5": top_5, "diagnostics": diags,
    });
    println!("@@LOCATE@@ {}", out);
}

#[test]
fn locate_key_data_debug_format() {
    let report = crabcheck::quickcheck_with_locate!(property_key_data_debug_format_test, "slotmap");
    eprintln!("{report}");
    emit_locate_json(&report);
}

#[test]
fn locate_sparse_secondary_null_insert_ignored() {
    let report = crabcheck::quickcheck_with_locate!(property_sparse_secondary_null_insert_ignored_test, "slotmap");
    eprintln!("{report}");
    emit_locate_json(&report);
}

#[test]
fn locate_secondary_entry_does_not_double_count() {
    let report = crabcheck::quickcheck_with_locate!(property_secondary_entry_does_not_double_count_test, "slotmap");
    eprintln!("{report}");
    emit_locate_json(&report);
}

#[test]
fn locate_slotmap_clone_from_drops_overwritten_slot() {
    let report = crabcheck::quickcheck_with_locate!(property_slotmap_clone_from_drops_overwritten_slot_test, "slotmap");
    eprintln!("{report}");
    emit_locate_json(&report);
}
