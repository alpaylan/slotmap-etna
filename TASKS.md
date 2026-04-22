# slotmap — ETNA Tasks

Total tasks: 16

## Task Index

| Task | Variant | Framework | Property | Witness |
|------|---------|-----------|----------|---------|
| 001 | `kd_debug_null_format_226c22a_1` | proptest | `KeyDataDebugFormat` | `witness_key_data_debug_format_case_null_default` |
| 002 | `kd_debug_null_format_226c22a_1` | quickcheck | `KeyDataDebugFormat` | `witness_key_data_debug_format_case_null_default` |
| 003 | `kd_debug_null_format_226c22a_1` | crabcheck | `KeyDataDebugFormat` | `witness_key_data_debug_format_case_null_default` |
| 004 | `kd_debug_null_format_226c22a_1` | hegel | `KeyDataDebugFormat` | `witness_key_data_debug_format_case_null_default` |
| 005 | `slot_clone_from_drops_occupied_5c3fb22_1` | proptest | `SlotmapCloneFromDropsOverwrittenSlot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` |
| 006 | `slot_clone_from_drops_occupied_5c3fb22_1` | quickcheck | `SlotmapCloneFromDropsOverwrittenSlot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` |
| 007 | `slot_clone_from_drops_occupied_5c3fb22_1` | crabcheck | `SlotmapCloneFromDropsOverwrittenSlot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` |
| 008 | `slot_clone_from_drops_occupied_5c3fb22_1` | hegel | `SlotmapCloneFromDropsOverwrittenSlot` | `witness_slotmap_clone_from_drops_overwritten_slot_case_small` |
| 009 | `sparse_secondary_null_insert_guard_2d49bbd_1` | proptest | `SparseSecondaryNullInsertIgnored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` |
| 010 | `sparse_secondary_null_insert_guard_2d49bbd_1` | quickcheck | `SparseSecondaryNullInsertIgnored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` |
| 011 | `sparse_secondary_null_insert_guard_2d49bbd_1` | crabcheck | `SparseSecondaryNullInsertIgnored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` |
| 012 | `sparse_secondary_null_insert_guard_2d49bbd_1` | hegel | `SparseSecondaryNullInsertIgnored` | `witness_sparse_secondary_null_insert_ignored_case_small_value` |
| 013 | `vacant_entry_insert_no_double_count_bd32b7d_1` | proptest | `SecondaryEntryDoesNotDoubleCount` | `witness_secondary_entry_does_not_double_count_case_basic` |
| 014 | `vacant_entry_insert_no_double_count_bd32b7d_1` | quickcheck | `SecondaryEntryDoesNotDoubleCount` | `witness_secondary_entry_does_not_double_count_case_basic` |
| 015 | `vacant_entry_insert_no_double_count_bd32b7d_1` | crabcheck | `SecondaryEntryDoesNotDoubleCount` | `witness_secondary_entry_does_not_double_count_case_basic` |
| 016 | `vacant_entry_insert_no_double_count_bd32b7d_1` | hegel | `SecondaryEntryDoesNotDoubleCount` | `witness_secondary_entry_does_not_double_count_case_basic` |

## Witness Catalog

- `witness_key_data_debug_format_case_null_default` — base passes, variant fails
- `witness_key_data_debug_format_case_null_any_version_seed` — base passes, variant fails
- `witness_key_data_debug_format_case_non_null` — base passes, variant fails
- `witness_slotmap_clone_from_drops_overwritten_slot_case_small` — base passes, variant fails
- `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_first` — base passes, variant fails
- `witness_slotmap_clone_from_drops_overwritten_slot_case_remove_last` — base passes, variant fails
- `witness_sparse_secondary_null_insert_ignored_case_small_value` — base passes, variant fails
- `witness_sparse_secondary_null_insert_ignored_case_zero_value` — base passes, variant fails
- `witness_secondary_entry_does_not_double_count_case_basic` — base passes, variant fails
- `witness_secondary_entry_does_not_double_count_case_same_value` — base passes, variant fails
