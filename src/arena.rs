//! An append-mostly ID table whose frozen prefix is shared between programs.
//!
//! A deferred unit is analyzed from a snapshot of the program it was defined
//! in. Every table of that snapshot is a prefix of the live program's, so the
//! snapshot shares the frozen chunks by reference and only the entries added
//! after the last freeze are copied. Frozen chunks are trees of bounded leaves:
//! merging chunks shares their entries, and writes copy only the path to a
//! leaf. A snapshot keeps its definition-time entries.

use std::ops::{Index, IndexMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const LEAF_SIZE: usize = 64;

#[derive(Clone)]
enum Chunk<T> {
    Leaf(Vec<T>),
    Branch {
        left: Arc<Chunk<T>>,
        right: Arc<Chunk<T>>,
        len: usize,
    },
}

impl<T> Chunk<T> {
    fn len(&self) -> usize {
        match self {
            Self::Leaf(entries) => entries.len(),
            Self::Branch { len, .. } => *len,
        }
    }

    fn join(left: Arc<Self>, right: Arc<Self>) -> Self {
        let len = left.len() + right.len();
        Self::Branch { left, right, len }
    }

    fn from_entries(entries: Vec<T>) -> Self {
        if entries.len() <= LEAF_SIZE {
            return Self::Leaf(entries);
        }
        fn build<T>(entries: &mut std::vec::IntoIter<T>, len: usize) -> Chunk<T> {
            if len <= LEAF_SIZE {
                return Chunk::Leaf(entries.take(len).collect());
            }
            let left = Arc::new(build(entries, len / 2));
            let right = Arc::new(build(entries, len - len / 2));
            Chunk::join(left, right)
        }
        let len = entries.len();
        build(&mut entries.into_iter(), len)
    }

    /// The leaf containing `index`, and its starting offset in this chunk.
    fn leaf(&self, mut index: usize) -> (usize, &[T]) {
        let mut node = self;
        let mut start = 0;
        loop {
            match node {
                Self::Leaf(entries) => return (start, entries),
                Self::Branch { left, right, .. } => {
                    if index < left.len() {
                        node = left;
                    } else {
                        index -= left.len();
                        start += left.len();
                        node = right;
                    }
                }
            }
        }
    }
}

impl<T: Clone> Chunk<T> {
    fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        match self {
            Self::Leaf(entries) => entries.get_mut(index),
            Self::Branch { left, right, .. } => {
                if index < left.len() {
                    Arc::make_mut(left).get_mut(index)
                } else {
                    Arc::make_mut(right).get_mut(index - left.len())
                }
            }
        }
    }

    fn append_entries(chunk: Arc<Self>, entries: &mut Vec<T>) {
        match Arc::try_unwrap(chunk) {
            Ok(Self::Leaf(mut leaf)) => entries.append(&mut leaf),
            Ok(Self::Branch { left, right, .. }) => {
                Self::append_entries(left, entries);
                Self::append_entries(right, entries);
            }
            Err(chunk) => chunk.copy_entries(entries),
        }
    }

    fn copy_entries(&self, entries: &mut Vec<T>) {
        match self {
            Self::Leaf(leaf) => entries.extend_from_slice(leaf),
            Self::Branch { left, right, .. } => {
                left.copy_entries(entries);
                right.copy_entries(entries);
            }
        }
    }
}

/// A balanced slice of frozen chunks detached from an [`Arena`] for parallel
/// unfreezing into an owned per-bucket `Vec<T>`.
pub(crate) struct FrozenBucket<T>(Vec<Arc<Chunk<T>>>);

pub struct Arena<T> {
    /// Frozen entries, shared with every table snapshotted from this one.
    chunks: Vec<Arc<Chunk<T>>>,
    /// The ID of each chunk's first entry, parallel to `chunks`.
    starts: Vec<usize>,
    /// The number of frozen entries: the ID of the first tail entry.
    frozen: usize,
    /// Entries after the frozen chunks, owned by this table alone.
    tail: Vec<T>,
    /// The chunk of the last frozen entry looked up: nearby lookups are O(1).
    /// Relaxed: a stale or racing value is only a missed hint, never a wrong
    /// lookup, and on the targets we build it costs what a `Cell` does.
    hint: AtomicUsize,
    /// When non-empty, `chunks` holds only `Chunk::Leaf`s and `buckets[id >> 6]`
    /// is the chunk index holding `id & !63`, giving O(1) frozen lookups
    /// without copying entries into `tail` ([`Self::flatten_leaves`]).
    buckets: Vec<u32>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self {
            chunks: Vec::new(),
            starts: Vec::new(),
            frozen: 0,
            tail: Vec::new(),
            hint: AtomicUsize::new(0),
            buckets: Vec::new(),
        }
    }
}

impl<T> Clone for Arena<T>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            chunks: self.chunks.clone(),
            starts: self.starts.clone(),
            frozen: self.frozen,
            tail: self.tail.clone(),
            hint: AtomicUsize::new(self.hint.load(Relaxed)),
            buckets: self.buckets.clone(),
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Arena<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: PartialEq> PartialEq for Arena<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for Arena<T> {}

impl<T, U> PartialEq<Vec<U>> for Arena<T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &Vec<U>) -> bool {
        self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a == b)
    }
}

impl<T, U, const N: usize> PartialEq<[U; N]> for Arena<T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &[U; N]) -> bool {
        self.len() == N && self.iter().zip(other).all(|(a, b)| a == b)
    }
}

impl<T> From<Vec<T>> for Arena<T> {
    fn from(tail: Vec<T>) -> Self {
        Self {
            tail,
            ..Self::default()
        }
    }
}

impl<T> FromIterator<T> for Arena<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from(iter.into_iter().collect::<Vec<_>>())
    }
}

