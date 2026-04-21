# slotmap — ETNA Tasks

Total tasks: 16

ETNA tasks are **mutation/property/witness triplets**. Each row below is one runnable task.

## Task Index

| Task | Variant | Framework | Property | Witness | Command |
|------|---------|-----------|----------|---------|---------|
| 001  | `kd_debug_null_format_226c22a_1` | proptest    | `property_key_data_debug_format` | `witness_key_data_debug_format_case_null_default` | `cargo run --release --bin etna -- proptest KeyDataDebugFormat` |
| 002  | `kd_debug_null_format_226c22a_1` | quickcheck  | `property_key_data_debug_format` | `witness_key_data_debug_format_case_null_default` | `cargo run --release --bin etna -- quickcheck KeyDataDebugFormat` |
| 003  | `kd_debug_null_format_226c22a_1` | crabcheck   | `property_key_data_debug_format` | `witness_key_data_debug_format_case_null_default` | `cargo run --release --bin etna -- crabcheck KeyDataDebugFormat` |
| 004  | `kd_debug_null_format_226c22a_1` | hegel       | `property_key_data_debug_format` | `witness_key_data_debug_format_case_null_default` | `cargo run --release --bin etna -- hegel KeyDataDebugFormat` |
| 005  | `sparse_secondary_null_insert_guard_2d49bbd_1` | proptest    | `property_sparse_secondary_null_insert_ignored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` | `cargo run --release --bin etna -- proptest SparseSecondaryNullInsertIgnored` |
| 006  | `sparse_secondary_null_insert_guard_2d49bbd_1` | quickcheck  | `property_sparse_secondary_null_insert_ignored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` | `cargo run --release --bin etna -- quickcheck SparseSecondaryNullInsertIgnored` |
| 007  | `sparse_secondary_null_insert_guard_2d49bbd_1` | crabcheck   | `property_sparse_secondary_null_insert_ignored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` | `cargo run --release --bin etna -- crabcheck SparseSecondaryNullInsertIgnored` |
| 008  | `sparse_secondary_null_insert_guard_2d49bbd_1` | hegel       | `property_sparse_secondary_null_insert_ignored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` | `cargo run --release --bin etna -- hegel SparseSecondaryNullInsertIgnored` |
| 009  | `vacant_entry_insert_no_double_count_bd32b7d_1` | proptest    | `property_secondary_entry_does_not_double_count` | `witness_secondary_entry_does_not_double_count_case_basic` | `cargo run --release --bin etna -- proptest SecondaryEntryDoesNotDoubleCount` |
| 010  | `vacant_entry_insert_no_double_count_bd32b7d_1` | quickcheck  | `property_secondary_entry_does_not_double_count` | `witness_secondary_entry_does_not_double_count_case_basic` | `cargo run --release --bin etna -- quickcheck SecondaryEntryDoesNotDoubleCount` |
| 011  | `vacant_entry_insert_no_double_count_bd32b7d_1` | crabcheck   | `property_secondary_entry_does_not_double_count` | `witness_secondary_entry_does_not_double_count_case_basic` | `cargo run --release --bin etna -- crabcheck SecondaryEntryDoesNotDoubleCount` |
| 012  | `vacant_entry_insert_no_double_count_bd32b7d_1` | hegel       | `property_secondary_entry_does_not_double_count` | `witness_secondary_entry_does_not_double_count_case_basic` | `cargo run --release --bin etna -- hegel SecondaryEntryDoesNotDoubleCount` |
| 013  | `slot_clone_from_drops_occupied_5c3fb22_1` | proptest    | `property_slotmap_clone_from_drops_overwritten_slot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` | `cargo run --release --bin etna -- proptest SlotmapCloneFromDropsOverwrittenSlot` |
| 014  | `slot_clone_from_drops_occupied_5c3fb22_1` | quickcheck  | `property_slotmap_clone_from_drops_overwritten_slot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` | `cargo run --release --bin etna -- quickcheck SlotmapCloneFromDropsOverwrittenSlot` |
| 015  | `slot_clone_from_drops_occupied_5c3fb22_1` | crabcheck   | `property_slotmap_clone_from_drops_overwritten_slot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` | `cargo run --release --bin etna -- crabcheck SlotmapCloneFromDropsOverwrittenSlot` |
| 016  | `slot_clone_from_drops_occupied_5c3fb22_1` | hegel       | `property_slotmap_clone_from_drops_overwritten_slot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` | `cargo run --release --bin etna -- hegel SlotmapCloneFromDropsOverwrittenSlot` |

## Witness catalog

Each witness is a deterministic concrete test. Base build: passes. Variant-active build: fails.

- `witness_key_data_debug_format_case_null_default` — `idx=u32::MAX, version_seed=0` → pre-226c22a renders `KeyData::null()` as `"4294967295v1"` instead of `"null"`.
- `witness_key_data_debug_format_case_null_any_version_seed` — `idx=u32::MAX, version_seed=0xDEADBEEF` → pre-226c22a still renders the null key as its raw `{idx}v{version}` form; seed is irrelevant because the null path is gated on `is_null()`.
- `witness_key_data_debug_format_case_non_null` — `idx=7, version_seed=0x00000004` → base renders `"7v5"` (the seed bumped to odd via `from_ffi`); variant still renders `"7v5"`, so the non-null case must always pass and serves as a regression guard against a formatter that breaks the non-null path.
- `witness_sparse_secondary_null_insert_ignored_case_small_value` — `value=42` → pre-2d49bbd lets `insert(null_key, 42)` land in the backing hash map, so `len()==1`, `contains_key(null_key)==true`, `get(null_key)==Some(&42)`.
- `witness_sparse_secondary_null_insert_ignored_case_zero_value` — `value=0` → same failure mode with a zero value: `get(null_key)==Some(&0)` even though the fixed version must ignore null-key inserts.
- `witness_secondary_entry_does_not_double_count_case_basic` — `first_value=100, second_value=200` → pre-bd32b7d the vacant-entry insert over a stale-occupied slot increments `num_elems` without dropping the old value, so `sec.len()==2` instead of `1`.
- `witness_secondary_entry_does_not_double_count_case_same_value` — `first_value=7, second_value=7` → same over-count regardless of the value being reused; `sec.len()==2` instead of `1`.
- `witness_slotmap_clone_from_drops_overwritten_slot_case_small` — `n=3, remove=1` → pre-5c3fb22 the `(Occupied, Vacant)` arm is missing, so cloning into an already-populated `SlotMap` leaks one `CountDrop`; `observed_drops < n` after dropping the destination.
- `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_first` — `n=5, remove=0` → leaks the `CountDrop` at index 0 (slot 0 becomes `Vacant` in source, `Occupied` in dest).
- `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_last` — `n=5, remove=4` → same leak targeting the last occupied slot (index 4).
