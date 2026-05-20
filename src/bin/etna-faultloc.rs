use std::fmt;

use crabcheck::profiling::quickcheck;
use crabcheck::quickcheck::{Arbitrary, Mutate};
use rand::Rng;
use slotmap::etna::{
    property_key_data_debug_format, property_secondary_entry_does_not_double_count,
    property_slotmap_clone_from_drops_overwritten_slot,
    property_sparse_secondary_null_insert_ignored, PropertyResult,
};

// Mirror src/bin/etna.rs KdIdx: 1/10 chance of u32::MAX (boundary), else
// full-random u32. Critical for the KdDebugNullFormat bug which only
// triggers when idx == u32::MAX.
#[derive(Clone, Copy)]
struct KdIdx(u32);
impl fmt::Debug for KdIdx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<R: Rng> Arbitrary<R> for KdIdx {
    fn generate(rng: &mut R, _n: usize) -> Self {
        if rng.random_range(0..10) == 0 {
            KdIdx(u32::MAX)
        } else {
            KdIdx(rng.random())
        }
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

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() < 3 {
        return;
    }
    let result = match (args[1].as_str(), args[2].as_str()) {
        ("crabcheck", "KeyDataDebugFormat") => {
            quickcheck(|(KdIdx(idx), version_seed): (KdIdx, usize)| {
                to_opt(property_key_data_debug_format(idx, version_seed as u32))
            })
        }
        ("crabcheck", "SparseSecondaryNullInsertIgnored") => quickcheck(|value: usize| {
            to_opt(property_sparse_secondary_null_insert_ignored(value as u64))
        }),
        ("crabcheck", "SecondaryEntryDoesNotDoubleCount") => {
            quickcheck(|(a, b): (usize, usize)| {
                {
                    to_opt(property_secondary_entry_does_not_double_count(a as u32, b as u32))
                }
            })
        }
        ("crabcheck", "SlotmapCloneFromDropsOverwrittenSlot") => {
            quickcheck(|(a, b): (usize, usize)| {
                {
                    to_opt(property_slotmap_clone_from_drops_overwritten_slot(a as u8, b as u8))
                }
            })
        }
        (a, b) => panic!("Unknown: {a} {b}"),
    };
    println!("Result: {:?}", result);
}