impl<T> Arena<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.frozen + self.tail.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The number of entries in frozen, shareable chunks.
    pub fn frozen(&self) -> usize {
        self.frozen
    }

    pub fn push(&mut self, value: T) {
        self.tail.push(value);
    }

    /// Release spare capacity before retaining a completed analysis. Frozen
    /// entries stay shared; no IDs or values change.
    pub(crate) fn shrink_to_fit(&mut self) {
        self.chunks.shrink_to_fit();
        self.starts.shrink_to_fit();
        self.tail.shrink_to_fit();
        self.buckets.shrink_to_fit();
    }

    /// Whether frozen lookups avoid binary-tree descents (either nothing is
    /// frozen, or [`Self::flatten_leaves`] has indexed the leaves).
    pub fn is_flat(&self) -> bool {
        self.frozen == 0 || !self.buckets.is_empty()
    }

    /// Flatten frozen `Chunk::Branch` trees into their `Chunk::Leaf` slices
    /// and build a coarse `id >> 6` directory. Entries remain in their
    /// existing leaf allocations (zero copies or moves and no peak-RSS spike),
    /// while frozen lookups become direct leaf reads instead of ~14-level tree
    /// descents (light-cljs-1095).
    pub fn flatten_leaves(&mut self) {
        if self.chunks.is_empty() || !self.buckets.is_empty() {
            return;
        }
        fn collect_leaves<T>(chunk: Arc<Chunk<T>>, out: &mut Vec<Arc<Chunk<T>>>) {
            if matches!(&*chunk, Chunk::Leaf(_)) {
                out.push(chunk);
                return;
            }
            match Arc::try_unwrap(chunk) {
                Ok(Chunk::Branch { left, right, .. }) => {
                    collect_leaves(left, out);
                    collect_leaves(right, out);
                }
                Ok(Chunk::Leaf(_)) => unreachable!(),
                Err(shared) => {
                    let Chunk::Branch { left, right, .. } = &*shared else {
                        unreachable!()
                    };
                    let left = Arc::clone(left);
                    let right = Arc::clone(right);
                    drop(shared);
                    collect_leaves(left, out);
                    collect_leaves(right, out);
                }
            }
        }
        let mut leaves = Vec::with_capacity(self.frozen.div_ceil(LEAF_SIZE) + self.chunks.len());
        for chunk in self.chunks.drain(..) {
            collect_leaves(chunk, &mut leaves);
        }
        let mut starts = Vec::with_capacity(leaves.len());
        let mut buckets = if leaves.len() <= u32::MAX as usize {
            Vec::with_capacity(self.frozen.div_ceil(LEAF_SIZE))
        } else {
            Vec::new()
        };
        let track_buckets = leaves.len() <= u32::MAX as usize;
        let mut offset = 0usize;
        for (index, leaf) in leaves.iter().enumerate() {
            let end = offset + leaf.len();
            if track_buckets {
                while (buckets.len() << 6) < end {
                    buckets.push(index as u32);
                }
            }
            starts.push(offset);
            offset = end;
        }
        debug_assert_eq!(offset, self.frozen);
        self.chunks = leaves;
        self.starts = starts;
        self.buckets = buckets;
        *self.hint.get_mut() = 0;
    }

    pub fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.tail.extend(iter);
    }

    /// Spill full `LEAF_SIZE` chunks from a large unfrozen `tail` into flat
    /// O(1)-indexed `Chunk::Leaf`s when the arena is empty or already flat,
    /// avoiding multi-hundred-megabyte `Vec` doubling reallocations and
    /// `memmove` copies on large warm cache installs.
    pub(crate) fn spill_flat_tail(&mut self) {
        const SPILL_THRESHOLD: usize = 8192;
        if self.tail.len() < SPILL_THRESHOLD {
            return;
        }
        if !self.chunks.is_empty()
            && (self.buckets.is_empty() || (self.buckets.len() << 6) != self.frozen)
        {
            return;
        }
        let full_leaves = self.tail.len() / LEAF_SIZE;
        if full_leaves == 0 || self.chunks.len() + full_leaves > u32::MAX as usize {
            return;
        }
        let old_tail = std::mem::replace(&mut self.tail, Vec::with_capacity(SPILL_THRESHOLD));
        let mut iter = old_tail.into_iter();
        self.chunks.reserve(full_leaves);
        self.starts.reserve(full_leaves);
        self.buckets.reserve(full_leaves);
        for _ in 0..full_leaves {
            let chunk_index = self.chunks.len() as u32;
            let mut leaf = Vec::with_capacity(LEAF_SIZE);
            leaf.extend(iter.by_ref().take(LEAF_SIZE));
            self.starts.push(self.frozen);
            self.chunks.push(Arc::new(Chunk::Leaf(leaf)));
            self.buckets.push(chunk_index);
            self.frozen += LEAF_SIZE;
        }
        self.tail.extend(iter);
        *self.hint.get_mut() = 0;
    }

    /// Whether the first `len` entries of both tables are the same shared
    /// chunks (including when later freezes joined them into larger branch
    /// trees), so they are equal without comparing entries.
    pub fn shares_prefix(&self, other: &Self, len: usize) -> bool {
        if len == 0 {
            return true;
        }
        if len > self.frozen || len > other.frozen {
            return false;
        }
        let chunks = self.starts.partition_point(|&start| start < len);
        if chunks == other.starts.partition_point(|&start| start < len)
            && self.starts[chunks - 1] + self.chunks[chunks - 1].len() >= len
            && self.chunks[..chunks]
                .iter()
                .zip(&other.chunks[..chunks])
                .all(|(a, b)| Arc::ptr_eq(a, b))
        {
            return true;
        }
        let mut id = 0;
        let mut max = usize::MAX;
        while id < len {
            let (Some((start, a)), Some((other_start, b))) =
                (self.subtree(id, max, len), other.subtree(id, max, len))
            else {
                return false;
            };
            if start == other_start && std::ptr::eq(a, b) {
                id = (start + a.len()).min(len);
                max = usize::MAX;
                continue;
            }
            let next_max = match (a, b) {
                (Chunk::Branch { .. }, Chunk::Branch { .. }) if a.len() != b.len() => {
                    a.len().min(b.len())
                }
                (Chunk::Branch { .. }, _) => a.len().saturating_sub(1),
                (_, Chunk::Branch { .. }) => b.len().saturating_sub(1),
                _ => return false,
            };
            if next_max == 0 {
                return false;
            }
            max = next_max;
        }
        true
    }

    /// The largest frozen subtree that starts at `id`, holds at most `max`
    /// entries and ends by `end`, or else the leaf holding `id`, with where
    /// it starts; `None` for an ID in the tail.
    fn subtree(&self, id: usize, max: usize, end: usize) -> Option<(usize, &Chunk<T>)> {
        if id >= self.frozen {
            return None;
        }
        let (chunk, _) = self.chunk(id);
        let mut start = self.starts[chunk];
        let mut node: &Chunk<T> = &self.chunks[chunk];
        loop {
            if start == id && node.len() <= max && start + node.len() <= end {
                return Some((start, node));
            }
            match node {
                Chunk::Leaf(_) => return Some((start, node)),
                Chunk::Branch { left, right, .. } => {
                    if id < start + left.len() {
                        node = left;
                    } else {
                        start += left.len();
                        node = right;
                    }
                }
            }
        }
    }

    /// The IDs below `len` whose entries differ from `before`'s, a table
    /// this one was cloned from. Subtrees the two still share are skipped
    /// without comparing their entries, at the largest size they share: only
    /// the paths a write copied, and the tail, are compared, so the cost
    /// follows the changes, not the table's size.
    pub fn changed_entries(&self, before: &Self, len: usize) -> Vec<usize>
    where
        T: PartialEq,
    {
        let len = len.min(self.len()).min(before.len());
        let mut changed = Vec::new();
        let mut id = 0;
        let mut max = usize::MAX;
        while id < len {
            if let (Some((start, old)), Some((current_start, current))) =
                (before.subtree(id, max, len), self.subtree(id, max, len))
            {
                if start == current_start && std::ptr::eq(old, current) {
                    id = (start + old.len()).min(len);
                    max = usize::MAX;
                    continue;
                }
                // Look for shared subtrees below the larger of the two.
                if matches!(old, Chunk::Branch { .. }) || matches!(current, Chunk::Branch { .. }) {
                    max = old.len().min(current.len()).saturating_sub(1);
                    continue;
                }
            }
            max = usize::MAX;
            let (start, leaf) = before.leaf(id);
            let (current_start, current) = self.leaf(id);
            if start == current_start
                && leaf.len() == current.len()
                && std::ptr::eq(leaf.as_ptr(), current.as_ptr())
            {
                id = (start + leaf.len()).min(len);
                continue;
            }
            let stop = (start + leaf.len())
                .min(current_start + current.len())
                .min(len);
            for index in id..stop {
                if leaf[index - start] != current[index - current_start] {
                    changed.push(index);
                }
            }
            id = stop;
        }
        changed
    }

    #[inline(always)]
    fn flat_chunk(&self, id: usize) -> (usize, usize) {
        let bucket = id >> 6;
        let index = self.buckets[bucket] as usize;
        let start = self.starts[index];
        let offset = id - start;
        if offset < self.chunks[index].len() {
            return (index, offset);
        }
        self.flat_chunk_slow(id, bucket, index + 1)
    }

    #[inline(never)]
    fn flat_chunk_slow(&self, id: usize, bucket: usize, start_index: usize) -> (usize, usize) {
        let end_index = self
            .buckets
            .get(bucket + 1)
            .map_or(self.chunks.len(), |&next| {
                (next as usize + 1).min(self.chunks.len())
            });
        let slice = &self.starts[start_index..end_index];
        let index = start_index + slice.partition_point(|&s| s <= id) - 1;
        (index, id - self.starts[index])
    }

    #[inline(never)]
    fn flat_leaf_slow(&self, id: usize, bucket: usize, start_index: usize) -> (usize, &[T]) {
        let (index, _) = self.flat_chunk_slow(id, bucket, start_index);
        let Chunk::Leaf(entries) = &*self.chunks[index] else {
            unreachable!("flattened arena holds only leaves")
        };
        (self.starts[index], entries)
    }

    fn chunk(&self, id: usize) -> (usize, usize) {
        if !self.buckets.is_empty() {
            return self.flat_chunk(id);
        }
        let hint = self.hint.load(Relaxed);
        if let Some(&start) = self.starts.get(hint)
            && start <= id
            && id - start < self.chunks[hint].len()
        {
            return (hint, id - start);
        }
        let chunk = self.starts.partition_point(|&start| start <= id) - 1;
        self.hint.store(chunk, Relaxed);
        (chunk, id - self.starts[chunk])
    }

    pub fn get(&self, id: usize) -> Option<&T> {
        if id >= self.frozen {
            return self.tail.get(id - self.frozen);
        }
        if !self.buckets.is_empty() {
            let bucket = id >> 6;
            let index = self.buckets[bucket] as usize;
            let start = self.starts[index];
            if let Chunk::Leaf(entries) = &*self.chunks[index] {
                let offset = id - start;
                if offset < entries.len() {
                    return Some(&entries[offset]);
                }
            }
            let (start, leaf) = self.flat_leaf_slow(id, bucket, index + 1);
            return leaf.get(id - start);
        }
        let (chunk, index) = self.chunk(id);
        let (start, leaf) = self.chunks[chunk].leaf(index);
        leaf.get(index - start)
    }

    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }

    pub fn last(&self) -> Option<&T> {
        self.len().checked_sub(1).and_then(|id| self.get(id))
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            arena: self,
            front: 0,
            back: self.len(),
            front_leaf: (0, &[]),
            back_leaf: (0, &[]),
        }
    }

    /// The entries with IDs in `range`.
    pub fn range(&self, range: std::ops::Range<usize>) -> Iter<'_, T> {
        Iter {
            arena: self,
            front: range.start.min(self.len()),
            back: range.end.min(self.len()),
            front_leaf: (0, &[]),
            back_leaf: (0, &[]),
        }
    }

    /// The entries from ID `start` on.
    pub fn tail_from(&self, start: usize) -> Iter<'_, T> {
        self.range(start..self.len())
    }

    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.iter().any(|entry| entry == value)
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.iter().cloned().collect()
    }

    // Keep tree traversal out of the inlined indexing/iterator fast paths.
    #[inline(never)]
    fn leaf(&self, id: usize) -> (usize, &[T]) {
        if id >= self.frozen {
            return (self.frozen, &self.tail);
        }
        if !self.buckets.is_empty() {
            let (chunk, _) = self.flat_chunk(id);
            let Chunk::Leaf(entries) = &*self.chunks[chunk] else {
                unreachable!("flattened arena holds only leaves")
            };
            return (self.starts[chunk], entries);
        }
        let (chunk, index) = self.chunk(id);
        let (start, leaf) = self.chunks[chunk].leaf(index);
        (self.starts[chunk] + start, leaf)
    }
}

