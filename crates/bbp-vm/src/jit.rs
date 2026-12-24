// Emitted from crates/big-boy-pants-js/src/jit.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Page {
    pub address: u64,
    pub start: i64,
    pub size: i64,
}
unsafe impl bbp_rt::Pod for Page {}
impl Default for Page {
    fn default() -> Self {
        Self {
            address: 0u64,
            start: 0i64,
            size: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct CallPage {
    pub address: u64,
    pub function: i64,
    pub argc: i64,
    pub steps: i64,
    pub work: i64,
    pub nested: i64,
    pub reads: i64,
    pub constants: i64,
    pub dense: bool,
    pub types: crate::jit_calls_plan::TypeWork,
    pub hits: i64,
    pub misses: i64,
}
unsafe impl bbp_rt::Pod for CallPage {}
impl Default for CallPage {
    fn default() -> Self {
        Self {
            address: 0u64,
            function: 0i64,
            argc: 0i64,
            steps: 0i64,
            work: 0i64,
            nested: 0i64,
            reads: 0i64,
            constants: 0i64,
            dense: false,
            types: crate::jit_calls_plan::TypeWork::default(),
            hits: 0i64,
            misses: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Fragment {
    pub address: u64,
    pub function: i64,
    pub pc: i64,
    pub next: i64,
    pub steps: i64,
    pub work: i64,
    pub nested: i64,
    pub constants: i64,
    pub locals: i64,
    pub depth: i64,
    pub end: i64,
    pub dense: bool,
    pub types: crate::jit_calls_plan::TypeWork,
    pub hits: i64,
    pub misses: i64,
    pub alternate: i64,
}
unsafe impl bbp_rt::Pod for Fragment {}
impl Default for Fragment {
    fn default() -> Self {
        Self {
            address: 0u64,
            function: 0i64,
            pc: 0i64,
            next: 0i64,
            steps: 0i64,
            work: 0i64,
            nested: 0i64,
            constants: 0i64,
            locals: 0i64,
            depth: 0i64,
            end: 0i64,
            dense: false,
            types: crate::jit_calls_plan::TypeWork::default(),
            hits: 0i64,
            misses: 0i64,
            alternate: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct AotPropIC {
    pub value: crate::value::Value,
    pub shape: u32,
    pub aux: u32,
    pub aux2: u32,
    pub reclaim: u32,
    pub mode: u8,
    pub kind: i8,
}
unsafe impl bbp_rt::Pod for AotPropIC {}
impl Default for AotPropIC {
    fn default() -> Self {
        Self {
            value: crate::value::js_hole(),
            shape: 0u32,
            aux: 0u32,
            aux2: 0u32,
            reclaim: 0u32,
            mode: 0u8,
            kind: 0i8,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Cache {
    pub realm: i64,
    pub string_floor: i64,
    pub unlimited: bool,
    pub cached: bool,
    pub fragments_enabled: bool,
    pub sites: bbp_rt::ArenaVec<u16>,
    pub fragments: bbp_rt::ArenaVec<Fragment>,
    pub images: bbp_rt::ArenaVec<u64>,
    pub tail: bbp_rt::ArenaVec<u8>,
    pub tail_first: i64,
    pub fragment_compiled: i64,
    pub fragment_steps: i64,
    pub fragment_hits: i64,
    pub fragment_misses: i64,
    pub fragment_rejected: i64,
    pub fragment_nested: i64,
    pub calls_enabled: bool,
    pub call_spare: i64,
    pub route: bbp_rt::ArenaVec<u16>,
    pub functions: bbp_rt::ArenaVec<CallPage>,
    pub call_pages: bbp_rt::InlineVec<Page, 24>,
    pub call_keys: bbp_rt::ArenaVec<u8>,
    pub call_reused: i64,
    pub arguments: [u64; 128],
    pub call_compiled: i64,
    pub call_steps: i64,
    pub call_hits: i64,
    pub call_misses: i64,
    pub call_inlined: i64,
    pub call_reads: i64,
    pub call_rejected: i64,
    pub word_inputs: bbp_rt::InlineVec<crate::jit_plan::WordInput, 128>,
    pub integer_plans: i64,
    pub page_size: i64,
    pub arm: bool,
    pub enabled: bool,
    pub bank: bbp_rt::ArenaVec<f64>,
    pub pages: bbp_rt::InlineVec<Page, 8>,
    pub keys: bbp_rt::ArenaVec<u8>,
    pub buffer: bbp_rt::ArenaVec<u8>,
    pub verify: bool,
    pub report: bool,
    pub compiled: i64,
    pub reused: i64,
    pub iterations: i64,
    pub exits: i64,
    pub skipped: i64,
    pub reported: i64,
    pub retries: i64,
    pub aot_enabled: bool,
    pub aot_report: bool,
    pub aot_depth: i64,
    pub aot_steps_left: i64,
    pub aot_steps_used: i64,
    pub aot_status: i64,
    pub aot_exc: crate::value::Value,
    pub aot_entries: i64,
    pub aot_direct_calls: i64,
    pub aot_slow_calls: i64,
    pub aot_deopts: i64,
    pub aot_throws: i64,
    pub aot_ic_realm: i64,
    pub aot_prop_ic: bbp_rt::ArenaVec<AotPropIC>,
    pub aot_memo: crate::recursive_calls::CallMemo,
    pub aot_args: bbp_rt::ArenaVec<crate::value::Value>,
    pub aot_deopt_frames: bbp_rt::ArenaVec<crate::source_vm::AotDeoptFrame>,
    pub aot_deopt_vals: bbp_rt::ArenaVec<crate::value::Value>,
    pub aot_deopt_handlers: bbp_rt::ArenaVec<crate::source_vm::Handler>,
    pub aot_tail_frames: bbp_rt::ArenaVec<crate::source_vm::Frame>,
    pub aot_tail_locals: bbp_rt::ArenaVec<crate::value::Value>,
    pub aot_tail_operands: bbp_rt::ArenaVec<crate::value::Value>,
    pub aot_tail_handlers: bbp_rt::ArenaVec<crate::source_vm::Handler>,
    pub aot_tail_lb: i64,
    pub aot_tail_ob: i64,
    pub aot_tail_frame: i64,
    pub aot_deopt_reexec: bool,
    pub method_enabled: bool,
    pub method_report: bool,
    pub method_ready: bool,
    pub method_realm: i64,
    pub method_code_len: i64,
    pub method_shared_limit: i64,
    pub method_str_reclaims: i64,
    pub method_chunks: bbp_rt::ArenaVec<Page>,
    pub method_fallback_pages: bbp_rt::ArenaVec<Page>,
    pub method_stack: u64,
    pub method_fn_ptrs: bbp_rt::ArenaVec<u64>,
    pub method_osr_ptrs: bbp_rt::ArenaVec<u64>,
    pub method_hot: bbp_rt::ArenaVec<u16>,
    pub method_ics: bbp_rt::ArenaVec<crate::jit_method::MethodIC>,
    pub method_ic_used: i64,
    pub method_sync_valid: bool,
    pub method_sync_epoch: u32,
    pub method_sync_comp: i64,
    pub method_sync_nf: i64,
    pub method_sync_intr: i64,
    pub method_sync_consts: i64,
    pub method_sync_reclaims: i64,
    pub method_sync_pwatch: i64,
    pub method_sync_omit: i64,
    pub method_sync_minw: i64,
    pub method_sync_lex_sig: u64,
    pub method_sync_nodes_ok: bool,
    pub method_sync_vals_ok: bool,
    pub method_sync_zero_base: bool,
    pub method_ctx: crate::jit_method::MethodCtx,
    pub method_stubs: crate::jit_method::StubOffsets,
    pub method_stubs_addr: u64,
    pub method_compiled: i64,
    pub method_rejected: i64,
    pub method_entries: i64,
    pub method_yields: i64,
    pub method_deopts: i64,
    pub method_throws: i64,
    pub method_bytes: i64,
    pub method_yield_hist: [i64; 56],
    pub method_call_slow_hist: [i64; 10],
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            realm: (((-(1i64))) as i64),
            string_floor: 0i64,
            unlimited: false,
            cached: false,
            fragments_enabled: false,
            sites: bbp_rt::ArenaVec::new(),
            fragments: bbp_rt::ArenaVec::new(),
            images: bbp_rt::ArenaVec::new(),
            tail: bbp_rt::ArenaVec::new(),
            tail_first: 0i64,
            fragment_compiled: 0i64,
            fragment_steps: 0i64,
            fragment_hits: 0i64,
            fragment_misses: 0i64,
            fragment_rejected: 0i64,
            fragment_nested: 0i64,
            calls_enabled: false,
            call_spare: 0i64,
            route: bbp_rt::ArenaVec::new(),
            functions: bbp_rt::ArenaVec::new(),
            call_pages: bbp_rt::InlineVec::new(),
            call_keys: bbp_rt::ArenaVec::new(),
            call_reused: 0i64,
            arguments: [0u64; 128i64 as usize],
            call_compiled: 0i64,
            call_steps: 0i64,
            call_hits: 0i64,
            call_misses: 0i64,
            call_inlined: 0i64,
            call_reads: 0i64,
            call_rejected: 0i64,
            word_inputs: bbp_rt::InlineVec::new(),
            integer_plans: 0i64,
            page_size: 0i64,
            arm: false,
            enabled: false,
            bank: bbp_rt::ArenaVec::new(),
            pages: bbp_rt::InlineVec::new(),
            keys: bbp_rt::ArenaVec::new(),
            buffer: bbp_rt::ArenaVec::new(),
            verify: false,
            report: false,
            compiled: 0i64,
            reused: 0i64,
            iterations: 0i64,
            exits: 0i64,
            skipped: 0i64,
            reported: 0i64,
            retries: 0i64,
            aot_enabled: false,
            aot_report: false,
            aot_depth: 0i64,
            aot_steps_left: 0i64,
            aot_steps_used: 0i64,
            aot_status: 0i64,
            aot_exc: crate::value::js_undefined(),
            aot_entries: 0i64,
            aot_direct_calls: 0i64,
            aot_slow_calls: 0i64,
            aot_deopts: 0i64,
            aot_throws: 0i64,
            aot_ic_realm: (((-(1i64))) as i64),
            aot_prop_ic: bbp_rt::ArenaVec::new(),
            aot_memo: crate::recursive_calls::CallMemo { active: false, target: crate::value::js_undefined(), floor: 0i64, blocked: (((-(1i64))) as i64), rows: bbp_rt::ArenaVec::new(), },
            aot_args: bbp_rt::ArenaVec::new(),
            aot_deopt_frames: bbp_rt::ArenaVec::new(),
            aot_deopt_vals: bbp_rt::ArenaVec::new(),
            aot_deopt_handlers: bbp_rt::ArenaVec::new(),
            aot_tail_frames: bbp_rt::ArenaVec::new(),
            aot_tail_locals: bbp_rt::ArenaVec::new(),
            aot_tail_operands: bbp_rt::ArenaVec::new(),
            aot_tail_handlers: bbp_rt::ArenaVec::new(),
            aot_tail_lb: 0i64,
            aot_tail_ob: 0i64,
            aot_tail_frame: 0i64,
            aot_deopt_reexec: false,
            method_enabled: false,
            method_report: false,
            method_ready: false,
            method_realm: (((-(1i64))) as i64),
            method_code_len: 0i64,
            method_shared_limit: 0i64,
            method_str_reclaims: (((-(1i64))) as i64),
            method_chunks: bbp_rt::ArenaVec::new(),
            method_fallback_pages: bbp_rt::ArenaVec::new(),
            method_stack: 0u64,
            method_fn_ptrs: bbp_rt::ArenaVec::new(),
            method_osr_ptrs: bbp_rt::ArenaVec::new(),
            method_hot: bbp_rt::ArenaVec::new(),
            method_ics: bbp_rt::ArenaVec::new(),
            method_ic_used: 0i64,
            method_sync_valid: false,
            method_sync_epoch: 0u32,
            method_sync_comp: 0i64,
            method_sync_nf: 0i64,
            method_sync_intr: 0i64,
            method_sync_consts: 0i64,
            method_sync_reclaims: 0i64,
            method_sync_pwatch: 0i64,
            method_sync_omit: 0i64,
            method_sync_minw: 0i64,
            method_sync_lex_sig: 0u64,
            method_sync_nodes_ok: false,
            method_sync_vals_ok: false,
            method_sync_zero_base: true,
            method_ctx: crate::jit_method::MethodCtx { host_sp: 0u64, jit_sp: 0u64, jit_fp: 0u64, entry_code: 0u64, nodes_base: 0u64, values_base: 0u64, constants_base: 0u64, ic_base: 0u64, fn_table_base: 0u64, fn_table_len: 0i64, hot_base: 0u64, nodes_hdr: 0u64, nodes_stk: 0u64, nodes_bump_limit: 0i64, values_hdr: 0u64, values_stk: 0u64, values_bump_limit: 0i64, constants_len: 0i64, intrinsics_base: 0u64, intrinsics_len: 0i64, reclaims: 0u64, proto_epoch: 0u64, call_method: 0u64, global_id: 0i64, min_writable: 0i64, proto_watch_base: 0u64, proto_watch_bits: 0i64, stack_limit: 0u64, steps_left: 0i64, steps_initial: 0i64, depth: 0i64, max_depth: 0i64, status: 0i64, exc_val: 0u64, yield_op: 0i64, arg0: 0u64, arg1: 0u64, arg2: 0u64, arg3: 0u64, arg4: 0u64, arg5: 0u64, arg6: 0u64, arg7: 0u64, ret_val: 0u64, ret_val2: 0u64, yield_fn: 0u64, stub_get_named: 0u64, stub_set_named: 0u64, stub_get_global: 0u64, stub_get_elem: 0u64, stub_set_elem: 0u64, stub_call: 0u64, stub_call_method: 0u64, stub_alloc_node: 0u64, stub_alloc_clos: 0u64, stub_strict_eq: 0u64, stub_truthy: 0u64, stub_typeof: 0u64, stub_binary_slow: 0u64, str_undefined: 0u64, str_object: 0u64, str_boolean: 0u64, str_number: 0u64, str_string: 0u64, str_symbol: 0u64, str_bigint: 0u64, str_function: 0u64, direct_calls: 0i64, ic_hits: 0i64, ic_misses: 0i64, inline_allocs: 0i64, yield_count: 0i64, properties_base: 0u64, strings_base: 0u64, strings_len: 0i64, narrow_base: 0u64, lexicals_sig: 0u64, clean_indices: 0u64, stub_append: 0u64, stub_array_iter_step: 0u64, bid_array_is_array: 0u64, bid_array_push: 0u64, bid_array_pop: 0u64, bid_str_char_code_at: 0u64, bid_array_iter_next: 0u64, },
            method_stubs: crate::jit_method::StubOffsets { get_named: 0i64, set_named: 0i64, get_global: 0i64, get_elem: 0i64, set_elem: 0i64, call: 0i64, call_method: 0i64, alloc_node: 0i64, alloc_clos: 0i64, strict_eq: 0i64, truthy: 0i64, typeof_op: 0i64, binary_slow: 0i64, append: 0i64, array_iter_step: 0i64, },
            method_stubs_addr: 0u64,
            method_compiled: 0i64,
            method_rejected: 0i64,
            method_entries: 0i64,
            method_yields: 0i64,
            method_deopts: 0i64,
            method_throws: 0i64,
            method_bytes: 0i64,
            method_yield_hist: [0i64; 56i64 as usize],
            method_call_slow_hist: [0i64; 10i64 as usize],
        }
    }
}

pub const call_pages: i64 = 24i64;
pub const call_entries: i64 = 256i64;
pub const route_count: i64 = 8192i64;

pub fn open(c: &mut Cache) {
    let mut mode: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    c.aot_enabled = true;
    if crate::gs_std_os::env(b"BBP_AOT" as &[u8], &mut mode) {
        if (&(&(mode)[..])[..] == &(b"off" as &[u8])[..]) {
            c.aot_enabled = false;
        } else if (&(&(mode)[..])[..] == &(b"stats" as &[u8])[..]) {
            c.aot_report = true;
        }
    }
    c.page_size = page_size();
    c.arm = is_arm();
    let mut jit_capable: bool = (c.page_size >= 4096i64);
    let mut jit_off: bool = false;
    (mode).clear();
    if crate::gs_std_os::env(b"BBP_JIT" as &[u8], &mut mode) {
        if (&(&(mode)[..])[..] == &(b"off" as &[u8])[..]) {
            jit_off = true;
        } else {
            c.verify = (&(&(mode)[..])[..] == &(b"verify" as &[u8])[..]);
            c.report = (c.verify || (&(&(mode)[..])[..] == &(b"stats" as &[u8])[..]));
        }
    }
    c.enabled = (!(jit_off) && jit_capable);
    (mode).clear();
    let mut m_explicit_off: bool = false;
    if crate::gs_std_os::env(b"BBP_METHOD_JIT" as &[u8], &mut mode) {
        if (&(&(mode)[..])[..] == &(b"off" as &[u8])[..]) {
            m_explicit_off = true;
        } else if (&(&(mode)[..])[..] == &(b"stats" as &[u8])[..]) {
            c.method_report = true;
        }
    }
    c.method_enabled = ((jit_capable && c.arm) && !(m_explicit_off));
    (mode).clear();
    let mut calls_explicit_on: bool = false;
    let mut calls_explicit_off: bool = false;
    if crate::gs_std_os::env(b"BBP_JIT_CALLS" as &[u8], &mut mode) {
        if (&(&(mode)[..])[..] == &(b"off" as &[u8])[..]) {
            calls_explicit_off = true;
        } else if (&(&(mode)[..])[..] == &(b"on" as &[u8])[..]) {
            calls_explicit_on = true;
        }
    }
    c.calls_enabled = (((c.enabled && !(calls_explicit_off)) && (!(c.method_enabled) || calls_explicit_on)) && crate::jit_calls_emit::layout_ok());
    (mode).clear();
    let mut frag_explicit_on: bool = false;
    let mut frag_explicit_off: bool = false;
    if crate::gs_std_os::env(b"BBP_JIT_FRAGMENTS" as &[u8], &mut mode) {
        if (&(&(mode)[..])[..] == &(b"off" as &[u8])[..]) {
            frag_explicit_off = true;
        } else if (&(&(mode)[..])[..] == &(b"on" as &[u8])[..]) {
            frag_explicit_on = true;
        }
    }
    c.fragments_enabled = ((c.calls_enabled && !(frag_explicit_off)) && (!(c.method_enabled) || frag_explicit_on));
}

pub fn close(c: &mut Cache) {
    if ((c.report || c.aot_report) && ((c.aot_entries > 0i64) || (c.aot_direct_calls > 0i64))) {
        crate::gs_std_os::write_stderr(&({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"BBP AOT entries=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.aot_entries)); bbp_rt::fmt_write(&mut _out, &(b" direct=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.aot_direct_calls)); bbp_rt::fmt_write(&mut _out, &(b" slow=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.aot_slow_calls)); bbp_rt::fmt_write(&mut _out, &(b" deopts=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.aot_deopts)); bbp_rt::fmt_write(&mut _out, &(b" throws=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.aot_throws)); bbp_rt::fmt_write(&mut _out, &(b"\n" as &[u8])); _out })[..]);
    }
    if ((c.report || c.method_report) && ((c.method_compiled > 0i64) || (c.method_entries > 0i64))) {
        crate::gs_std_os::write_stderr(&({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"BBP method compiled=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_compiled)); bbp_rt::fmt_write(&mut _out, &(b" rejected=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_rejected)); bbp_rt::fmt_write(&mut _out, &(b" entries=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_entries)); bbp_rt::fmt_write(&mut _out, &(b" yields=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_yields)); bbp_rt::fmt_write(&mut _out, &(b" deopts=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_deopts)); bbp_rt::fmt_write(&mut _out, &(b" throws=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_throws)); bbp_rt::fmt_write(&mut _out, &(b" bytes=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_bytes)); bbp_rt::fmt_write(&mut _out, &(b" ics=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.method_ic_used)); bbp_rt::fmt_write(&mut _out, &(b" chunks=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(((c.method_chunks).len() as i64))); bbp_rt::fmt_write(&mut _out, &(b"\n" as &[u8])); _out })[..]);
        if (c.method_report && (c.method_yields > 0i64)) {
            let mut yline: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
            { let _out = &mut (yline); bbp_rt::fmt_write(_out, &(b"BBP method yield_ops:" as &[u8])); };
            for yi in 0i64..(56i64) {
                if (bbp_rt::idx_nobc(&(c.method_yield_hist)[..], (yi) as usize) > 0i64) {
                    { let _out = &mut (yline); bbp_rt::fmt_write(_out, &(b" " as &[u8])); bbp_rt::fmt_write(_out, &(yi)); bbp_rt::fmt_write(_out, &(b"=" as &[u8])); bbp_rt::fmt_write(_out, &(bbp_rt::idx_nobc(&(c.method_yield_hist)[..], (yi) as usize))); };
                }
            }
            { let _out = &mut (yline); bbp_rt::fmt_write(_out, &(b"\n" as &[u8])); };
            crate::gs_std_os::write_stderr(&(yline)[..]);
            let mut cs_sum: i64 = 0i64;
            for ci in 0i64..(10i64) {
                cs_sum = (cs_sum).wrapping_add(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (ci) as usize));
            }
            if (cs_sum > 0i64) {
                crate::gs_std_os::write_stderr(&({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"BBP method call_slow: non_obj=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (0i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" intr=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (1i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" builtin=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (2i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" bound=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (3i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" blacklist=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (4i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" warm=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (5i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" depth=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (6i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" steps=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (7i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" stack=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (8i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b" other=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(bbp_rt::idx_nobc(&(c.method_call_slow_hist)[..], (9i64) as usize))); bbp_rt::fmt_write(&mut _out, &(b"\n" as &[u8])); _out })[..]);
            }
        }
    }
    if (c.report && (c.fragments_enabled || (c.fragment_compiled > 0i64))) {
        crate::gs_std_os::write_stderr(&({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"BBP fragments compiled=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.fragment_compiled)); bbp_rt::fmt_write(&mut _out, &(b" hits=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.fragment_hits)); bbp_rt::fmt_write(&mut _out, &(b" steps=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.fragment_steps)); bbp_rt::fmt_write(&mut _out, &(b" nested=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.fragment_nested)); bbp_rt::fmt_write(&mut _out, &(b" misses=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.fragment_misses)); bbp_rt::fmt_write(&mut _out, &(b" rejected=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.fragment_rejected)); bbp_rt::fmt_write(&mut _out, &(b" pages=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(((c.images).len() as i64))); bbp_rt::fmt_write(&mut _out, &(b"\n" as &[u8])); _out })[..]);
    }
    if (c.report && c.calls_enabled) {
        crate::gs_std_os::write_stderr(&({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"BBP JS compiled=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_compiled)); bbp_rt::fmt_write(&mut _out, &(b" shared=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_reused)); bbp_rt::fmt_write(&mut _out, &(b" calls=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_hits)); bbp_rt::fmt_write(&mut _out, &(b" steps=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_steps)); bbp_rt::fmt_write(&mut _out, &(b" nested=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_inlined)); bbp_rt::fmt_write(&mut _out, &(b" fields=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_reads)); bbp_rt::fmt_write(&mut _out, &(b" misses=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_misses)); bbp_rt::fmt_write(&mut _out, &(b" rejected=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.call_rejected)); bbp_rt::fmt_write(&mut _out, &(b"\n" as &[u8])); _out })[..]);
    }
    report(c, true);
    discard(c);
    drop_calls(c);
    drop_method(c);
    (c.aot_prop_ic).clear();
    c.aot_ic_realm = -1i64;
    (c.aot_memo.rows).clear();
}

pub fn report(c: &mut Cache, last: bool) {
    if !(c.report) {
        return;
    }
    let mut events: i64 = ((((c.compiled).wrapping_add(c.reused)).wrapping_add(c.exits)).wrapping_add(c.skipped)).wrapping_add(c.iterations);
    if ((events == c.reported) && (!(last) || (events != 0i64))) {
        return;
    }
    c.reported = events;
    crate::gs_std_os::write_stderr(&({ let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"BBP JIT compiled=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.compiled)); bbp_rt::fmt_write(&mut _out, &(b" reused=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.reused)); bbp_rt::fmt_write(&mut _out, &(b" iterations=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.iterations)); bbp_rt::fmt_write(&mut _out, &(b" exits=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.exits)); bbp_rt::fmt_write(&mut _out, &(b" skipped=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.skipped)); bbp_rt::fmt_write(&mut _out, &(b" retries=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.retries)); bbp_rt::fmt_write(&mut _out, &(b" integer=" as &[u8])); bbp_rt::fmt_write(&mut _out, &(c.integer_plans)); bbp_rt::fmt_write(&mut _out, &(b"\n" as &[u8])); _out })[..]);
}

pub fn discard(c: &mut Cache) {
    for &page in (c.pages)[..].iter() {
        drop_page(page.address, c.page_size);
    }
    (c.pages).clear();
    (c.keys).clear();
}

pub fn drop_calls(c: &mut Cache) {
    for &page in (c.call_pages)[..].iter() {
        drop_page(page.address, c.page_size);
    }
    (c.call_pages).clear();
    (c.call_keys).clear();
    (c.functions).clear();
    (c.route).clear();
    for &address in (c.images)[..].iter() {
        drop_page(address, c.page_size);
    }
    (c.fragments).clear();
    (c.sites).clear();
    (c.images).clear();
    (c.tail).clear();
    c.tail_first = 0i64;
}

pub fn drop_method(c: &mut Cache) {
    for &ch in (c.method_chunks)[..].iter() {
        drop_page(ch.address, ch.size);
    }
    (c.method_chunks).clear();
    for &pg in (c.method_fallback_pages)[..].iter() {
        drop_page(pg.address, pg.size);
    }
    (c.method_fallback_pages).clear();
    if (c.method_stack != 0u64) {
        drop_stack(c.method_stack, 262144i64);
        c.method_stack = 0u64;
    }
    (c.method_fn_ptrs).clear();
    (c.method_osr_ptrs).clear();
    (c.method_hot).clear();
    (c.method_ics).clear();
    c.method_ic_used = 0i64;
    c.method_sync_valid = false;
    c.method_stubs_addr = 0u64;
    c.method_realm = -1i64;
    c.method_code_len = 0i64;
    c.method_str_reclaims = -1i64;
    c.method_ready = false;
    c.method_ctx = crate::jit_method::MethodCtx { host_sp: 0u64, jit_sp: 0u64, jit_fp: 0u64, entry_code: 0u64, nodes_base: 0u64, values_base: 0u64, constants_base: 0u64, ic_base: 0u64, fn_table_base: 0u64, fn_table_len: 0i64, hot_base: 0u64, nodes_hdr: 0u64, nodes_stk: 0u64, nodes_bump_limit: 0i64, values_hdr: 0u64, values_stk: 0u64, values_bump_limit: 0i64, constants_len: 0i64, intrinsics_base: 0u64, intrinsics_len: 0i64, reclaims: 0u64, proto_epoch: 0u64, call_method: 0u64, global_id: 0i64, min_writable: 0i64, proto_watch_base: 0u64, proto_watch_bits: 0i64, stack_limit: 0u64, steps_left: 0i64, steps_initial: 0i64, depth: 0i64, max_depth: 0i64, status: 0i64, exc_val: 0u64, yield_op: 0i64, arg0: 0u64, arg1: 0u64, arg2: 0u64, arg3: 0u64, arg4: 0u64, arg5: 0u64, arg6: 0u64, arg7: 0u64, ret_val: 0u64, ret_val2: 0u64, yield_fn: 0u64, stub_get_named: 0u64, stub_set_named: 0u64, stub_get_global: 0u64, stub_get_elem: 0u64, stub_set_elem: 0u64, stub_call: 0u64, stub_call_method: 0u64, stub_alloc_node: 0u64, stub_alloc_clos: 0u64, stub_strict_eq: 0u64, stub_truthy: 0u64, stub_typeof: 0u64, stub_binary_slow: 0u64, str_undefined: 0u64, str_object: 0u64, str_boolean: 0u64, str_number: 0u64, str_string: 0u64, str_symbol: 0u64, str_bigint: 0u64, str_function: 0u64, direct_calls: 0i64, ic_hits: 0i64, ic_misses: 0i64, inline_allocs: 0i64, yield_count: 0i64, properties_base: 0u64, strings_base: 0u64, strings_len: 0i64, narrow_base: 0u64, lexicals_sig: 0u64, clean_indices: 0u64, stub_append: 0u64, stub_array_iter_step: 0u64, bid_array_is_array: 0u64, bid_array_push: 0u64, bid_array_pop: 0u64, bid_str_char_code_at: 0u64, bid_array_iter_next: 0u64, };
}

pub fn evaluate(c: &mut Cache, job: &mut crate::source_vm::Job<'_>) -> crate::vm::Outcome {
    if !(c.enabled) {
        return crate::source_vm::run__ref_Job_i64(job, -1i64);
    }
    let mut loops: crate::numeric_loop::LoopCache = crate::numeric_loop::LoopCache { header: -1i64, base: -1i64, visited: false, inline_ready: false, active: false, scratch: bbp_rt::ArenaVec::new(), realm: -1i64, reclaims: 0i64, native_enabled: true, native_attempted: false, native_page: -1i64, entries: [-1i64; 64i64 as usize], };
    loop {
        if (loops.inline_ready && advance(c, &mut loops, job, 9223372036854775807i64)) {
            continue;
        }
        let mut result: crate::vm::Outcome = crate::source_vm::run_application(job, 8192i64, &mut loops, c);
        if ((result != crate::vm::Outcome::Yielded) || job.effect_pending) {
            return result;
        }
    }
}

pub fn advance(c: &mut Cache, loops: &mut crate::numeric_loop::LoopCache, job: &mut crate::source_vm::Job<'_>, spare: i64) -> bool {
    if (((!(c.enabled) || !(loops.inline_ready)) || job.heap.reclaim) || (loops.native_attempted && (loops.native_page < 0i64))) {
        return false;
    }
    if ((loops.realm != job.heap.identity) || (loops.reclaims != job.heap.reclaims)) {
        return false;
    }
    let t: &mut crate::numeric_loop::NumericTrace = &mut loops.scratch[(0i64) as usize].trace;
    if (t.calls && !(crate::numeric_calls::allow_call_loop(&*(job)))) {
        return false;
    }
    if (((t.committed < 4096i64) || (t.steps <= 0i64)) || (131072i64 < t.steps)) {
        return false;
    }
    let mut fuel: i64 = crate::source_vm::fuel(&*(job), 131072i64, 0i64);
    let mut limit: i64 = crate::gs_std_std::min__i64((fuel / t.steps), ((job.heap.limits.work).wrapping_sub(job.heap.work) / (t.steps).wrapping_add(t.extra)));
    if ((limit <= 0i64) || !(crate::source_vm::claim(job))) {
        return false;
    }
    if !(crate::numeric_loop::load_loop(t, &*(job))) {
        {
            let _ret0 = false;
            {
                job.claimed = false;
            }
            return _ret0;
        };
    }
    let mut widen: bool = ((loops.native_attempted && (((c.word_inputs).len() as i64) > 0i64)) && !(crate::jit_plan::integer_inputs(&*(t), &(c.word_inputs)[..])));
    if (!(loops.native_attempted) || widen) {
        if widen {
            c.retries = (c.retries).wrapping_add(1i64);
        }
        loops.native_attempted = true;
        loops.native_page = compile(c, &*(job.heap), &*(t), spare, widen);
        if (loops.native_page < 0i64) {
            c.skipped = (c.skipped).wrapping_add(1i64);
            loops.native_enabled = c.enabled;
            {
                let _ret1 = false;
                {
                    job.claimed = false;
                }
                return _ret1;
            };
        }
    }
    let (mut runs, mut retry) = { let _a2 = loops.native_page; invoke(c, _a2, job, t, limit) };
    c.iterations = (c.iterations).wrapping_add(runs);
    if retry {
        bbp_rt::goose_assert((runs < limit), 413);
        c.retries = (c.retries).wrapping_add(1i64);
        loops.native_page = -1i64;
        if (runs == 0i64) {
            {
                let _ret3 = false;
                {
                    job.claimed = false;
                }
                return _ret3;
            };
        }
        { let _a4 = (runs).wrapping_mul(t.steps); let _a5 = (runs).wrapping_mul(t.steps); let _a6 = (runs).wrapping_mul(t.extra); crate::numeric_calls::finish_inline(job, loops, _a4, _a5, _a6) };
        {
            let _ret7 = true;
            {
                job.claimed = false;
            }
            return _ret7;
        };
    }
    if (runs < limit) {
        c.exits = (c.exits).wrapping_add(1i64);
    }
    { let _a8 = (runs).wrapping_mul(t.steps); let _a9 = (runs).wrapping_mul(t.extra); crate::numeric_calls::finish_inline(job, loops, 131072i64, _a8, _a9) };
    {
        let _ret10 = true;
        {
            job.claimed = false;
        }
        return _ret10;
    };
}

pub fn compile(c: &mut Cache, h: &crate::source_vm::Heap, t: &crate::numeric_loop::NumericTrace, spare: i64, floating: bool) -> i64 {
    let mut body: crate::jit_plan::Body = crate::jit_plan::Body { counter: -1i64, descending: false, tables: bbp_rt::InlineVec::new(), width: 274i64, loads: bbp_rt::InlineVec::new(), saves: bbp_rt::InlineVec::new(), reloads: bbp_rt::InlineVec::new(), outputs: bbp_rt::InlineVec::new(), ops: bbp_rt::InlineVec::new(), moves: bbp_rt::InlineVec::new(), };
    (c.word_inputs).clear();
    (c.buffer).clear();
    let mut words: bool = (!(floating) && { let _a0 = if c.arm {
        12i64
    } else { 5i64 }; let _a1 = !(c.arm); crate::jit_plan::word_plan(t, _a0, &mut body, &mut c.word_inputs, _a1) });
    loop {
        if !(words) {
            body = crate::jit_plan::Body { counter: -1i64, descending: false, tables: bbp_rt::InlineVec::new(), width: 274i64, loads: bbp_rt::InlineVec::new(), saves: bbp_rt::InlineVec::new(), reloads: bbp_rt::InlineVec::new(), outputs: bbp_rt::InlineVec::new(), ops: bbp_rt::InlineVec::new(), moves: bbp_rt::InlineVec::new(), };
            (c.word_inputs).clear();
            if !({ let _a2 = if c.arm {
                21i64
            } else { 13i64 }; crate::jit_plan::plan(t, _a2, &mut body, false) }) {
                return -1i64;
            }
        }
        let mut needed: i64 = ((memory(&*(c))).wrapping_sub(((bbp_rt::bytes_of(&(c.bank)[..])).len() as i64))).wrapping_add((body.width).wrapping_mul(8i64));
        if (needed > spare) {
            discard(c);
        }
        if ((body.width).wrapping_mul(8i64) > spare) {
            trim_cache(c);
            return -1i64;
        }
        if !({ let _a3: crate::jit_plan::Body = *(&body); fill_bank(c, h, t, &_a3) }) {
            (c.bank).truncate_checked((274i64) as usize);
            return -1i64;
        }
        if (!(words) || integer_tables(&*(c))) {
            break;
        }
        words = false;
    }
    let mut ok: bool = if c.arm {
        { let _a4: crate::jit_plan::Body = *(&body); crate::jit_arm64::encode(&_a4, &mut c.buffer, words) }
    } else { { let _a5: crate::jit_plan::Body = *(&body); crate::jit_x64::encode(&_a5, &mut c.buffer, words) } };
    if ((!(ok) || (((c.buffer).len() as i64) == 0i64)) || (((c.buffer).len() as i64) > c.page_size)) {
        return -1i64;
    }
    if (memory(&*(c)) > spare) {
        discard(c);
    }
    if (memory(&*(c)) > spare) {
        trim_cache(c);
        return -1i64;
    }
    if words {
        c.integer_plans = (c.integer_plans).wrapping_add(1i64);
    }
    for (_i6, &page) in (c.pages)[..].iter().enumerate() {
        let i: i64 = _i6 as i64;
        if ((((c.buffer).len() as i64) == page.size) && (&(&(c.buffer)[..])[..] == &(&(c.keys)[(page.start) as usize..((page.start).wrapping_add(page.size)) as usize])[..])) {
            c.reused = (c.reused).wrapping_add(1i64);
            return i;
        }
    }
    if ((((c.pages).len() as i64) == 8i64) || (((memory(&*(c))).wrapping_add(c.page_size)).wrapping_add(((c.buffer).len() as i64)) > spare)) {
        discard(c);
    }
    if (((memory(&*(c))).wrapping_add(c.page_size)).wrapping_add(((c.buffer).len() as i64)) > spare) {
        trim_cache(c);
        return -1i64;
    }
    let mut address: u64 = { let _a8 = ((c.buffer).len() as i64); let _a9 = c.page_size; publish(&c.buffer[(0i64) as usize], _a8, _a9) };
    if (address == 0u64) {
        c.enabled = false;
        return -1i64;
    }
    c.compiled = (c.compiled).wrapping_add(1i64);
    { let _pv10 = Page { address: address, start: ((c.keys).len() as i64), size: ((c.buffer).len() as i64), }; (c.pages).push(_pv10) };
    (c.keys).append_slice(&(&(c.buffer)[..])[..]);
    return (((c.pages).len() as i64)).wrapping_sub(1i64);
}

pub fn memory(c: &Cache) -> i64 {
    let mut method_code_mem: i64 = 0i64;
    for &ch in (c.method_chunks)[..].iter() {
        method_code_mem = (method_code_mem).wrapping_add(ch.size);
    }
    for &pg in (c.method_fallback_pages)[..].iter() {
        method_code_mem = (method_code_mem).wrapping_add(pg.size);
    }
    let mut method_stack_mem: i64 = if (c.method_stack != 0u64) {
        262144i64
    } else { 0i64 };
    return ((((((((((((((((((c.page_size).wrapping_mul(((((c.pages).len() as i64)).wrapping_add(((c.call_pages).len() as i64))).wrapping_add(((c.images).len() as i64)))).wrapping_add(method_code_mem)).wrapping_add(method_stack_mem)).wrapping_add(((bbp_rt::bytes_of(&(c.sites)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.fragments)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.images)[..])).len() as i64))).wrapping_add(((c.tail).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.functions)[..])).len() as i64))).wrapping_add(((c.call_keys).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.route)[..])).len() as i64))).wrapping_add(((c.keys).len() as i64))).wrapping_add(((c.buffer).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.bank)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.aot_prop_ic)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.method_fn_ptrs)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.method_osr_ptrs)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.method_hot)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(c.method_ics)[..])).len() as i64));
}

pub fn trim_cache(c: &mut Cache) {
    drop_calls(c);
    if (c.method_ctx.depth == 0i64) {
        drop_method(c);
    }
    discard(c);
    (c.bank).clear();
    (c.buffer).clear();
    (c.aot_prop_ic).clear();
    c.aot_ic_realm = -1i64;
}

pub fn fill_bank(c: &mut Cache, h: &crate::source_vm::Heap, t: &crate::numeric_loop::NumericTrace, body: &crate::jit_plan::Body) -> bool {
    { let _rn0 = (body.width) as usize; let _rv1 = 0.0f64; (c.bank).resize_with_val(_rn0, _rv1) };
    c.bank[(272i64) as usize] = 1.0f64;
    c.bank[(273i64) as usize] = -0.0f64;
    for &table in (body.tables)[..].iter() {
        if (table.op == crate::numeric_loop::LoopOp::Element) {
            if (table.start > (((h.values).len() as i64)).wrapping_sub(table.count)) {
                return false;
            }
            for i in 0i64..(table.count) {
                let mut value: crate::value::Value = { let _a2 = (table.start).wrapping_add(i); crate::source_vm::slot(h, _a2) };
                if !(crate::value::is_number(value)) {
                    return false;
                }
                { let _ix3 = ((table.offset).wrapping_add(i)) as usize; let _rhs4 = crate::value::num(value); c.bank[_ix3] = _rhs4; }
            }
        } else if (table.op == crate::numeric_loop::LoopOp::ViewRead) {
            if (table.start >= ((h.nodes).len() as i64)) {
                return false;
            }
            let view: crate::source_vm::Node = *({ let _a5 = table.start; crate::source_vm::node(h, _a5) });
            if ((!(crate::buffers::typed(&view)) || crate::buffers::big_view(((view.function) as i64))) || (crate::buffers::view_count(&view) != table.count)) {
                return false;
            }
            for i in 0i64..(table.count) {
                { let _ix6 = ((table.offset).wrapping_add(i)) as usize; let _rhs7 = crate::buffers::view_number(h, &view, i); c.bank[_ix6] = _rhs7; }
            }
        } else {
            if (table.start > (((t.data).len() as i64)).wrapping_sub(table.count)) {
                return false;
            }
            for i in 0i64..(table.count) {
                let mut cell: crate::numeric_loop::LoopEntry = t.data[((table.start).wrapping_add(i)) as usize];
                if (cell.cost != 0i64) {
                    return false;
                }
                { let _ix8 = ((table.offset).wrapping_add(i)) as usize; let _rhs9 = cell.value; c.bank[_ix8] = _rhs9; }
            }
        }
    }
    return true;
}

pub fn integer_tables(c: &Cache) -> bool {
    for &n in (&(c.bank)[(274i64) as usize..])[..].iter() {
        if !(crate::jit_plan::fits_integer(n, 4294967296i64)) {
            return false;
        }
    }
    return true;
}

pub fn invoke(c: &mut Cache, page: i64, job: &mut crate::source_vm::Job<'_>, t: &mut crate::numeric_loop::NumericTrace, limit: i64) -> (i64, bool) {
    let mut bank: &mut [f64] = &mut (c.bank)[..];
    for (_i0, &n) in (t.regs)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        bank[(i) as usize] = n;
    }
    let mut result: i64 = { let _a1 = c.pages[(page) as usize].address; enter(_a1, &mut bank[(0i64) as usize], limit) };
    let mut retry: bool = (result < 0i64);
    let mut runs: i64 = if retry {
        (-1i64).wrapping_sub(result)
    } else { result };
    bbp_rt::goose_assert(((runs >= 0i64) && (runs <= limit)), 353);
    if c.verify {
        let mut bound: i64 = if retry {
            runs
        } else { limit };
        let (mut n, mut cost) = { let _a2 = (bound).wrapping_mul(t.steps); let _a3 = (bound).wrapping_mul((t.steps).wrapping_add(t.extra)); crate::numeric_loop::run_numeric_loop(t, job, _a2, _a3) };
        bbp_rt::goose_assert(((n == (runs).wrapping_mul(t.steps)) && (cost == (runs).wrapping_mul(t.extra))), 363);
        if (runs > 0i64) {
            for (_i4, &w) in (t.writes)[..].iter().enumerate() {
                let i: i64 = _i4 as i64;
                bbp_rt::goose_assert(equal_value(bank[((128i64).wrapping_add(i)) as usize], crate::value::num(job.locals[(w.slot) as usize])), 365);
            }
            for (_i5, &f) in (t.members)[..].iter().enumerate() {
                let i: i64 = _i5 as i64;
                bbp_rt::goose_assert(equal_value(bank[(((128i64).wrapping_add(((t.writes).len() as i64))).wrapping_add(i)) as usize], crate::value::num({ let _a6 = f.owner; let _a7 = f.slot; crate::source_vm::slot_value(&*(job.heap), _a6, _a7) })), 366);
            }
        }
        return (runs, retry);
    }
    if (runs == 0i64) {
        return (0i64, retry);
    }
    for (_i8, &dst) in (t.writes)[..].iter().enumerate() {
        let i: i64 = _i8 as i64;
        { let _ix9 = (dst.slot) as usize; let _rhs10 = crate::value::number(bank[((128i64).wrapping_add(i)) as usize]); job.locals[_ix9] = _rhs10; }
    }
    for (_i11, &field) in (t.members)[..].iter().enumerate() {
        let i: i64 = _i11 as i64;
        let mut value: f64 = bank[(((128i64).wrapping_add(((t.writes).len() as i64))).wrapping_add(i)) as usize];
        { let _a12 = field.owner; let _a13 = field.slot; let _a14 = crate::value::number(value); crate::source_vm::set_slot_value(job.heap, _a12, _a13, _a14) };
        { let _ix15 = (field.initial) as usize; let _rhs16 = value; t.regs[_ix15] = _rhs16; }
    }
    return (runs, retry);
}

pub fn equal_value(actual: f64, expected: f64) -> bool {
    return (((actual != actual) && (expected != expected)) || (crate::number_text::bits(actual) == crate::number_text::bits(expected)));
}

#[inline(always)]
pub fn page_size() -> i64 { bbp_rt::externs::bbp_jit_page_size() }

#[inline(always)]
pub fn is_arm() -> bool { bbp_rt::externs::bbp_jit_arm64() }

#[inline(always)]
pub fn drop_page(address: u64, capacity: i64) { bbp_rt::externs::bbp_jit_drop(address, capacity) }

#[inline(always)]
pub fn drop_stack(base: u64, size: i64) { bbp_rt::externs::bbp_jit_stack_free(base, size) }

#[inline(always)]
pub fn publish(bytes: &u8, count: i64, capacity: i64) -> u64 { bbp_rt::externs::bbp_jit_publish(bytes, count, capacity) }

#[inline(always)]
pub fn enter(address: u64, data: &mut f64, limit: i64) -> i64 { bbp_rt::externs::bbp_jit_enter(address, data, limit) }

