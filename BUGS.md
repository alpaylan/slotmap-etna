# slotmap — Injected Bugs

Total mutations: 4

## Bug Index

| # | Name | Variant | File | Injection | Fix Commit |
|---|------|---------|------|-----------|------------|
| 1 | `kd_debug_null_format` | `kd_debug_null_format_226c22a_1` | `src/lib.rs:301` | `marauders` | `226c22a2f5a7edfd3cc9caa69247ae6ec6b4f9e7` |
| 2 | `sparse_secondary_null_insert_guard` | `sparse_secondary_null_insert_guard_2d49bbd_1` | `src/sparse_secondary.rs:273` | `marauders` | `2d49bbd4e6fdaadda1ad2a82d80b6e49d0abeb67` |
| 3 | `vacant_entry_insert_no_double_count` | `vacant_entry_insert_no_double_count_bd32b7d_1` | `src/secondary.rs:1271` | `marauders` | `bd32b7d9da06dca65ff8691be23c5c6be4e0e4a5` |
| 4 | `slot_clone_from_drops_occupied` | `slot_clone_from_drops_occupied_5c3fb22_1` | `src/basic.rs:94` | `marauders` | `5c3fb2290b3a3b5a7dea9d635fcc7a69afc78f1f` |

## Property Mapping

| Variant | Property | Witness(es) |
|---------|----------|-------------|
| `kd_debug_null_format_226c22a_1` | `property_key_data_debug_format` | `witness_key_data_debug_format_case_null_default`, `witness_key_data_debug_format_case_null_any_version_seed`, `witness_key_data_debug_format_case_non_null` |
| `sparse_secondary_null_insert_guard_2d49bbd_1` | `property_sparse_secondary_null_insert_ignored` | `witness_sparse_secondary_null_insert_ignored_case_small_value`, `witness_sparse_secondary_null_insert_ignored_case_zero_value` |
| `vacant_entry_insert_no_double_count_bd32b7d_1` | `property_secondary_entry_does_not_double_count` | `witness_secondary_entry_does_not_double_count_case_basic`, `witness_secondary_entry_does_not_double_count_case_same_value` |
| `slot_clone_from_drops_occupied_5c3fb22_1` | `property_slotmap_clone_from_drops_overwritten_slot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small`, `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_first`, `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_last` |

## Framework Coverage

| Property | proptest | quickcheck | crabcheck | hegel |
|----------|---------:|-----------:|----------:|------:|
| `property_key_data_debug_format` | ✓ | ✓ | ✓ | ✓ |
| `property_sparse_secondary_null_insert_ignored` | ✓ | ✓ | ✓ | ✓ |
| `property_secondary_entry_does_not_double_count` | ✓ | ✓ | ✓ | ✓ |
| `property_slotmap_clone_from_drops_overwritten_slot` | ✓ | ✓ | ✓ | ✓ |

## Bug Details

### 1. kd_debug_null_format

- **Variant**: `kd_debug_null_format_226c22a_1`
- **Location**: `src/lib.rs:301`
- **Property**: `property_key_data_debug_format`
- **Witness(es)**: `witness_key_data_debug_format_case_null_default`, `witness_key_data_debug_format_case_null_any_version_seed`, `witness_key_data_debug_format_case_non_null`
- **Fix commit**: `226c22a2f5a7edfd3cc9caa69247ae6ec6b4f9e7` — `Update Debug impl for KeyData to nicely format nulls. (#141)`
- **Invariant violated**: the `Debug` implementation of `KeyData` must render the null key (`KeyData::null()`, i.e. `idx == u32::MAX`) as the string `"null"`; non-null keys must render as `"{idx}v{version}"`.
- **How the mutation triggers**: the fix replaced the raw `write!(f, "{}v{}", self.idx, self.version.get())` with an `is_null()` branch that emits `"null"` for the sentinel key. The variant restores the single `write!` call, so `format!("{:?}", KeyData::null())` now yields `"4294967295v1"` (the null sentinel `(idx=u32::MAX, version=1)` formatted raw) instead of `"null"`. The property calls `format!("{:?}", kd)` and compares against the expected string based on `kd.is_null()`.

