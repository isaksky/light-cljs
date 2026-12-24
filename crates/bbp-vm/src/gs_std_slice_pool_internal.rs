// Emitted from /Users/admin/src/goose/stdlib/slice_pool_internal.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct node {
    pub n: i64,
    pub link: i64,
    pub data: [i64; 62],
}
unsafe impl bbp_rt::Pod for node {}
impl Default for node {
    fn default() -> Self {
        Self {
            n: 0i64,
            link: 0i64,
            data: [0i64; 62],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct tree {
    pub root: i64,
    pub height: i64,
    pub chain: i64,
}
unsafe impl bbp_rt::Pod for tree {}
impl Default for tree {
    fn default() -> Self {
        Self {
            root: 0i64,
            height: 0i64,
            chain: 0i64,
        }
    }
}

#[inline(always)]
pub fn release_run(nodes: &mut bbp_rt::ArenaVec<node>, tree: &mut tree, idx: i64, cnt: i64) { bbp_rt::externs::gs_slice_pool_free(nodes, tree, idx, cnt) }

#[inline(always)]
pub fn place(nodes: &mut bbp_rt::ArenaVec<node>, tree: &mut tree, length: i64, cnt: i64) -> i64 { bbp_rt::externs::gs_slice_pool_place(nodes, tree, length, cnt) }

#[inline(always)]
pub fn trim_pages(nodes: &mut bbp_rt::ArenaVec<node>, tree: &mut tree, items: &mut [u8], elem: i64) -> bool { bbp_rt::externs::gs_slice_pool_trim(nodes, tree, items, elem) }

#[inline(always)]
pub fn regrow(nodes: &mut bbp_rt::ArenaVec<node>, tree: &mut tree, length: i64, idx: i64, old: i64, cnt: i64) -> i64 { bbp_rt::externs::gs_slice_pool_regrow(nodes, tree, length, idx, old, cnt) }

