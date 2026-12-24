//! ABI 5 environment reuse, shared by the native and script-host bridges.
//! Top-level entries are installed as they are decoded. Child references
//! always name the last *completed* import, even if this import wraps the
//! FIFO. Discard the cache if decoding or snapshot verification fails.
use crate::{
    CollectionKind,
    compiler_data::{Datum, DatumKind as D},
    evaluator::{EvalError, ExecutionControl},
};
use std::collections::{HashMap, HashSet, VecDeque};

const SLOTS: usize = 64;
// A macro's metadata map and each lexical binding are shared across
// many views. Keep them separate from their (often numerous) argument
// lists so one inventory cannot evict its own rows as it is decoded.
const CHILD_SLOTS: usize = 128;
const MAP_SLOTS: usize = 128;
const DECLARATION_SLOTS: usize = 192;

/// Compiler declaration metadata outlives a lexical environment. Recognize
/// its generation key for eviction policy only. Identity is the sole cache
/// key, including across redefinition and rollback.
fn declaration(data: &Datum) -> bool {
    let D::Collection {
        kind: CollectionKind::Map,
        children,
    } = data.kind()
    else {
        return false;
    };
    children.iter().step_by(2).any(|k| matches!(k.kind(),
        D::Keyword(name) if name.namespace().is_some_and(|ns| ns.iter().copied().eq("light-cljs".encode_utf16())) &&
            name.name().iter().copied().eq("generation".encode_utf16())))
}

struct Entry {
    data: Datum,
    slot: usize,
    nodes: usize,
    depth: usize,
}

impl Entry {
    fn new(data: Datum, slot: usize) -> Self {
        let (nodes, depth) = dimensions(&data);
        Self {
            data,
            slot,
            nodes,
            depth,
        }
    }

    fn reference(
        &self,
        remaining: &mut usize,
        depth: usize,
        control: &ExecutionControl,
    ) -> Result<usize, EvalError> {
        if self.nodes > *remaining || self.depth > depth {
            control.invalidate();
            return Err(EvalError("compiler input conversion limit".into()));
        }
        *remaining -= self.nodes;
        Ok(self.slot)
    }
}

#[derive(Default)]
pub(crate) struct EnvironmentCache {
    roots: Vec<Entry>,
    children: HashMap<usize, Entry>,
    fifo: VecDeque<usize>,
    maps: VecDeque<usize>,
    declarations: VecDeque<usize>,
}

pub(crate) struct ChildImport<T> {
    pub added: Vec<(Datum, T)>,
    identities: HashSet<usize>,
}

impl<T> ChildImport<T> {
    pub fn new() -> Self {
        Self {
            added: vec![],
            identities: Default::default(),
        }
    }
    pub fn remember(&mut self, data: &Datum, descriptor: T) -> Option<usize> {
        if !matches!(data.kind(), D::Collection { .. })
            || !self.identities.insert(data.identity())
            || !immutable(data)
        {
            return None;
        }
        let index = self.added.len();
        self.added.push((data.clone(), descriptor));
        Some(index)
    }
}

impl EnvironmentCache {
    pub fn clear_children(&mut self) {
        self.children.clear();
        self.fifo.clear();
        self.maps.clear();
        self.declarations.clear();
    }
    pub fn root(
        &mut self,
        child: &Datum,
        remaining: &mut usize,
        depth: usize,
        control: &ExecutionControl,
    ) -> Result<Option<usize>, EvalError> {
        let Some(index) = self
            .roots
            .iter()
            .position(|entry| entry.data.identity() == child.identity())
        else {
            return Ok(None);
        };
        let entry = self.roots.remove(index);
        let slot = entry.reference(remaining, depth, control)?;
        self.roots.push(entry);
        Ok(Some(slot))
    }
    pub fn child(
        &self,
        data: &Datum,
        remaining: &mut usize,
        depth: usize,
        control: &ExecutionControl,
    ) -> Result<Option<usize>, EvalError> {
        self.children
            .get(&data.identity())
            .map(|entry| entry.reference(remaining, depth, control))
            .transpose()
    }
    pub fn insert_root(&mut self, data: &Datum) -> Option<usize> {
        if !matches!(data.kind(), D::Collection { .. }) || !immutable(data) {
            return None;
        }
        let slot = if self.roots.len() < SLOTS {
            self.roots.len()
        } else {
            self.roots.remove(0).slot
        };
        self.roots.push(Entry::new(data.clone(), slot));
        Some(slot)
    }
    pub fn insert_child(&mut self, data: Datum) -> usize {
        let (order, base, capacity) = if declaration(&data) {
            (
                &mut self.declarations,
                SLOTS + CHILD_SLOTS + MAP_SLOTS,
                DECLARATION_SLOTS,
            )
        } else if matches!(
            data.kind(),
            D::Collection {
                kind: CollectionKind::Map,
                ..
            }
        ) {
            (&mut self.maps, SLOTS + CHILD_SLOTS, MAP_SLOTS)
        } else {
            (&mut self.fifo, SLOTS, CHILD_SLOTS)
        };
        let slot = if order.len() < capacity {
            base + order.len()
        } else {
            let old = order.pop_front().unwrap();
            self.children.remove(&old).unwrap().slot
        };
        order.push_back(data.identity());
        self.children
            .insert(data.identity(), Entry::new(data, slot));
        slot
    }
}

fn immutable(data: &Datum) -> bool {
    data.metadata().is_none_or(|m| immutable(&m))
        && match data.kind() {
            D::CompilerLiteral { .. } => false,
            D::Collection { children, .. } => children.iter().all(immutable),
            _ => true,
        }
}
fn dimensions(data: &Datum) -> (usize, usize) {
    let mut nodes = 1;
    let mut depth = 1;
    let mut include = |child: &Datum| {
        let (n, d) = dimensions(child);
        nodes += n;
        depth = depth.max(d + 1);
    };
    if let Some(meta) = data.metadata() {
        include(&meta);
    }
    match data.kind() {
        D::Collection { children, .. } => children.iter().for_each(include),
        D::CompilerLiteral { payload, .. } => include(payload),
        _ => {}
    }
    (nodes, depth)
}