### 2. sparse_secondary_null_insert_guard

- **Variant**: `sparse_secondary_null_insert_guard_2d49bbd_1`
- **Location**: `src/sparse_secondary.rs:273`
- **Property**: `property_sparse_secondary_null_insert_ignored`
- **Witness(es)**: `witness_sparse_secondary_null_insert_ignored_case_small_value`, `witness_sparse_secondary_null_insert_ignored_case_zero_value`
- **Fix commit**: `2d49bbd4e6fdaadda1ad2a82d80b6e49d0abeb67` — `Reject insertion of null keys into secondary maps.`
- **Invariant violated**: `SparseSecondaryMap::insert(null_key, v)` must be a no-op — returning `None`, leaving `len()` at 0, and leaving `contains_key(null_key)` and `get(null_key)` both false/None.
- **How the mutation triggers**: the fix added an early `if key.is_null() { return None; }` guard at the top of `SparseSecondaryMap::insert`. The variant deletes that guard, so the null key's `KeyData { idx: u32::MAX, version: NonZeroU32::new(1) }` is stored in the backing `HashMap<u32, Slot<V>>`. The property inserts the default null key, then observes that the map grew to `len() == 1`, `contains_key` returns true, and `get` returns `Some(&value)` — each of which is a `Fail`.

### 3. vacant_entry_insert_no_double_count

- **Variant**: `vacant_entry_insert_no_double_count_bd32b7d_1`
- **Location**: `src/secondary.rs:1271`
- **Property**: `property_secondary_entry_does_not_double_count`
- **Witness(es)**: `witness_secondary_entry_does_not_double_count_case_basic`, `witness_secondary_entry_does_not_double_count_case_same_value`
- **Fix commit**: `bd32b7d9da06dca65ff8691be23c5c6be4e0e4a5` — `Fixed possible memory leak in secondary::VacantEntry::insert.`
- **Invariant violated**: after `sec.entry(k_new).or_insert(v)` on a `SecondaryMap` where the underlying slot is stale-occupied from an older key version, `sec.len()` must reflect exactly one live element (the newly inserted one), not two. The stale value's drop is owed.
- **How the mutation triggers**: the fix `match`es the replaced slot and only bumps `num_elems` if the prior slot was `Vacant`, correctly dropping any `Occupied` slot it replaces. The variant unconditionally increments `num_elems` and `core::mem::forget`s the old slot, so `len()` becomes 2 after inserting via a fresh `VacantEntry` over a stale-occupied slot. The property inserts a key, removes it without dropping the backing secondary slot (another key with the same `idx` but new `version` makes the old secondary slot stale-occupied), then inserts via `entry(...).or_insert(...)` and checks `sec.len() == 1`.

### 4. slot_clone_from_drops_occupied

- **Variant**: `slot_clone_from_drops_occupied_5c3fb22_1`
- **Location**: `src/basic.rs:94`
- **Property**: `property_slotmap_clone_from_drops_overwritten_slot`
- **Witness(es)**: `witness_slotmap_clone_from_drops_overwritten_slot_case_small`, `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_first`, `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_last`
- **Fix commit**: `5c3fb2290b3a3b5a7dea9d635fcc7a69afc78f1f` — `Fix memory leak and panic issue in clone_from. (#137)`
- **Invariant violated**: when `SlotMap::clone_from(&source)` overwrites a destination slot that was previously `Occupied`, the old `T` in that slot must be dropped exactly once. No destructors may be leaked, even when the source slot at the same position is `Vacant`.
- **How the mutation triggers**: the fix added the `(OccupiedMut, Vacant)` arm that explicitly calls `ManuallyDrop::drop(&mut self.u.value)` before writing the `next_free` union variant. The variant removes that arm, falling back to a pattern-exhaustive match that overwrites `self.u` with a fresh `SlotUnion { next_free }` while the old `ManuallyDrop<T>` still owns a live value — leaking its `Drop`. The property builds a `SlotMap<CountDrop>` with `n` elements, removes one (leaving a mix of occupied and vacant slots), clones-into a freshly-allocated `SlotMap`, drops the destination, and asserts that `drops_during_clone_from + drops_after_drop_dest == n` rather than `< n`.
