//! Deterministic witness tests for every ETNA variant in this workload.
//!
//! Each `witness_<name>_case_<tag>` is a regular `#[test]` calling the
//! corresponding `property_<name>` from `slotmap::etna` with frozen inputs.
//! Passes on base HEAD; fails when the corresponding marauders variant is
//! activated (`M_<variant>=active`) or when the `etna/<variant>` branch is
//! checked out.

use slotmap::etna::{
    property_key_data_debug_format, property_secondary_entry_does_not_double_count,
    property_slotmap_clone_from_drops_overwritten_slot, property_sparse_secondary_null_insert_ignored,
    PropertyResult,
};

fn expect_pass(result: PropertyResult, where_: &str) {
    match result {
        PropertyResult::Pass => {}
        PropertyResult::Discard => {
            panic!("witness at {} returned Discard; inputs are not exercising the property", where_)
        }
        PropertyResult::Fail(msg) => panic!("witness at {} failed: {}", where_, msg),
    }
}

// ---- kd_debug_null_format_226c22a_1 ----

#[test]
fn witness_key_data_debug_format_case_null_default() {
    expect_pass(
        property_key_data_debug_format(u32::MAX, 0),
        "null_default",
    );
}

#[test]
fn witness_key_data_debug_format_case_null_any_version_seed() {
    // version_seed is irrelevant for the null path but we verify the property
    // still returns Pass regardless.
    expect_pass(
        property_key_data_debug_format(u32::MAX, 0xDEAD_BEEF),
        "null_any_version_seed",
    );
}

#[test]
fn witness_key_data_debug_format_case_non_null() {
    expect_pass(
        property_key_data_debug_format(7, 0x0000_0004),
        "non_null",
    );
}

// ---- sparse_secondary_null_insert_ignored_2d49bbd_1 ----

#[test]
fn witness_sparse_secondary_null_insert_ignored_case_small_value() {
    expect_pass(
        property_sparse_secondary_null_insert_ignored(42),
        "small_value",
    );
}

#[test]
fn witness_sparse_secondary_null_insert_ignored_case_zero_value() {
    expect_pass(
        property_sparse_secondary_null_insert_ignored(0),
        "zero_value",
    );
}

// ---- vacant_entry_no_double_count_bd32b7d_1 ----

#[test]
fn witness_secondary_entry_does_not_double_count_case_basic() {
    expect_pass(
        property_secondary_entry_does_not_double_count(100, 200),
        "basic",
    );
}

#[test]
fn witness_secondary_entry_does_not_double_count_case_same_value() {
    expect_pass(
        property_secondary_entry_does_not_double_count(7, 7),
        "same_value",
    );
}

// ---- clone_from_leak_5c3fb22_1 ----

#[test]
fn witness_slotmap_clone_from_drops_overwritten_slot_case_small() {
    expect_pass(
        property_slotmap_clone_from_drops_overwritten_slot(3, 1),
        "small",
    );
}

#[test]
fn witness_slotmap_clone_from_drops_overwritten_slot_case_remove_first() {
    expect_pass(
        property_slotmap_clone_from_drops_overwritten_slot(5, 0),
        "remove_first",
    );
}

#[test]
fn witness_slotmap_clone_from_drops_overwritten_slot_case_remove_last() {
    expect_pass(
        property_slotmap_clone_from_drops_overwritten_slot(5, 4),
        "remove_last",
    );
}
