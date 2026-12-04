//! Hash maps and sets: the ones in `std` if available, `hashbrown` otherwise.
#![allow(unused_imports)]

#[cfg(feature = "std")]
pub(crate) use std::collections::{hash_map, HashMap, HashSet};

#[cfg(not(feature = "std"))]
pub(crate) use hashbrown::{hash_map, HashMap, HashSet};

pub(crate) use alloc::collections::{btree_map, BTreeMap, BTreeSet, BinaryHeap, VecDeque};

/// The maps that are serialized with `bitcode`, which has no support for
/// `hashbrown`. Without `std` they are B-trees: the encoding is the same.
#[cfg(feature = "std")]
pub(crate) type SerMap<K, V> = HashMap<K, V>;
#[cfg(not(feature = "std"))]
pub(crate) type SerMap<K, V> = BTreeMap<K, V>;
