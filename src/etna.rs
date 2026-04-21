//! ETNA framework-neutral property functions for slotmap.
//!
//! Each `property_<name>` is a pure function over concrete, owned inputs that
//! returns `PropertyResult`. The adapters in `src/bin/etna.rs` and the witness
//! tests in `tests/etna_witnesses.rs` both call these functions — the
//! invariant is never re-implemented inside an adapter.

#![allow(missing_docs)]

use crate::{DefaultKey, KeyData, SecondaryMap, SlotMap, SparseSecondaryMap};
use std::cell::Cell;
use std::format;
use std::rc::Rc;
use std::string::String;
use std::vec::Vec;

pub enum PropertyResult {
    Pass,
    Fail(String),
    Discard,
}

/// Canonical `KeyData` Debug format invariant.
///
/// Null keys (the ones returned by `Key::null()` / `KeyData::default()`) must
/// print as the literal `"null"`. Non-null keys must print as `"{idx}v{ver}"`
/// where `ver` is the odd-normalized version actually stored inside the
/// `KeyData`. Regressed by the absence of the null-handling branch in
/// `impl Debug for KeyData` (fix commit `226c22a`).
///
/// Inputs:
///   - `idx`: raw slot index. If equal to `u32::MAX` we exercise the null path
///     by using `KeyData::default()`.
///   - `version_seed`: any `u32`; the observable stored version is
///     `(version_seed >> 32 as u32) | 1`, i.e. OR'd with 1 so that it is odd.
pub fn property_key_data_debug_format(idx: u32, version_seed: u32) -> PropertyResult {
    if idx == u32::MAX {
        let kd = KeyData::default();
        let got = format!("{:?}", kd);
        if got == "null" {
            PropertyResult::Pass
        } else {
            PropertyResult::Fail(format!("null KeyData formatted as {:?}, expected \"null\"", got))
        }
    } else {
        let as_ffi = ((version_seed as u64) << 32) | (idx as u64);
        let kd = KeyData::from_ffi(as_ffi);
        let stored_version = (version_seed | 1) as u64;
        let expected = format!("{}v{}", idx, stored_version);
        let got = format!("{:?}", kd);
        if got == expected {
            PropertyResult::Pass
        } else {
            PropertyResult::Fail(format!(
                "non-null KeyData idx={} version_seed={:#x} formatted as {:?}, expected {:?}",
                idx, version_seed, got, expected
            ))
        }
    }
}

/// Secondary maps must ignore inserts at null keys.
///
/// The fix in commit `2d49bbd` adds an early `if key.is_null() { return None; }`
/// guard to `SecondaryMap::insert` and `SparseSecondaryMap::insert`. Without
/// that guard on `SparseSecondaryMap`, the null key (idx=u32::MAX, version=1)
/// gets stored in the underlying hash map, and subsequent lookups by the null
/// key return `Some(value)` — violating the documented contract that a null
/// key is always invalid.
///
/// Uses `SparseSecondaryMap` rather than `SecondaryMap` because the latter's
/// buggy path attempts to extend a `Vec` to `u32::MAX + 1` slots, aborting the
/// process due to out-of-memory rather than returning a testable result.
pub fn property_sparse_secondary_null_insert_ignored(value: u64) -> PropertyResult {
    let null_key = DefaultKey::from(KeyData::default());
    let mut ssm: SparseSecondaryMap<DefaultKey, u64> = SparseSecondaryMap::new();
    let insert_result = ssm.insert(null_key, value);
    if insert_result.is_some() {
        return PropertyResult::Fail(format!(
            "insert(null, {}) returned {:?}, expected None",
            value, insert_result
        ));
    }
    if ssm.contains_key(null_key) {
        return PropertyResult::Fail(format!(
            "after insert(null, {}), contains_key(null) = true, expected false",
            value
        ));
    }
    if ssm.get(null_key).is_some() {
        return PropertyResult::Fail(format!(
            "after insert(null, {}), get(null) = {:?}, expected None",
            value,
            ssm.get(null_key)
        ));
    }
    if ssm.len() != 0 {
        return PropertyResult::Fail(format!(
            "after insert(null, {}), len() = {}, expected 0",
            value,
            ssm.len()
        ));
    }
    PropertyResult::Pass
}