/// Pairwise bottom-up join of existing frozen chunks into one balanced tree
/// without copying entries, preserving logarithmic lookup depth and copy-on-write
/// leaf sharing when [`Arena::freeze`] follows [`Arena::spill_flat_tail`] or
/// [`Arena::flatten_leaves`].
fn build_balanced_chunk<T>(mut nodes: Vec<Arc<Chunk<T>>>) -> Arc<Chunk<T>> {
    debug_assert!(!nodes.is_empty());
    while nodes.len() > 1 {
        let mut next = Vec::with_capacity(nodes.len().div_ceil(2));
        let mut iter = nodes.into_iter();
        while let Some(left) = iter.next() {
            if let Some(right) = iter.next() {
                next.push(Arc::new(Chunk::join(left, right)));
            } else {
                next.push(left);
            }
        }
        nodes = next;
    }
    nodes.pop().expect("non-empty")
}

impl<T: Clone> Arena<T> {
    /// Consume the arena as contiguous entries, moving unshared chunks and
    /// copying shared ones so earlier snapshots keep their contents.
    pub(crate) fn into_vec(mut self) -> Vec<T> {
        self.unfreeze();
        self.tail
    }

    /// Move the tail into a frozen chunk, so a clone shares it instead of
    /// copying it. The entries keep their IDs. A new chunk at least half as
    /// long as the one before it is merged with it into a new chunk, so the
    /// chunks stay logarithmic in the entries: a clone shares that many and
    /// a lookup searches that many. A merge joins tree roots without copying
    /// entries retained by earlier snapshots.
    pub fn freeze(&mut self) {
        if self.tail.is_empty() {
            return;
        }
        if !self.buckets.is_empty() {
            self.buckets.clear();
            if self.chunks.len() > 1 {
                let balanced = build_balanced_chunk(std::mem::take(&mut self.chunks));
                self.chunks.push(balanced);
                self.starts.clear();
                self.starts.push(0);
            }
        }
        self.starts.push(self.frozen);
        self.frozen += self.tail.len();
        self.chunks
            .push(Arc::new(Chunk::from_entries(std::mem::take(
                &mut self.tail,
            ))));
        while self.chunks.len() >= 2 {
            let last = self.chunks.len() - 1;
            if self.chunks[last].len() * 2 < self.chunks[last - 1].len() {
                break;
            }
            let newer = self.chunks.pop().expect("chunk");
            self.starts.pop();
            let older = self.chunks.pop().expect("chunk");
            let start = self.starts.pop().expect("start");
            self.starts.push(start);
            self.chunks.push(Arc::new(Chunk::join(older, newer)));
        }
        *self.hint.get_mut() = 0;
    }

