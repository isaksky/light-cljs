// Emitted from /Users/admin/src/goose/stdlib/slice_pool.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[derive(Clone, PartialEq)]
pub struct slice_pool__u8 {
    pub items: bbp_rt::ArenaVec<u8>,
    pub nodes: bbp_rt::ArenaVec<crate::gs_std_slice_pool_internal::node>,
    pub tree: crate::gs_std_slice_pool_internal::tree,
}
impl Default for slice_pool__u8 {
    fn default() -> Self {
        Self {
            items: bbp_rt::ArenaVec::new(),
            nodes: bbp_rt::ArenaVec::new(),
            tree: crate::gs_std_slice_pool_internal::tree { root: 0i64, height: 0i64, chain: 0i64, },
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct slice_pool__i64 {
    pub items: bbp_rt::ArenaVec<i64>,
    pub nodes: bbp_rt::ArenaVec<crate::gs_std_slice_pool_internal::node>,
    pub tree: crate::gs_std_slice_pool_internal::tree,
}
impl Default for slice_pool__i64 {
    fn default() -> Self {
        Self {
            items: bbp_rt::ArenaVec::new(),
            nodes: bbp_rt::ArenaVec::new(),
            tree: crate::gs_std_slice_pool_internal::tree { root: 0i64, height: 0i64, chain: 0i64, },
        }
    }
}