/// `SecondaryMap::VacantEntry::insert` must not double-count elements.
///
/// Bug (pre-`bd32b7d`): the old code unconditionally incremented `num_elems`
/// and called `core::mem::forget` on the replaced slot. When a secondary map
/// slot held an outdated-version occupied entry and a new key (same idx, newer
/// version) acquired a `VacantEntry`, calling `.insert()` on the entry would
/// over-count `num_elems`, making `len()` report one more element than the map
/// actually holds.
///
/// We trigger the exact precondition (slot occupied with outdated version, new
/// entry via a same-idx-newer-version key) and check `len()`.
///
/// Inputs:
///   - `first_value`: value inserted at the first version of the key.
///   - `second_value`: value inserted via `entry(newer_key).or_insert(..)` at
///     a reconstituted key with the same idx but an incremented version.
pub fn property_secondary_entry_does_not_double_count(
    first_value: u32,
    second_value: u32,
) -> PropertyResult {
    let mut sm: SlotMap<DefaultKey, u32> = SlotMap::new();
    let k_v1 = sm.insert(first_value);

    let mut secm: SecondaryMap<DefaultKey, u32> = SecondaryMap::new();
    secm.insert(k_v1, first_value);
    if secm.len() != 1 {
        return PropertyResult::Fail(format!("after first insert, len={}, expected 1", secm.len()));
    }

    sm.remove(k_v1);
    let k_v2 = sm.insert(first_value.wrapping_add(1));
    let data_v1 = k_v1.0;
    let data_v2 = k_v2.0;
    if data_v1.as_ffi() >> 32 == data_v2.as_ffi() >> 32 {
        return PropertyResult::Discard;
    }
    if (data_v1.as_ffi() as u32) != (data_v2.as_ffi() as u32) {
        return PropertyResult::Discard;
    }

    let entry = match secm.entry(k_v2) {
        Some(e) => e,
        None => {
            return PropertyResult::Fail(format!(
                "entry({:?}) returned None, expected Some(VacantEntry) since versions differ",
                k_v2
            ))
        }
    };

    match entry {
        crate::secondary::Entry::Vacant(ve) => {
            ve.insert(second_value);
        }
        crate::secondary::Entry::Occupied(_) => {
            return PropertyResult::Fail(
                "entry at a newer-version key was Occupied, expected Vacant (outdated slot)"
                    .into(),
            );
        }
    }

    if secm.len() != 1 {
        return PropertyResult::Fail(format!(
            "after VacantEntry::insert replaced outdated slot, len={} expected 1",
            secm.len()
        ));
    }

    let mut iter_count = 0usize;
    for (k, _v) in secm.iter() {
        if k != k_v2 {
            return PropertyResult::Fail(format!(
                "iter yielded key {:?}, expected only {:?}",
                k, k_v2
            ));
        }
        iter_count += 1;
    }
    if iter_count != 1 {
        return PropertyResult::Fail(format!(
            "iter yielded {} entries, expected 1",
            iter_count
        ));
    }

    PropertyResult::Pass
}

/// `SlotMap::clone_from` must drop the existing value in every slot it
/// overwrites, including slots that become vacant.
///
/// Bug (pre-`5c3fb22`): in `Slot::clone_from`, the `(_, Vacant(&next_free))`
/// arm overwrote `self.u` with `SlotUnion { next_free }` without dropping the
/// previously-stored `ManuallyDrop<T>` when `self` was occupied. The old value
/// was leaked. We detect the leak by using `Rc<Cell<usize>>` drop counters.
///
/// Inputs:
///   - `n_raw`: number of elements to seed both maps with (clamped to [2, 16]).
///   - `remove_raw`: index into the pre-remove key list identifying the slot
///     that will become vacant in the source; clamped into `[0, n-1]`.
pub fn property_slotmap_clone_from_drops_overwritten_slot(
    n_raw: u8,
    remove_raw: u8,
) -> PropertyResult {
    let n = 2 + (n_raw % 15) as usize;
    let remove_at = (remove_raw as usize) % n;

    #[derive(Clone)]
    struct CountDrop(Rc<Cell<usize>>);
    impl Drop for CountDrop {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let counter = Rc::new(Cell::new(0usize));

    let mut sm_src: SlotMap<DefaultKey, CountDrop> = SlotMap::new();
    let mut src_keys: Vec<DefaultKey> = Vec::with_capacity(n);
    for _ in 0..n {
        src_keys.push(sm_src.insert(CountDrop(counter.clone())));
    }
    sm_src.remove(src_keys[remove_at]);

    let drops_before_seed_dst = counter.get();

    let mut sm_dst: SlotMap<DefaultKey, CountDrop> = SlotMap::new();
    for _ in 0..n {
        sm_dst.insert(CountDrop(counter.clone()));
    }

    let drops_before_clone = counter.get();

    sm_dst.clone_from(&sm_src);

    let drops_after_clone = counter.get();
    let drops_during_clone = drops_after_clone - drops_before_clone;

    // Expected: every one of the n slots in sm_dst had an Occupied CountDrop
    // before the clone. `clone_from` overwrites all of them — n-1 slots via
    // Occupied->Occupied (drops the old inner value via Clone::clone_from),
    // and exactly one slot (the `remove_at` position in sm_src) via
    // Occupied->Vacant. The fix guarantees the Occupied->Vacant case drops
    // the old value; the bug leaks it, so one fewer drop occurs.
    if drops_during_clone != n {
        return PropertyResult::Fail(format!(
            "clone_from(n={}, remove_at={}) dropped {} old values during clone_from, \
             expected exactly {} (seed_drops={}, pre_clone_drops={}, post_clone_drops={})",
            n,
            remove_at,
            drops_during_clone,
            n,
            drops_before_seed_dst,
            drops_before_clone,
            drops_after_clone,
        ));
    }

    PropertyResult::Pass
}