    pub fn extend_from_slice(&mut self, entries: &[T]) {
        self.tail.extend_from_slice(entries);
    }

    /// Every entry mutably; the frozen chunks are copied first.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.unfreeze();
        self.tail.iter_mut()
    }

    pub fn get_mut(&mut self, id: usize) -> Option<&mut T> {
        if id >= self.frozen {
            return self.tail.get_mut(id - self.frozen);
        }
        let (chunk, index) = self.chunk(id);
        Arc::make_mut(&mut self.chunks[chunk]).get_mut(index)
    }

    #[inline(never)]
    fn frozen_index_mut(&mut self, id: usize) -> &mut T {
        let (chunk, index) = self.chunk(id);
        Arc::make_mut(&mut self.chunks[chunk])
            .get_mut(index)
            .expect("arena index")
    }

    /// Copy every frozen chunk into the tail, so no entry is shared.
    pub fn unfreeze(&mut self) {
        if self.chunks.is_empty() {
            return;
        }
        let mut entries = Vec::with_capacity(self.len());
        for chunk in self.chunks.drain(..) {
            Chunk::append_entries(chunk, &mut entries);
        }
        entries.append(&mut self.tail);
        self.starts.clear();
        self.buckets.clear();
        self.frozen = 0;
        self.tail = entries;
    }

    /// Detach all frozen chunks as balanced, order-preserving buckets targeting
    /// roughly `parts` pieces. Callers must unfreeze every bucket with
    /// [`Self::unfreeze_bucket`] and install the result with
    /// [`Self::finish_unfreeze`].
    pub(crate) fn take_frozen_buckets(&mut self, parts: usize) -> Vec<(usize, FrozenBucket<T>)> {
        if self.chunks.is_empty() {
            return Vec::new();
        }
        fn split_chunk<T>(chunk: Arc<Chunk<T>>, target: usize, out: &mut Vec<Arc<Chunk<T>>>) {
            if chunk.len() <= target || matches!(&*chunk, Chunk::Leaf(_)) {
                out.push(chunk);
                return;
            }
            match Arc::try_unwrap(chunk) {
                Ok(Chunk::Branch { left, right, .. }) => {
                    split_chunk(left, target, out);
                    split_chunk(right, target, out);
                }
                Ok(Chunk::Leaf(_)) => unreachable!(),
                Err(shared) => {
                    let Chunk::Branch { left, right, .. } = &*shared else {
                        unreachable!()
                    };
                    let left = Arc::clone(left);
                    let right = Arc::clone(right);
                    drop(shared);
                    split_chunk(left, target, out);
                    split_chunk(right, target, out);
                }
            }
        }
        let target = self.frozen.div_ceil(parts.max(1)).max(LEAF_SIZE);
        let mut pieces = Vec::new();
        for chunk in self.chunks.drain(..) {
            split_chunk(chunk, target, &mut pieces);
        }
        let mut buckets: Vec<(usize, FrozenBucket<T>)> = Vec::new();
        for piece in pieces {
            let len = piece.len();
            if let Some((cur_len, cur_bucket)) = buckets.last_mut()
                && *cur_len + len <= target
            {
                *cur_len += len;
                cur_bucket.0.push(piece);
            } else {
                buckets.push((len, FrozenBucket(vec![piece])));
            }
        }
        debug_assert_eq!(
            buckets.iter().map(|(len, _)| *len).sum::<usize>(),
            self.frozen
        );
        buckets
    }

    /// Unfreeze a bucket detached by [`Self::take_frozen_buckets`] into its own
    /// owned `Vec<T>`, moving unshared leaves and copying shared ones so source
    /// chunks can be released incrementally before concatenation.
    pub(crate) fn unfreeze_bucket(bucket: FrozenBucket<T>, expected_len: usize) -> Vec<T> {
        let mut out = Vec::with_capacity(expected_len);
        for chunk in bucket.0 {
            Chunk::append_entries(chunk, &mut out);
        }
        debug_assert_eq!(out.len(), expected_len);
        out
    }

    /// Complete an unfreeze begun by [`Self::take_frozen_buckets`] by
    /// concatenating the unfrozen bucket vectors in order ahead of any tail.
    pub(crate) fn finish_unfreeze_buckets(&mut self, buckets: Vec<Vec<T>>) {
        let mut iter = buckets.into_iter();
        let mut entries = if let Some(mut first) = iter.next() {
            let extra = self.len().saturating_sub(first.len());
            first.reserve_exact(extra);
            first
        } else {
            Vec::with_capacity(self.len())
        };
        for mut part in iter {
            entries.append(&mut part);
        }
        debug_assert_eq!(entries.len(), self.frozen);
        entries.append(&mut self.tail);
        self.starts.clear();
        self.buckets.clear();
        self.frozen = 0;
        self.tail = entries;
    }

    pub fn truncate(&mut self, len: usize) {
        if len < self.frozen {
            self.unfreeze();
        }
        self.tail.truncate(len.saturating_sub(self.frozen));
    }
}

impl<T> Index<usize> for Arena<T> {
    type Output = T;
    #[inline(always)]
    fn index(&self, id: usize) -> &T {
        if id >= self.frozen {
            return &self.tail[id - self.frozen];
        }
        if !self.buckets.is_empty() {
            let bucket = id >> 6;
            let index = self.buckets[bucket] as usize;
            let start = self.starts[index];
            if let Chunk::Leaf(entries) = &*self.chunks[index] {
                let offset = id - start;
                if offset < entries.len() {
                    return &entries[offset];
                }
            }
            let (start, leaf) = self.flat_leaf_slow(id, bucket, index + 1);
            return &leaf[id - start];
        }
        let (start, leaf) = self.leaf(id);
        &leaf[id - start]
    }
}

impl<T: Clone> IndexMut<usize> for Arena<T> {
    #[inline(always)]
    fn index_mut(&mut self, id: usize) -> &mut T {
        if id >= self.frozen {
            return &mut self.tail[id - self.frozen];
        }
        self.frozen_index_mut(id)
    }
}

impl<'a, T> IntoIterator for &'a Arena<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

pub struct Iter<'a, T> {
    arena: &'a Arena<T>,
    front: usize,
    back: usize,
    /// Leaves for sequential access without descending the tree per entry.
    front_leaf: (usize, &'a [T]),
    back_leaf: (usize, &'a [T]),
}

impl<T> Clone for Iter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            arena: self.arena,
            front: self.front,
            back: self.back,
            front_leaf: self.front_leaf,
            back_leaf: self.back_leaf,
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.back.saturating_sub(self.front) {
            self.front = self.back;
            return None;
        }
        self.front += n;
        self.next()
    }

    fn count(self) -> usize {
        self.back.saturating_sub(self.front)
    }

    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    #[inline(always)]
    fn next(&mut self) -> Option<&'a T> {
        if self.front >= self.back {
            return None;
        }
        let (start, leaf) = self.front_leaf;
        if self.front < start || self.front - start >= leaf.len() {
            self.front_leaf = self.arena.leaf(self.front);
        }
        let entry = &self.front_leaf.1[self.front - self.front_leaf.0];
        self.front += 1;
        Some(entry)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.back - self.front;
        (len, Some(len))
    }
}

impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.back.saturating_sub(self.front) {
            self.front = self.back;
            return None;
        }
        self.back -= n;
        self.next_back()
    }

    #[inline(always)]
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front >= self.back {
            return None;
        }
        self.back -= 1;
        let (start, leaf) = self.back_leaf;
        if self.back < start || self.back - start >= leaf.len() {
            self.back_leaf = self.arena.leaf(self.back);
        }
        Some(&self.back_leaf.1[self.back - self.back_leaf.0])
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

impl<'a, T: Clone> IntoIterator for &'a mut Arena<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> std::slice::IterMut<'a, T> {
        self.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::Arena;

    #[test]
    fn snapshots_do_not_copy_entries_and_writes_copy_a_bounded_leaf() {
        use std::cell::Cell;
        use std::rc::Rc;

        struct Counted(Rc<Cell<usize>>);
        impl Clone for Counted {
            fn clone(&self) -> Self {
                self.0.set(self.0.get() + 1);
                Self(self.0.clone())
            }
        }
        let copies = Rc::new(Cell::new(0));
        let mut arena = Arena::new();
        let mut versions = Vec::new();
        for _ in 0..300 {
            arena.extend((0..70).map(|_| Counted(copies.clone())));
            arena.freeze();
            versions.push(arena.clone());
        }
        assert_eq!(copies.get(), 0, "freezing and merging only share entries");
        arena[2000] = Counted(copies.clone());
        assert!(copies.get() <= super::LEAF_SIZE);
        assert_eq!(versions.last().unwrap().len(), 21000);
    }

    #[test]
    fn changed_entries_compares_only_leaves_a_write_copied() {
        let mut arena: Arena<usize> = (0..1000).collect();
        arena.freeze();
        let before = arena.clone();
        arena.extend(1000..1100);
        arena.freeze();
        arena[3] = 33;
        arena[700] = 700;
        arena[999] = 0;
        assert_eq!(arena.changed_entries(&before, 1000), [3, 999]);
        assert_eq!(arena.changed_entries(&before, 900), [3]);
        assert_eq!(
            before.changed_entries(&before.clone(), 1000),
            Vec::<usize>::new()
        );
        // A table whose entries were all copied out is compared entry by entry.
        let mut copied = arena.clone();
        copied.unfreeze();
        copied[10] = 1;
        assert_eq!(copied.changed_entries(&before, 1000), [3, 10, 999]);
    }

    #[test]
    fn changed_entries_skip_shared_subtrees_across_merges() {
        // Versions frozen in many steps, merged into trees of several
        // depths, then written: the answer is the entry-by-entry one.
        let mut arena: Arena<usize> = Arena::new();
        for step in 0..40 {
            arena.extend((0..(step * 37 % 300 + 1)).map(|i| step * 1000 + i));
            arena.freeze();
        }
        let before = arena.clone();
        let len = before.len();
        arena.extend(0..500);
        arena.freeze();
        for id in [0, 1, 63, 64, 65, len / 3, len / 2, len - 2] {
            arena[id] = usize::MAX;
        }
        arena[len / 2] = before[len / 2];
        let naive = (0..len)
            .filter(|&id| arena[id] != before[id])
            .collect::<Vec<_>>();
        assert_eq!(arena.changed_entries(&before, len), naive);
        assert_eq!(arena.changed_entries(&before, len / 3), naive[..5]);
        assert!(before.changed_entries(&before.clone(), len).is_empty());
    }

    #[test]
    fn mixed_direction_iteration_crosses_leaves_and_chunks() {
        let mut arena = Arena::new();
        for count in [900, 170, 13] {
            let start = arena.len();
            arena.extend(start..start + count);
            arena.freeze();
        }
        arena.extend(arena.len()..1200);
        let mut entries = arena.range(11..1192);
        let mut expected = 11..1192;
        while !expected.is_empty() {
            assert_eq!(entries.len(), expected.len());
            assert_eq!(entries.next().copied(), expected.next());
            assert_eq!(entries.next_back().copied(), expected.next_back());
        }
        assert_eq!(entries.next(), None);
        assert_eq!(entries.next_back(), None);
        assert_eq!(
            arena.iter().rev().copied().collect::<Vec<_>>(),
            (0..1200).rev().collect::<Vec<_>>()
        );
        let mut entries = arena.iter();
        assert_eq!(entries.nth(299), Some(&299));
        assert_eq!(entries.nth_back(299), Some(&900));
        assert_eq!(entries.clone().count(), 600);
        assert_eq!(entries.clone().last(), Some(&899));
        assert_eq!(entries.nth(usize::MAX), None);
        assert_eq!(entries.len(), 0);
    }

    #[test]
    fn frozen_versions_preserve_values_and_ids() {
        let mut arena = Arena::new();
        let mut oracle = Vec::new();
        let mut versions = Vec::new();
        for round in 0..40u32 {
            for i in 0..(round % 5 + 1) {
                arena.push(round * 10 + i);
                oracle.push(round * 10 + i);
            }
            arena.freeze();
            versions.push((arena.clone(), oracle.clone()));
        }
        assert!(arena.chunks.len() <= 10, "{} chunks", arena.chunks.len());
        for (version, expected) in &versions {
            assert_eq!(version.len(), expected.len());
            assert_eq!(version.iter().copied().collect::<Vec<_>>(), *expected);
            assert!((0..expected.len()).all(|id| version[id] == expected[id]));
            let (start, end) = (3.min(expected.len()), expected.len().min(17));
            assert_eq!(
                version.range(start..end).copied().collect::<Vec<_>>(),
                expected[start..end]
            );
            assert_eq!(version.last(), expected.last());
        }
    }

    #[test]
    fn frozen_clone_mutation_and_truncation_are_isolated() {
        let mut arena: Arena<u32> = (0..10).collect();
        arena.freeze();
        let snapshot = arena.clone();
        arena[3] = 33;
        *arena.get_mut(4).unwrap() = 44;
        for value in arena.iter_mut() {
            *value += 100;
        }
        arena.extend([7, 8]);
        arena.truncate(6);
        assert_eq!(arena.to_vec(), vec![100, 101, 102, 133, 144, 105]);
        assert_eq!(snapshot.to_vec(), (0..10).collect::<Vec<_>>());
        let mut again = snapshot.clone();
        again.truncate(4);
        again.push(99);
        assert_eq!(again.to_vec(), vec![0, 1, 2, 3, 99]);
        assert_eq!(snapshot.to_vec(), (0..10).collect::<Vec<_>>());
        assert!(snapshot.shares_prefix(&snapshot.clone(), 10));
        assert!(!again.shares_prefix(&snapshot, 4));
    }

    #[test]
    fn concurrent_frozen_reads_preserve_values() {
        let mut arena = Arena::new();
        for count in [900, 170, 13, 64, 1] {
            let start = arena.len();
            arena.extend(start..start + count);
            arena.freeze();
        }
        arena.extend(arena.len()..1200);
        let snapshot = arena.clone();
        let len = arena.len();
        let barrier = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let (arena, snapshot, barrier) = (&arena, &snapshot, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    // Strided orders cross chunks on every read, so the
                    // threads keep overwriting each other's lookup hint.
                    for round in 0..20 {
                        for i in 0..len {
                            let id = (i * 7919 + thread * 131 + round) % len;
                            assert_eq!(arena.get(id), Some(&id));
                            assert_eq!(snapshot[id], id);
                        }
                    }
                    assert!(arena.iter().copied().eq(0..len));
                    assert!(snapshot.range(11..1192).copied().eq(11..1192));
                    assert_eq!(arena.get(len), None);
                });
            }
        });
    }

    #[test]
    fn flatten_leaves_indexes_frozen_entries_without_copying() {
        use std::cell::Cell;
        use std::rc::Rc;

        #[derive(PartialEq, Eq, Debug)]
        struct Counted(usize, Rc<Cell<usize>>);
        impl Clone for Counted {
            fn clone(&self) -> Self {
                self.1.set(self.1.get() + 1);
                Self(self.0, self.1.clone())
            }
        }

        let copies = Rc::new(Cell::new(0));
        let mut arena = Arena::new();
        // Mix large chunks, sub-leaf chunks, and >64 consecutive 1-entry chunks
        // to exercise both fast-path and slow-path bucket lookups.
        let mut next = 0usize;
        for count in [900, 17, 1, 1, 64, 33, 250] {
            for _ in 0..count {
                arena.push(Counted(next, copies.clone()));
                next += 1;
            }
            arena.freeze();
        }
        for _ in 0..80 {
            arena.push(Counted(next, copies.clone()));
            next += 1;
            arena.freeze();
        }
        // Leave a non-empty unfrozen tail.
        for _ in 0..19 {
            arena.push(Counted(next, copies.clone()));
            next += 1;
        }
        let snapshot = arena.clone();
        copies.set(0);
        assert!(!arena.is_flat());
        arena.flatten_leaves();
        assert!(arena.is_flat());
        assert!(arena.frozen() > 0);
        assert_eq!(copies.get(), 0, "flatten_leaves must not copy entries");
        assert_eq!(arena.len(), next);
        for i in 0..next {
            assert_eq!(arena[i].0, i);
            assert_eq!(arena.get(i).unwrap().0, i);
        }
        assert_eq!(arena.get(next), None);
        assert_eq!(
            arena.iter().map(|entry| entry.0).collect::<Vec<_>>(),
            (0..next).collect::<Vec<_>>()
        );
        assert_eq!(
            arena.iter().rev().map(|entry| entry.0).collect::<Vec<_>>(),
            (0..next).rev().collect::<Vec<_>>()
        );
        // Mutations on a flattened arena isolate snapshots and preserve index.
        arena[42] = Counted(9999, copies.clone());
        assert_eq!(arena[42].0, 9999);
        assert_eq!(snapshot[42].0, 42);
        assert_eq!(arena.changed_entries(&snapshot, next), vec![42]);
        // Freezing again invalidates the flat directory cleanly.
        arena.freeze();
        assert!(!arena.is_flat());
        assert_eq!(arena[next - 1].0, next - 1);
    }

    #[test]
    fn parallel_frozen_buckets_preserve_order_and_isolate_snapshots() {
        let mut arena: Arena<String> = Arena::new();
        let mut next = 0usize;
        for count in [3_000, 1_500, 512, 65, 17, 1, 2_048, 300] {
            for _ in 0..count {
                arena.push(format!("v{next}"));
                next += 1;
            }
            arena.freeze();
        }
        // Leave an unfrozen tail as well.
        for _ in 0..73 {
            arena.push(format!("v{next}"));
            next += 1;
        }
        let expected: Vec<String> = (0..next).map(|i| format!("v{i}")).collect();

        // Unshared path (moves out of Leaf Vecs via Arc::try_unwrap without
        // pre-initializing a destination slice).
        let mut unshared = arena.clone();
        drop(arena);
        let buckets = unshared.take_frozen_buckets(8);
        assert!(buckets.len() >= 2);
        let parts: Vec<Vec<String>> = buckets
            .into_iter()
            .map(|(len, bucket)| Arena::unfreeze_bucket(bucket, len))
            .collect();
        unshared.finish_unfreeze_buckets(parts);
        assert_eq!(unshared.frozen(), 0);
        assert_eq!(unshared.to_vec(), expected);

        // Shared path (clones via copy_entries, leaving snapshot intact).
        let mut shared: Arena<String> = Arena::new();
        for chunk in 0..10 {
            for i in 0..500 {
                shared.push(format!("s{chunk}-{i}"));
            }
            shared.freeze();
        }
        shared.push("tail".to_owned());
        let snapshot = shared.clone();
        let buckets = shared.take_frozen_buckets(6);
        let parts: Vec<Vec<String>> = buckets
            .into_iter()
            .map(|(len, bucket)| Arena::unfreeze_bucket(bucket, len))
            .collect();
        shared.finish_unfreeze_buckets(parts);
        assert_eq!(shared.frozen(), 0);
        assert_eq!(shared.to_vec(), snapshot.to_vec());
        shared[42] = "mutated".to_owned();
        assert_eq!(snapshot[42], "s0-42");

        // Large uniquely owned arena: ensure bucket-returning unfreeze releases
        // source leaves incrementally (each entry has an Arc drop tracker so we
        // verify no extra clones are created on the uniquely owned path).
        use std::sync::Arc;
        let mut tracked: Arena<Arc<usize>> = Arena::new();
        for i in 0..16_384 {
            tracked.push(Arc::new(i));
            if (i + 1) % 2_048 == 0 {
                tracked.freeze();
            }
        }
        let buckets = tracked.take_frozen_buckets(8);
        assert!(buckets.len() >= 4);
        let parts: Vec<Vec<Arc<usize>>> = buckets
            .into_iter()
            .map(|(len, bucket)| {
                let part = Arena::unfreeze_bucket(bucket, len);
                for item in &part {
                    assert_eq!(Arc::strong_count(item), 1);
                }
                part
            })
            .collect();
        tracked.finish_unfreeze_buckets(parts);
        assert_eq!(tracked.frozen(), 0);
        assert_eq!(tracked.len(), 16_384);
        for i in 0..16_384 {
            assert_eq!(*tracked[i], i);
            assert_eq!(Arc::strong_count(&tracked[i]), 1);
        }
    }

    #[test]
    fn freeze_after_spill_keeps_logarithmic_depth() {
        use super::{Chunk, LEAF_SIZE};

        fn chunk_depth<T>(chunk: &Chunk<T>) -> usize {
            match chunk {
                Chunk::Leaf(_) => 1,
                Chunk::Branch { left, right, .. } => 1 + chunk_depth(left).max(chunk_depth(right)),
            }
        }

        let mut arena: Arena<usize> = Arena::new();
        for i in 0..32_768 {
            arena.push(i);
            if arena.tail.len() == 8_192 {
                arena.spill_flat_tail();
            }
        }
        arena.spill_flat_tail();
        assert!(arena.is_flat());
        assert_eq!(arena.frozen(), 32_768);
        assert_eq!(arena.chunks.len(), 32_768 / LEAF_SIZE);

        // Push >= LEAF_SIZE / 2 entries into tail so freeze triggers its merge
        // loop; without balancing spilled leaves first, this degenerates into
        // a linear chain of depth 513.
        for i in 32_768..32_832 {
            arena.push(i);
        }
        let snapshot_before_freeze = arena.clone();
        arena.freeze();

        assert_eq!(arena.len(), 32_832);
        assert_eq!(arena.frozen(), 32_832);
        let max_depth = arena
            .chunks
            .iter()
            .map(|c| chunk_depth(c))
            .max()
            .unwrap_or(0);
        assert!(
            max_depth <= 16,
            "expected logarithmic depth after spilling and freezing 512 leaves, got {max_depth}"
        );
        assert!(
            arena.chunks.len() <= 4,
            "expected logarithmic chunk count after freeze, got {}",
            arena.chunks.len()
        );
        for i in [0, 1, 63, 64, 8_191, 8_192, 16_384, 32_767, 32_768, 32_831] {
            assert_eq!(arena[i], i);
        }
        assert!(arena.iter().copied().eq(0..32_832));

        let snapshot_after_freeze = arena.clone();
        arena[12_345] = 999_999;
        arena[32_800] = 888_888;
        assert_eq!(snapshot_before_freeze[12_345], 12_345);
        assert_eq!(snapshot_after_freeze[12_345], 12_345);
        assert_eq!(snapshot_after_freeze[32_800], 32_800);
        assert_eq!(arena[12_345], 999_999);
        assert_eq!(arena[32_800], 888_888);
    }

    #[test]
    fn shares_prefix_survives_later_freezes_joining_chunks() {
        let mut live = Arena::new();
        let mut snapshots = Vec::new();
        for batch in 0..40 {
            for i in 0..7 {
                live.push(batch * 100 + i);
            }
            live.freeze();
            snapshots.push((live.len(), live.clone()));
        }
        for (len, snap) in &snapshots {
            assert!(
                snap.shares_prefix(&live, *len),
                "snapshot of len {len} should still share prefix after later freezes joined chunks"
            );
        }
        // Mutating an entry inside the shared prefix breaks sharing for every
        // snapshot covering that entry, while earlier prefixes still share.
        live[50] = usize::MAX;
        for (len, snap) in &snapshots {
            assert_eq!(snap.shares_prefix(&live, *len), *len <= 50, "len={len}");
        }

        // Disjoint arenas with asymmetric chunk shapes (a larger Leaf vs a
        // smaller Branch) must terminate and return false.
        let mut single_leaf = Arena::new();
        for i in 0..48 {
            single_leaf.push(i);
        }
        single_leaf.freeze();
        let mut small_branch = Arena::new();
        for batch in 0..3 {
            for i in 0..16 {
                small_branch.push(batch * 16 + i);
            }
            small_branch.freeze();
        }
        assert!(!single_leaf.shares_prefix(&small_branch, 48));
        assert!(!small_branch.shares_prefix(&single_leaf, 48));
    }
}
