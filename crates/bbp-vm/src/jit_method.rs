// Emitted from crates/big-boy-pants-js/src/jit_method.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct MethodIC {
    pub val: u64,
    pub shape: u32,
    pub aux: u32,
    pub aux2: u32,
    pub reclaim: u32,
    pub mode: u8,
    pub kind: i8,
    pub parent: u8,
    pub pad0: u8,
    pub pad1: u32,
}
unsafe impl bbp_rt::Pod for MethodIC {}
impl Default for MethodIC {
    fn default() -> Self {
        Self {
            val: 0u64,
            shape: 0u32,
            aux: 0u32,
            aux2: 0u32,
            reclaim: 0u32,
            mode: 0u8,
            kind: 0i8,
            parent: 0u8,
            pad0: 0u8,
            pad1: 0u32,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct MethodCtx {
    pub host_sp: u64,
    pub jit_sp: u64,
    pub jit_fp: u64,
    pub entry_code: u64,
    pub nodes_base: u64,
    pub values_base: u64,
    pub constants_base: u64,
    pub ic_base: u64,
    pub fn_table_base: u64,
    pub fn_table_len: i64,
    pub hot_base: u64,
    pub nodes_hdr: u64,
    pub nodes_stk: u64,
    pub nodes_bump_limit: i64,
    pub values_hdr: u64,
    pub values_stk: u64,
    pub values_bump_limit: i64,
    pub constants_len: i64,
    pub intrinsics_base: u64,
    pub intrinsics_len: i64,
    pub reclaims: u64,
    pub proto_epoch: u64,
    pub call_method: u64,
    pub global_id: i64,
    pub min_writable: i64,
    pub proto_watch_base: u64,
    pub proto_watch_bits: i64,
    pub stack_limit: u64,
    pub steps_left: i64,
    pub steps_initial: i64,
    pub depth: i64,
    pub max_depth: i64,
    pub status: i64,
    pub exc_val: u64,
    pub yield_op: i64,
    pub arg0: u64,
    pub arg1: u64,
    pub arg2: u64,
    pub arg3: u64,
    pub arg4: u64,
    pub arg5: u64,
    pub arg6: u64,
    pub arg7: u64,
    pub ret_val: u64,
    pub ret_val2: u64,
    pub yield_fn: u64,
    pub stub_get_named: u64,
    pub stub_set_named: u64,
    pub stub_get_global: u64,
    pub stub_get_elem: u64,
    pub stub_set_elem: u64,
    pub stub_call: u64,
    pub stub_call_method: u64,
    pub stub_alloc_node: u64,
    pub stub_alloc_clos: u64,
    pub stub_strict_eq: u64,
    pub stub_truthy: u64,
    pub stub_typeof: u64,
    pub stub_binary_slow: u64,
    pub str_undefined: u64,
    pub str_object: u64,
    pub str_boolean: u64,
    pub str_number: u64,
    pub str_string: u64,
    pub str_symbol: u64,
    pub str_bigint: u64,
    pub str_function: u64,
    pub direct_calls: i64,
    pub ic_hits: i64,
    pub ic_misses: i64,
    pub inline_allocs: i64,
    pub yield_count: i64,
    pub properties_base: u64,
    pub strings_base: u64,
    pub strings_len: i64,
    pub narrow_base: u64,
    pub lexicals_sig: u64,
    pub clean_indices: u64,
    pub stub_append: u64,
    pub stub_array_iter_step: u64,
    pub bid_array_is_array: u64,
    pub bid_array_push: u64,
    pub bid_array_pop: u64,
    pub bid_str_char_code_at: u64,
    pub bid_array_iter_next: u64,
    pub direct_binary: u64,
    pub direct_set_named: u64,
    pub direct_set_elem: u64,
    pub direct_define_named: u64,
    pub direct_construct: u64,
    pub direct_make_args: u64,
    pub direct_in: u64,
    pub direct_get_iter: u64,
    pub cell_min_writable: i64,
    pub bid_fn_apply: u64,
}
unsafe impl bbp_rt::Pod for MethodCtx {}
impl Default for MethodCtx {
    fn default() -> Self {
        Self {
            host_sp: 0u64,
            jit_sp: 0u64,
            jit_fp: 0u64,
            entry_code: 0u64,
            nodes_base: 0u64,
            values_base: 0u64,
            constants_base: 0u64,
            ic_base: 0u64,
            fn_table_base: 0u64,
            fn_table_len: 0i64,
            hot_base: 0u64,
            nodes_hdr: 0u64,
            nodes_stk: 0u64,
            nodes_bump_limit: 0i64,
            values_hdr: 0u64,
            values_stk: 0u64,
            values_bump_limit: 0i64,
            constants_len: 0i64,
            intrinsics_base: 0u64,
            intrinsics_len: 0i64,
            reclaims: 0u64,
            proto_epoch: 0u64,
            call_method: 0u64,
            global_id: 0i64,
            min_writable: 0i64,
            proto_watch_base: 0u64,
            proto_watch_bits: 0i64,
            stack_limit: 0u64,
            steps_left: 0i64,
            steps_initial: 0i64,
            depth: 0i64,
            max_depth: 0i64,
            status: 0i64,
            exc_val: 0u64,
            yield_op: 0i64,
            arg0: 0u64,
            arg1: 0u64,
            arg2: 0u64,
            arg3: 0u64,
            arg4: 0u64,
            arg5: 0u64,
            arg6: 0u64,
            arg7: 0u64,
            ret_val: 0u64,
            ret_val2: 0u64,
            yield_fn: 0u64,
            stub_get_named: 0u64,
            stub_set_named: 0u64,
            stub_get_global: 0u64,
            stub_get_elem: 0u64,
            stub_set_elem: 0u64,
            stub_call: 0u64,
            stub_call_method: 0u64,
            stub_alloc_node: 0u64,
            stub_alloc_clos: 0u64,
            stub_strict_eq: 0u64,
            stub_truthy: 0u64,
            stub_typeof: 0u64,
            stub_binary_slow: 0u64,
            str_undefined: 0u64,
            str_object: 0u64,
            str_boolean: 0u64,
            str_number: 0u64,
            str_string: 0u64,
            str_symbol: 0u64,
            str_bigint: 0u64,
            str_function: 0u64,
            direct_calls: 0i64,
            ic_hits: 0i64,
            ic_misses: 0i64,
            inline_allocs: 0i64,
            yield_count: 0i64,
            properties_base: 0u64,
            strings_base: 0u64,
            strings_len: 0i64,
            narrow_base: 0u64,
            lexicals_sig: 0u64,
            clean_indices: 0u64,
            stub_append: 0u64,
            stub_array_iter_step: 0u64,
            bid_array_is_array: 0u64,
            bid_array_push: 0u64,
            bid_array_pop: 0u64,
            bid_str_char_code_at: 0u64,
            bid_array_iter_next: 0u64,
            direct_binary: 0u64,
            direct_set_named: 0u64,
            direct_set_elem: 0u64,
            direct_define_named: 0u64,
            direct_construct: 0u64,
            direct_make_args: 0u64,
            direct_in: 0u64,
            direct_get_iter: 0u64,
            cell_min_writable: 0i64,
            bid_fn_apply: 0u64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct StubOffsets {
    pub get_named: i64,
    pub set_named: i64,
    pub get_global: i64,
    pub get_elem: i64,
    pub set_elem: i64,
    pub call: i64,
    pub call_method: i64,
    pub alloc_node: i64,
    pub alloc_clos: i64,
    pub strict_eq: i64,
    pub truthy: i64,
    pub typeof_op: i64,
    pub binary_slow: i64,
    pub append: i64,
    pub array_iter_step: i64,
}
unsafe impl bbp_rt::Pod for StubOffsets {}
impl Default for StubOffsets {
    fn default() -> Self {
        Self {
            get_named: 0i64,
            set_named: 0i64,
            get_global: 0i64,
            get_elem: 0i64,
            set_elem: 0i64,
            call: 0i64,
            call_method: 0i64,
            alloc_node: 0i64,
            alloc_clos: 0i64,
            strict_eq: 0i64,
            truthy: 0i64,
            typeof_op: 0i64,
            binary_slow: 0i64,
            append: 0i64,
            array_iter_step: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct BranchFix {
    pub at: i64,
    pub target_rel: i64,
    pub kind: i64,
    pub cond_or_reg: i64,
}
unsafe impl bbp_rt::Pod for BranchFix {}
impl Default for BranchFix {
    fn default() -> Self {
        Self {
            at: 0i64,
            target_rel: 0i64,
            kind: 0i64,
            cond_or_reg: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct FnBuild {
    pub fid: i64,
    pub start: i64,
    pub count: i64,
    pub const_base: i64,
    pub locals: i64,
    pub params: i64,
    pub max_depth: i64,
    pub frame_size: i64,
    pub has_handlers: bool,
    pub strict: bool,
    pub next_ic: i64,
    pub ic_limit: i64,
}
unsafe impl bbp_rt::Pod for FnBuild {}
impl Default for FnBuild {
    fn default() -> Self {
        Self {
            fid: 0i64,
            start: 0i64,
            count: 0i64,
            const_base: 0i64,
            locals: 0i64,
            params: 0i64,
            max_depth: 0i64,
            frame_size: 0i64,
            has_handlers: false,
            strict: false,
            next_ic: 0i64,
            ic_limit: 0i64,
        }
    }
}

pub const ic_mode__Empty: u8 = 0u8;
pub const ic_mode__OwnInline0: u8 = 1u8;
pub const ic_mode__OwnInline1: u8 = 2u8;
pub const ic_mode__OwnInline2: u8 = 3u8;
pub const ic_mode__OwnInline3: u8 = 4u8;
pub const ic_mode__OwnOverflow: u8 = 5u8;
pub const ic_mode__ProtoValue: u8 = 6u8;
pub const ic_mode__ArrayLength: u8 = 7u8;
pub const ic_mode__WriteInline0: u8 = 8u8;
pub const ic_mode__WriteInline1: u8 = 9u8;
pub const ic_mode__WriteInline2: u8 = 10u8;
pub const ic_mode__WriteInline3: u8 = 11u8;
pub const ic_mode__WriteOverflow: u8 = 12u8;
pub const ic_mode__OwnDict: u8 = 13u8;
pub const ic_mode__NumberProtoValue: u8 = 14u8;
pub const ic_mode__BoolProtoValue: u8 = 15u8;
pub const ic_mode__StringProtoValue: u8 = 16u8;
pub const ic_mode__StringLength: u8 = 17u8;
pub const ic_mode__LexicalCell: u8 = 18u8;
pub const ctx_off__FnTableBase: i64 = 64i64;
pub const ctx_off__FnTableLen: i64 = 72i64;
pub const ctx_off__HotBase: i64 = 80i64;
pub const ctx_off__NodesHdr: i64 = 88i64;
pub const ctx_off__NodesStk: i64 = 96i64;
pub const ctx_off__NodesBumpLimit: i64 = 104i64;
pub const ctx_off__ValuesHdr: i64 = 112i64;
pub const ctx_off__ValuesStk: i64 = 120i64;
pub const ctx_off__ValuesBumpLimit: i64 = 128i64;
pub const ctx_off__IntrinsicsBase: i64 = 144i64;
pub const ctx_off__IntrinsicsLen: i64 = 152i64;
pub const ctx_off__Reclaims: i64 = 160i64;
pub const ctx_off__ProtoEpoch: i64 = 168i64;
pub const ctx_off__CallMethod: i64 = 176i64;
pub const ctx_off__GlobalId: i64 = 184i64;
pub const ctx_off__MinWritable: i64 = 192i64;
pub const ctx_off__ProtoWatchBase: i64 = 200i64;
pub const ctx_off__ProtoWatchBits: i64 = 208i64;
pub const ctx_off__StackLimit: i64 = 216i64;
pub const ctx_off__StepsLeft: i64 = 224i64;
pub const ctx_off__Depth: i64 = 240i64;
pub const ctx_off__MaxDepth: i64 = 248i64;
pub const ctx_off__Status: i64 = 256i64;
pub const ctx_off__ExcVal: i64 = 264i64;
pub const ctx_off__Arg0: i64 = 280i64;
pub const ctx_off__Arg1: i64 = 288i64;
pub const ctx_off__Arg2: i64 = 296i64;
pub const ctx_off__Arg3: i64 = 304i64;
pub const ctx_off__Arg4: i64 = 312i64;
pub const ctx_off__Arg5: i64 = 320i64;
pub const ctx_off__Arg6: i64 = 328i64;
pub const ctx_off__Arg7: i64 = 336i64;
pub const ctx_off__RetVal: i64 = 344i64;
pub const ctx_off__RetVal2: i64 = 352i64;
pub const ctx_off__YieldFn: i64 = 360i64;
pub const ctx_off__StubGetNamed: i64 = 368i64;
pub const ctx_off__StubSetNamed: i64 = 376i64;
pub const ctx_off__StubGetGlobal: i64 = 384i64;
pub const ctx_off__StubGetElem: i64 = 392i64;
pub const ctx_off__StubSetElem: i64 = 400i64;
pub const ctx_off__StubCall: i64 = 408i64;
pub const ctx_off__StubCallMethod: i64 = 416i64;
pub const ctx_off__StubAllocNode: i64 = 424i64;
pub const ctx_off__StubAllocClos: i64 = 432i64;
pub const ctx_off__StubStrictEq: i64 = 440i64;
pub const ctx_off__StubTruthy: i64 = 448i64;
pub const ctx_off__StubTypeOf: i64 = 456i64;
pub const ctx_off__StubBinarySlow: i64 = 464i64;
pub const ctx_off__StrUndefined: i64 = 472i64;
pub const ctx_off__StrObject: i64 = 480i64;
pub const ctx_off__StrBoolean: i64 = 488i64;
pub const ctx_off__StrNumber: i64 = 496i64;
pub const ctx_off__StrString: i64 = 504i64;
pub const ctx_off__StrSymbol: i64 = 512i64;
pub const ctx_off__StrBigInt: i64 = 520i64;
pub const ctx_off__StrFunction: i64 = 528i64;
pub const ctx_off__DirectCalls: i64 = 536i64;
pub const ctx_off__IcHits: i64 = 544i64;
pub const ctx_off__IcMisses: i64 = 552i64;
pub const ctx_off__InlineAllocs: i64 = 560i64;
pub const ctx_off__PropertiesBase: i64 = 576i64;
pub const ctx_off__StringsBase: i64 = 584i64;
pub const ctx_off__StringsLen: i64 = 592i64;
pub const ctx_off__NarrowBase: i64 = 600i64;
pub const ctx_off__LexicalsSig: i64 = 608i64;
pub const ctx_off__CleanIndices: i64 = 616i64;
pub const ctx_off__StubAppend: i64 = 624i64;
pub const ctx_off__StubArrayIterStep: i64 = 632i64;
pub const ctx_off__BidArrayIsArray: i64 = 640i64;
pub const ctx_off__BidArrayPush: i64 = 648i64;
pub const ctx_off__BidArrayPop: i64 = 656i64;
pub const ctx_off__BidStrCharCodeAt: i64 = 664i64;
pub const ctx_off__BidArrayIterNext: i64 = 672i64;
pub const fp_off__PrevFp: i64 = 0i64;
pub const fp_off__PrevLr: i64 = 8i64;
pub const fp_off__PrevX24: i64 = 16i64;
pub const fp_off__PrevX25: i64 = 24i64;
pub const fp_off__PrevX26: i64 = 32i64;
pub const fp_off__Meta: i64 = 40i64;
pub const fp_off__Callee: i64 = 48i64;
pub const fp_off__Receiver: i64 = 56i64;
pub const fp_off__ExtraArgs: i64 = 64i64;
pub const fp_off__Safepoint: i64 = 72i64;
pub const fp_off__RawA0: i64 = 80i64;
pub const fp_off__RawA1: i64 = 88i64;
pub const fp_off__RawA2: i64 = 96i64;
pub const fp_off__RawA3: i64 = 104i64;
pub const fp_off__HandlersPtr: i64 = 112i64;
pub const fp_off__HandlerCount: i64 = 120i64;
pub const fp_off__HeaderSize: i64 = 128i64;
pub const max_frame_handlers: i64 = 16i64;
pub const hkind__Catch: i64 = 0i64;
pub const hkind__Finally: i64 = 1i64;
pub const hkind__Jump: i64 = 2i64;
pub const hkind__Return: i64 = 3i64;
pub const hkind__Throw: i64 = 4i64;
pub const hkind__Normal: i64 = 5i64;
pub const yield_op__Done: i64 = 0i64;
pub const yield_op__GetNamedMiss: i64 = 1i64;
pub const yield_op__SetNamedMiss: i64 = 2i64;
pub const yield_op__GetGlobalMiss: i64 = 3i64;
pub const yield_op__GetElemMiss: i64 = 4i64;
pub const yield_op__SetElemMiss: i64 = 5i64;
pub const yield_op__AllocNode: i64 = 6i64;
pub const yield_op__AllocClos: i64 = 7i64;
pub const yield_op__CallSlow: i64 = 8i64;
pub const yield_op__CallMethodSlow: i64 = 9i64;
pub const yield_op__CompileAndCall: i64 = 10i64;
pub const yield_op__StrictEq: i64 = 11i64;
pub const yield_op__Truthy: i64 = 12i64;
pub const yield_op__TypeOf: i64 = 13i64;
pub const yield_op__Binary: i64 = 14i64;
pub const yield_op__Unary: i64 = 15i64;
pub const yield_op__Numeric2: i64 = 16i64;
pub const yield_op__ReadCell: i64 = 17i64;
pub const yield_op__InitCell: i64 = 18i64;
pub const yield_op__WriteCell: i64 = 19i64;
pub const yield_op__DefineNamed: i64 = 20i64;
pub const yield_op__DefineElem: i64 = 21i64;
pub const yield_op__Append: i64 = 22i64;
pub const yield_op__AppendHole: i64 = 23i64;
pub const yield_op__SetProto: i64 = 24i64;
pub const yield_op__Delete: i64 = 25i64;
pub const yield_op__In: i64 = 26i64;
pub const yield_op__Instanceof: i64 = 27i64;
pub const yield_op__ToString: i64 = 28i64;
pub const yield_op__ToPropertyKey: i64 = 29i64;
pub const yield_op__GlobalOp: i64 = 30i64;
pub const yield_op__Construct: i64 = 31i64;
pub const yield_op__CallSpread: i64 = 32i64;
pub const yield_op__MakeArguments: i64 = 33i64;
pub const yield_op__ThisSloppy: i64 = 34i64;
pub const yield_op__RegExp: i64 = 35i64;
pub const yield_op__GetIterator: i64 = 36i64;
pub const yield_op__RequireObject: i64 = 37i64;
pub const yield_op__RequireCoerc: i64 = 38i64;
pub const yield_op__CheckSpread: i64 = 39i64;
pub const yield_op__ForInStart: i64 = 40i64;
pub const yield_op__ForInNext: i64 = 41i64;
pub const yield_op__OwnKeys: i64 = 42i64;
pub const yield_op__IsEnumerable: i64 = 43i64;
pub const yield_op__CopyData: i64 = 44i64;
pub const yield_op__ThrowError: i64 = 45i64;
pub const yield_op__BackedgeCheck: i64 = 46i64;
pub const yield_op__GlobalObj: i64 = 47i64;
pub const yield_op__ArrayIterStep: i64 = 48i64;
pub const yield_op__IsCell: i64 = 49i64;
pub const yield_op__FormOp: i64 = 50i64;
pub const yield_op__LiteralOp: i64 = 51i64;
pub const yield_op__CompileAndCallMethod: i64 = 52i64;
pub const method_warmup: i64 = 16i64;
pub const method_max_depth: i64 = 96i64;
pub const method_stack_size: i64 = 262144i64;
pub const method_chunk_size: i64 = 65536i64;
pub const cond__EQ: i64 = 0i64;
pub const cond__NE: i64 = 1i64;
pub const cond__HS: i64 = 2i64;
pub const cond__LO: i64 = 3i64;
pub const cond__MI: i64 = 4i64;
pub const cond__VS: i64 = 6i64;
pub const cond__HI: i64 = 8i64;
pub const cond__LS: i64 = 9i64;
pub const cond__GE: i64 = 10i64;
pub const cond__LT: i64 = 11i64;
pub const cond__GT: i64 = 12i64;
pub const cond__LE: i64 = 13i64;
pub const bfix__Uncond: i64 = 0i64;
pub const bfix__Cond: i64 = 1i64;
pub const bfix__Cbz: i64 = 2i64;
pub const bfix__Cbnz: i64 = 3i64;

pub fn layout_ok() -> bool {
    if !(crate::jit_calls_emit::layout_ok()) {
        return false;
    }
    if (((bbp_rt::bytes_of(&([MethodIC { val: 0u64, shape: 0u32, aux: 0u32, aux2: 0u32, reclaim: 0u32, mode: 0u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }])[..])).len() as i64) != 32i64) {
        return false;
    }
    if (((bbp_rt::bytes_of(&([MethodCtx::default()])[..])).len() as i64) != 760i64) {
        return false;
    }
    if (((bbp_rt::bytes_of(&([crate::compiler_intrinsics::Intrinsic::None])[..])).len() as i64) != 1i64) {
        return false;
    }
    if (((bbp_rt::bytes_of(&([crate::source_vm::Property { key: crate::value::js_undefined(), value: crate::value::js_undefined(), attrs: 0u8, }])[..])).len() as i64) != 24i64) {
        return false;
    }
    if (((bbp_rt::bytes_of(&([crate::source_vm::Str { start: 0u32, len: 0u32, wide: true, key: false, }])[..])).len() as i64) != 12i64) {
        return false;
    }
    let mut s0: crate::source_vm::Str = crate::source_vm::Str { start: 287454020u32, len: 1432778632u32, wide: true, key: false, };
    let mut sprobe: [crate::source_vm::Str; 2] = [s0, s0];
    let sb: &[u8] = bbp_rt::bytes_of(&(sprobe)[..]);
    if (((sb).len() as i64) != 24i64) {
        return false;
    }
    let (mut ss, mut ssok) = crate::gs_std_binary::read_u32le(sb, 12i64);
    let (mut sl, mut slok) = crate::gs_std_binary::read_u32le(sb, 16i64);
    if (((((!(ssok) || !(slok)) || (ss != 287454020u32)) || (sl != 1432778632u32)) || (bbp_rt::idx_nobc(&(sb)[..], (20i64) as usize) != 1u8)) || (bbp_rt::idx_nobc(&(sb)[..], (21i64) as usize) != 0u8)) {
        return false;
    }
    let mut p0: crate::source_vm::Property = crate::source_vm::Property { key: crate::value::Value { word: 1229801703532086340u64, }, value: crate::value::Value { word: 6148933456521300104u64, }, attrs: 7u8, };
    let mut pprobe: [crate::source_vm::Property; 2] = [p0, p0];
    let pb: &[u8] = bbp_rt::bytes_of(&(pprobe)[..]);
    if (((pb).len() as i64) != 48i64) {
        return false;
    }
    let (mut pk, mut pkok) = crate::gs_std_binary::read_u64le(pb, 24i64);
    let (mut pv, mut pvok) = crate::gs_std_binary::read_u64le(pb, 32i64);
    if ((((!(pkok) || !(pvok)) || (pk != 1229801703532086340u64)) || (pv != 6148933456521300104u64)) || (bbp_rt::idx_nobc(&(pb)[..], (40i64) as usize) != 7u8)) {
        return false;
    }
    let mut probe: MethodIC = MethodIC { val: 1234605616436508552u64, shape: 305419896u32, aux: 573785173u32, aux2: 860116326u32, reclaim: 1146447479u32, mode: 9u8, kind: 3i8, parent: 16u8, pad0: 0u8, pad1: 0u32, };
    let mut probes: [MethodIC; 1] = [probe];
    let b: &[u8] = bbp_rt::bytes_of(&(probes)[..]);
    let (mut v, mut vok) = crate::gs_std_binary::read_u64le(b, 0i64);
    let (mut sh, mut shok) = crate::gs_std_binary::read_u32le(b, 8i64);
    let (mut ax, mut axok) = crate::gs_std_binary::read_u32le(b, 12i64);
    let (mut ax2, mut ax2ok) = crate::gs_std_binary::read_u32le(b, 16i64);
    let (mut rc, mut rcok) = crate::gs_std_binary::read_u32le(b, 20i64);
    return ((((((((((((vok && shok) && axok) && ax2ok) && rcok) && (v == 1234605616436508552u64)) && (sh == 305419896u32)) && (ax == 573785173u32)) && (ax2 == 860116326u32)) && (rc == 1146447479u32)) && (b[(24i64) as usize] == 9u8)) && (b[(25i64) as usize] == 3u8)) && (b[(26i64) as usize] == 16u8));
}

pub fn emit_stubs(out: &mut bbp_rt::ArenaVec<u8>) -> StubOffsets {
    let mut s: StubOffsets = StubOffsets { get_named: 0i64, set_named: 0i64, get_global: 0i64, get_elem: 0i64, set_elem: 0i64, call: 0i64, call_method: 0i64, alloc_node: 0i64, alloc_clos: 0i64, strict_eq: 0i64, truthy: 0i64, typeof_op: 0i64, binary_slow: 0i64, append: 0i64, array_iter_step: 0i64, };
    align16(out);
    s.get_named = ((out).len() as i64);
    {
        let mut miss_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut retry_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut retry_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut retry_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        add_x(out, 11i64, 23i64, 1i64, 5i64);
        movz_w(out, 17i64, 0i64, 0i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        let mut recv_not_obj: i64 = emit_b_placeholder(out);
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 10i64, 19i64, 88i64);
        ldr_w(out, 10i64, 10i64, 8i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv0 = emit_b_placeholder(out); (miss_hs).push(_pv0) };
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        movz_w(out, 8i64, 1i64, 0i64);
        let mut start_probe: i64 = emit_b_placeholder(out);
        { let _a1 = ((out).len() as i64); patch_b_cond(out, recv_not_obj, 1i64, _a1) };
        movz_w(out, 8i64, 0i64, 0i64);
        let mut probe_ic: i64 = ((out).len() as i64);
        patch_b(out, start_probe, probe_ic);
        ldr_w(out, 12i64, 11i64, 20i64);
        ldr_w(out, 13i64, 19i64, 160i64);
        cmp_w(out, 12i64, 13i64);
        { let _pv2 = emit_b_placeholder(out); (miss_ne).push(_pv2) };
        ldrb(out, 12i64, 11i64, 24i64);
        cmp_w_imm(out, 12i64, 0i64);
        { let _pv3 = emit_b_placeholder(out); (miss_eq).push(_pv3) };
        let mut not_object: i64 = emit_b_placeholder(out);
        ldrsb_w(out, 13i64, 11i64, 25i64);
        cmp_w_imm(out, 12i64, 7i64);
        let mut not_arrlen: i64 = emit_b_placeholder(out);
        ldrsb_w(out, 14i64, 9i64, 0i64);
        cmp_w_imm(out, 14i64, 1i64);
        { let _pv4 = emit_b_placeholder(out); (retry_ne).push(_pv4) };
        ldr_w(out, 14i64, 9i64, 20i64);
        ucvtf_d_w(out, 0i64, 14i64);
        fmov_x_d(out, 0i64, 0i64);
        ret_ins(out);
        { let _a5 = ((out).len() as i64); patch_b_cond(out, not_arrlen, 1i64, _a5) };
        ldrsb_w(out, 14i64, 9i64, 0i64);
        cmp_w(out, 14i64, 13i64);
        { let _pv6 = emit_b_placeholder(out); (retry_ne).push(_pv6) };
        cmp_w_imm(out, 12i64, 13i64);
        let mut not_dict: i64 = emit_b_placeholder(out);
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 9i64, 0i64);
        and_w(out, 14i64, 14i64, 15i64);
        cmp_w_imm(out, 14i64, 1i64);
        { let _pv7 = emit_b_placeholder(out); (retry_ne).push(_pv7) };
        ldr_w(out, 14i64, 11i64, 12i64);
        ldr_w(out, 15i64, 9i64, 8i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv8 = emit_b_placeholder(out); (retry_hs).push(_pv8) };
        ldr_w(out, 15i64, 9i64, 12i64);
        add_x(out, 14i64, 14i64, 15i64, 0i64);
        add_x(out, 14i64, 14i64, 14i64, 1i64);
        ldr_x(out, 15i64, 19i64, 576i64);
        add_x(out, 14i64, 15i64, 14i64, 3i64);
        ldr_x(out, 15i64, 14i64, 0i64);
        ldr_x(out, 10i64, 11i64, 0i64);
        cmp_x(out, 15i64, 10i64);
        { let _pv9 = emit_b_placeholder(out); (retry_ne).push(_pv9) };
        ldr_x(out, 14i64, 14i64, 8i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a10 = ((out).len() as i64); patch_b_cond(out, not_dict, 1i64, _a10) };
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 9i64, 0i64);
        tst_w(out, 14i64, 15i64);
        { let _pv11 = emit_b_placeholder(out); (retry_ne).push(_pv11) };
        ldr_w(out, 14i64, 9i64, 8i64);
        ldr_w(out, 15i64, 11i64, 8i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv12 = emit_b_placeholder(out); (retry_ne).push(_pv12) };
        cmp_w_imm(out, 12i64, 1i64);
        let mut n_m1: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 32i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a13 = ((out).len() as i64); patch_b_cond(out, n_m1, 1i64, _a13) };
        cmp_w_imm(out, 12i64, 2i64);
        let mut n_m2: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 40i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a14 = ((out).len() as i64); patch_b_cond(out, n_m2, 1i64, _a14) };
        cmp_w_imm(out, 12i64, 3i64);
        let mut n_m3: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 16i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a15 = ((out).len() as i64); patch_b_cond(out, n_m3, 1i64, _a15) };
        cmp_w_imm(out, 12i64, 4i64);
        let mut n_m4: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 24i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a16 = ((out).len() as i64); patch_b_cond(out, n_m4, 1i64, _a16) };
        cmp_w_imm(out, 12i64, 5i64);
        let mut n_m5: i64 = emit_b_placeholder(out);
        ldr_w(out, 14i64, 9i64, 12i64);
        ldr_w(out, 15i64, 11i64, 12i64);
        add_x(out, 14i64, 14i64, 15i64, 0i64);
        ldr_x_idx(out, 14i64, 21i64, 14i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a17 = ((out).len() as i64); patch_b_cond(out, n_m5, 1i64, _a17) };
        cmp_w_imm(out, 12i64, 6i64);
        { let _pv18 = emit_b_placeholder(out); (retry_ne).push(_pv18) };
        ldr_w(out, 14i64, 11i64, 16i64);
        ldr_w(out, 15i64, 19i64, 168i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv19 = emit_b_placeholder(out); (retry_ne).push(_pv19) };
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 48i64, 0i64);
        and_w(out, 14i64, 14i64, 15i64);
        ldrb(out, 15i64, 11i64, 26i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv20 = emit_b_placeholder(out); (retry_ne).push(_pv20) };
        cmp_w_imm(out, 15i64, 32i64);
        let mut p_ok: i64 = emit_b_placeholder(out);
        ldr_w(out, 14i64, 9i64, 4i64);
        ldr_w(out, 15i64, 11i64, 12i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv21 = emit_b_placeholder(out); (retry_ne).push(_pv21) };
        { let _a22 = ((out).len() as i64); patch_b_cond(out, p_ok, 1i64, _a22) };
        ldr_x(out, 0i64, 11i64, 0i64);
        ret_ins(out);
        { let _a23 = ((out).len() as i64); patch_cbz_w(out, not_object, 8i64, _a23) };
        cmp_w_imm(out, 12i64, 17i64);
        let mut not_strlen: i64 = emit_b_placeholder(out);
        imm32(out, 10i64, 4293918727i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv24 = emit_b_placeholder(out); (retry_ne).push(_pv24) };
        mov_w(out, 14i64, 0i64);
        ldr_x(out, 15i64, 19i64, 592i64);
        cmp_x(out, 14i64, 15i64);
        { let _pv25 = emit_b_placeholder(out); (miss_hs).push(_pv25) };
        add_x(out, 14i64, 14i64, 14i64, 1i64);
        ldr_x(out, 15i64, 19i64, 584i64);
        add_x(out, 14i64, 15i64, 14i64, 2i64);
        ldr_w(out, 14i64, 14i64, 4i64);
        ucvtf_d_w(out, 0i64, 14i64);
        fmov_x_d(out, 0i64, 0i64);
        ret_ins(out);
        { let _a26 = ((out).len() as i64); patch_b_cond(out, not_strlen, 1i64, _a26) };
        ldr_w(out, 14i64, 11i64, 16i64);
        ldr_w(out, 15i64, 19i64, 168i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv27 = emit_b_placeholder(out); (retry_ne).push(_pv27) };
        cmp_w_imm(out, 12i64, 14i64);
        let mut not_nump: i64 = emit_b_placeholder(out);
        cmp_x(out, 0i64, 27i64);
        { let _pv28 = emit_b_placeholder(out); (retry_hs).push(_pv28) };
        ldr_x(out, 0i64, 11i64, 0i64);
        ret_ins(out);
        { let _a29 = ((out).len() as i64); patch_b_cond(out, not_nump, 1i64, _a29) };
        cmp_w_imm(out, 12i64, 16i64);
        let mut not_strp: i64 = emit_b_placeholder(out);
        imm32(out, 10i64, 4293918727i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv30 = emit_b_placeholder(out); (retry_ne).push(_pv30) };
        ldr_x(out, 0i64, 11i64, 0i64);
        ret_ins(out);
        { let _a31 = ((out).len() as i64); patch_b_cond(out, not_strp, 1i64, _a31) };
        cmp_w_imm(out, 12i64, 15i64);
        { let _pv32 = emit_b_placeholder(out); (retry_ne).push(_pv32) };
        imm32(out, 10i64, 4293918725i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv33 = emit_b_placeholder(out); (retry_ne).push(_pv33) };
        ldr_x(out, 0i64, 11i64, 0i64);
        ret_ins(out);
        let mut retry: i64 = ((out).len() as i64);
        for &p in (retry_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, retry);
        }
        for &p in (retry_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, retry);
        }
        for &p in (retry_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, retry);
        }
        let mut give_up: i64 = emit_b_placeholder(out);
        movz_w(out, 17i64, 1i64, 0i64);
        add_imm(out, 11i64, 11i64, 32i64);
        { let _a34 = b_uncond((probe_ic).wrapping_sub(((out).len() as i64))); w32(out, _a34) };
        let mut miss: i64 = ((out).len() as i64);
        patch_cbnz_w(out, give_up, 17i64, miss);
        for &p in (miss_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, miss);
        }
        for &p in (miss_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, miss);
        }
        for &p in (miss_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, miss);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        mov_x(out, 4i64, 3i64);
        mov_x(out, 3i64, 2i64);
        mov_x(out, 2i64, 1i64);
        mov_x(out, 1i64, 0i64);
        mov_x(out, 0i64, 19i64);
        ldr_x(out, 16i64, 19i64, 560i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut gn_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 1i64);
        { let _a_gn = ((out).len() as i64); patch_b_cond(out, gn_ok, 1i64, _a_gn) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.set_named = ((out).len() as i64);
    {
        let mut miss_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_lt: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv35 = emit_b_placeholder(out); (miss_ne).push(_pv35) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 10i64, 19i64, 192i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv36 = emit_b_placeholder(out); (miss_lt).push(_pv36) };
        ldr_x(out, 10i64, 19i64, 88i64);
        ldr_w(out, 10i64, 10i64, 8i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv37 = emit_b_placeholder(out); (miss_hs).push(_pv37) };
        ldr_x(out, 10i64, 19i64, 208i64);
        cmp_x(out, 9i64, 10i64);
        let mut skip_watch: i64 = emit_b_placeholder(out);
        ldr_x(out, 10i64, 19i64, 200i64);
        lsr_x_imm(out, 11i64, 9i64, 6i64);
        ldr_x_idx(out, 12i64, 10i64, 11i64);
        and_x_low6(out, 11i64, 9i64);
        movz_x(out, 13i64, 1i64, 0i64);
        lsl_x_reg(out, 13i64, 13i64, 11i64);
        tst_x(out, 12i64, 13i64);
        { let _pv38 = emit_b_placeholder(out); (miss_ne).push(_pv38) };
        { let _a39 = ((out).len() as i64); patch_b_cond(out, skip_watch, 2i64, _a39) };
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        add_x(out, 11i64, 23i64, 2i64, 5i64);
        ldr_w(out, 12i64, 11i64, 20i64);
        ldr_w(out, 13i64, 19i64, 160i64);
        cmp_w(out, 12i64, 13i64);
        { let _pv40 = emit_b_placeholder(out); (miss_ne).push(_pv40) };
        ldrsb_w(out, 14i64, 9i64, 0i64);
        cmp_w_imm(out, 14i64, 0i64);
        { let _pv41 = emit_b_placeholder(out); (miss_ne).push(_pv41) };
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 9i64, 0i64);
        tst_w(out, 14i64, 15i64);
        { let _pv42 = emit_b_placeholder(out); (miss_ne).push(_pv42) };
        ldr_w(out, 14i64, 9i64, 8i64);
        ldr_w(out, 15i64, 11i64, 8i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv43 = emit_b_placeholder(out); (miss_ne).push(_pv43) };
        ldrb(out, 12i64, 11i64, 24i64);
        cmp_w_imm(out, 12i64, 8i64);
        let mut n_w0: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 32i64);
        lsr_x_imm(out, 14i64, 14i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv44 = emit_b_placeholder(out); (miss_eq).push(_pv44) };
        imm32(out, 15i64, 4293918722i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv45 = emit_b_placeholder(out); (miss_eq).push(_pv45) };
        str_x(out, 1i64, 9i64, 32i64);
        mov_x(out, 0i64, 1i64);
        ret_ins(out);
        { let _a46 = ((out).len() as i64); patch_b_cond(out, n_w0, 1i64, _a46) };
        cmp_w_imm(out, 12i64, 9i64);
        let mut n_w1: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 40i64);
        lsr_x_imm(out, 14i64, 14i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv47 = emit_b_placeholder(out); (miss_eq).push(_pv47) };
        imm32(out, 15i64, 4293918722i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv48 = emit_b_placeholder(out); (miss_eq).push(_pv48) };
        str_x(out, 1i64, 9i64, 40i64);
        mov_x(out, 0i64, 1i64);
        ret_ins(out);
        { let _a49 = ((out).len() as i64); patch_b_cond(out, n_w1, 1i64, _a49) };
        cmp_w_imm(out, 12i64, 10i64);
        let mut n_w2: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 16i64);
        lsr_x_imm(out, 14i64, 14i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv50 = emit_b_placeholder(out); (miss_eq).push(_pv50) };
        imm32(out, 15i64, 4293918722i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv51 = emit_b_placeholder(out); (miss_eq).push(_pv51) };
        str_x(out, 1i64, 9i64, 16i64);
        mov_x(out, 0i64, 1i64);
        ret_ins(out);
        { let _a52 = ((out).len() as i64); patch_b_cond(out, n_w2, 1i64, _a52) };
        cmp_w_imm(out, 12i64, 11i64);
        let mut n_w3: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 24i64);
        lsr_x_imm(out, 14i64, 14i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv53 = emit_b_placeholder(out); (miss_eq).push(_pv53) };
        imm32(out, 15i64, 4293918722i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv54 = emit_b_placeholder(out); (miss_eq).push(_pv54) };
        str_x(out, 1i64, 9i64, 24i64);
        mov_x(out, 0i64, 1i64);
        ret_ins(out);
        { let _a55 = ((out).len() as i64); patch_b_cond(out, n_w3, 1i64, _a55) };
        cmp_w_imm(out, 12i64, 12i64);
        { let _pv56 = emit_b_placeholder(out); (miss_ne).push(_pv56) };
        ldr_w(out, 14i64, 9i64, 12i64);
        ldr_w(out, 15i64, 11i64, 12i64);
        add_x(out, 13i64, 14i64, 15i64, 0i64);
        ldr_x_idx(out, 14i64, 21i64, 13i64);
        lsr_x_imm(out, 14i64, 14i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv57 = emit_b_placeholder(out); (miss_eq).push(_pv57) };
        imm32(out, 15i64, 4293918722i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv58 = emit_b_placeholder(out); (miss_eq).push(_pv58) };
        str_x_idx(out, 1i64, 21i64, 13i64);
        mov_x(out, 0i64, 1i64);
        ret_ins(out);
        let mut miss: i64 = ((out).len() as i64);
        for &p in (miss_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, miss);
        }
        for &p in (miss_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, miss);
        }
        for &p in (miss_lt)[..].iter() {
            patch_b_cond(out, p, 11i64, miss);
        }
        for &p in (miss_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, miss);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        mov_x(out, 6i64, 5i64);
        mov_x(out, 5i64, 4i64);
        mov_x(out, 4i64, 3i64);
        mov_x(out, 3i64, 2i64);
        mov_x(out, 2i64, 1i64);
        mov_x(out, 1i64, 0i64);
        mov_x(out, 0i64, 19i64);
        ldr_x(out, 16i64, 19i64, 688i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut sn_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 2i64);
        { let _a_sn = ((out).len() as i64); patch_b_cond(out, sn_ok, 1i64, _a_sn) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.get_global = ((out).len() as i64);
    {
        let mut miss_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_neg: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        add_x(out, 11i64, 23i64, 0i64, 5i64);
        ldr_w(out, 12i64, 11i64, 20i64);
        ldr_w(out, 13i64, 19i64, 160i64);
        cmp_w(out, 12i64, 13i64);
        { let _pv59 = emit_b_placeholder(out); (miss_ne).push(_pv59) };
        ldr_w(out, 14i64, 11i64, 16i64);
        ldr_w(out, 15i64, 19i64, 608i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv60 = emit_b_placeholder(out); (miss_ne).push(_pv60) };
        ldr_w(out, 14i64, 11i64, 28i64);
        ldr_w(out, 15i64, 19i64, 612i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv61 = emit_b_placeholder(out); (miss_ne).push(_pv61) };
        ldrb(out, 12i64, 11i64, 24i64);
        cmp_w_imm(out, 12i64, 0i64);
        { let _pv62 = emit_b_placeholder(out); (miss_eq).push(_pv62) };
        cmp_w_imm(out, 12i64, 18i64);
        let mut g_not_lex: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 11i64, 0i64);
        emit_node_ptr(out, 9i64, 14i64, 10i64);
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 1i64, 0i64);
        tst_w(out, 14i64, 15i64);
        { let _pv63 = emit_b_placeholder(out); (miss_eq).push(_pv63) };
        ldr_x(out, 0i64, 9i64, 32i64);
        ret_ins(out);
        { let _a64 = ((out).len() as i64); patch_b_cond(out, g_not_lex, 1i64, _a64) };
        ldr_x(out, 9i64, 19i64, 184i64);
        { let _pv65 = emit_b_placeholder(out); (miss_neg).push(_pv65) };
        emit_node_ptr(out, 9i64, 9i64, 10i64);
        cmp_w_imm(out, 12i64, 13i64);
        let mut g_not_dict: i64 = emit_b_placeholder(out);
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 9i64, 0i64);
        and_w(out, 14i64, 14i64, 15i64);
        cmp_w_imm(out, 14i64, 1i64);
        { let _pv66 = emit_b_placeholder(out); (miss_ne).push(_pv66) };
        ldr_w(out, 14i64, 11i64, 12i64);
        ldr_w(out, 15i64, 9i64, 8i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv67 = emit_b_placeholder(out); (miss_hs).push(_pv67) };
        ldr_w(out, 15i64, 9i64, 12i64);
        add_x(out, 14i64, 14i64, 15i64, 0i64);
        add_x(out, 14i64, 14i64, 14i64, 1i64);
        ldr_x(out, 15i64, 19i64, 576i64);
        add_x(out, 14i64, 15i64, 14i64, 3i64);
        ldr_x(out, 15i64, 14i64, 0i64);
        ldr_x(out, 10i64, 11i64, 0i64);
        cmp_x(out, 15i64, 10i64);
        { let _pv68 = emit_b_placeholder(out); (miss_ne).push(_pv68) };
        ldr_x(out, 14i64, 14i64, 8i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a69 = ((out).len() as i64); patch_b_cond(out, g_not_dict, 1i64, _a69) };
        ldrb(out, 14i64, 9i64, 1i64);
        movz_w(out, 15i64, 9i64, 0i64);
        tst_w(out, 14i64, 15i64);
        { let _pv70 = emit_b_placeholder(out); (miss_ne).push(_pv70) };
        ldr_w(out, 14i64, 9i64, 8i64);
        ldr_w(out, 15i64, 11i64, 8i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv71 = emit_b_placeholder(out); (miss_ne).push(_pv71) };
        cmp_w_imm(out, 12i64, 5i64);
        let mut n_ov: i64 = emit_b_placeholder(out);
        ldr_w(out, 14i64, 9i64, 12i64);
        ldr_w(out, 15i64, 11i64, 12i64);
        add_x(out, 14i64, 14i64, 15i64, 0i64);
        ldr_x_idx(out, 14i64, 21i64, 14i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a72 = ((out).len() as i64); patch_b_cond(out, n_ov, 1i64, _a72) };
        cmp_w_imm(out, 12i64, 1i64);
        let mut n_i0: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 32i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a73 = ((out).len() as i64); patch_b_cond(out, n_i0, 1i64, _a73) };
        cmp_w_imm(out, 12i64, 2i64);
        let mut n_i1: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 40i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a74 = ((out).len() as i64); patch_b_cond(out, n_i1, 1i64, _a74) };
        cmp_w_imm(out, 12i64, 3i64);
        let mut n_i2: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 9i64, 16i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        { let _a75 = ((out).len() as i64); patch_b_cond(out, n_i2, 1i64, _a75) };
        cmp_w_imm(out, 12i64, 4i64);
        { let _pv76 = emit_b_placeholder(out); (miss_ne).push(_pv76) };
        ldr_x(out, 14i64, 9i64, 24i64);
        emit_check_reg_not_accessor(out, 14i64, &mut miss_eq, false);
        mov_x(out, 0i64, 14i64);
        ret_ins(out);
        let mut miss: i64 = ((out).len() as i64);
        for &p in (miss_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, miss);
        }
        for &p in (miss_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, miss);
        }
        for &p in (miss_neg)[..].iter() {
            patch_tbnz_x(out, p, 9i64, 63i64, miss);
        }
        for &p in (miss_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, miss);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        emit_yield_call(out, 3i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.get_elem = ((out).len() as i64);
    {
        let mut miss_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv77 = emit_b_placeholder(out); (miss_ne).push(_pv77) };
        cmp_x(out, 1i64, 27i64);
        { let _pv78 = emit_b_placeholder(out); (miss_hs).push(_pv78) };
        fmov_d_x(out, 0i64, 1i64);
        fcvtzs_w_d(out, 10i64, 0i64);
        ucvtf_d_w(out, 1i64, 10i64);
        fcmp_d(out, 0i64, 1i64);
        { let _pv79 = emit_b_placeholder(out); (miss_ne).push(_pv79) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 11i64, 19i64, 88i64);
        ldr_w(out, 11i64, 11i64, 8i64);
        cmp_x(out, 9i64, 11i64);
        { let _pv80 = emit_b_placeholder(out); (miss_hs).push(_pv80) };
        emit_node_ptr(out, 9i64, 0i64, 11i64);
        ldrsb_w(out, 11i64, 9i64, 0i64);
        cmp_w_imm(out, 11i64, 1i64);
        { let _pv81 = emit_b_placeholder(out); (miss_ne).push(_pv81) };
        ldrb(out, 11i64, 9i64, 1i64);
        movz_w(out, 12i64, 1i64, 0i64);
        tst_w(out, 11i64, 12i64);
        { let _pv82 = emit_b_placeholder(out); (miss_ne).push(_pv82) };
        ldr_w(out, 11i64, 9i64, 16i64);
        movz_w(out, 12i64, 16i64, 0i64);
        tst_w(out, 11i64, 12i64);
        { let _pv83 = emit_b_placeholder(out); (miss_ne).push(_pv83) };
        ldr_w(out, 11i64, 9i64, 20i64);
        cmp_w(out, 10i64, 11i64);
        let mut oob1: i64 = emit_b_placeholder(out);
        ldr_w(out, 11i64, 9i64, 28i64);
        cmp_w(out, 10i64, 11i64);
        let mut oob2: i64 = emit_b_placeholder(out);
        ldr_w(out, 11i64, 9i64, 24i64);
        add_x(out, 11i64, 11i64, 10i64, 0i64);
        ldr_x_idx(out, 12i64, 21i64, 11i64);
        lsr_x_imm(out, 14i64, 12i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv84 = emit_b_placeholder(out); (miss_eq).push(_pv84) };
        imm32(out, 15i64, 4293918722i64);
        cmp_w(out, 14i64, 15i64);
        let mut is_empty: i64 = emit_b_placeholder(out);
        mov_x(out, 0i64, 12i64);
        ret_ins(out);
        let mut check_undef: i64 = ((out).len() as i64);
        patch_b_cond(out, oob1, 2i64, check_undef);
        patch_b_cond(out, oob2, 2i64, check_undef);
        patch_b_cond(out, is_empty, 0i64, check_undef);
        ldr_x(out, 11i64, 19i64, 616i64);
        cmp_imm(out, 11i64, 0i64);
        { let _pv85 = emit_b_placeholder(out); (miss_eq).push(_pv85) };
        ldr_w(out, 11i64, 9i64, 16i64);
        cmp_w_imm(out, 11i64, 0i64);
        { let _pv86 = emit_b_placeholder(out); (miss_ne).push(_pv86) };
        ldrb(out, 11i64, 9i64, 1i64);
        movz_w(out, 12i64, 48i64, 0i64);
        tst_w(out, 11i64, 12i64);
        { let _pv87 = emit_b_placeholder(out); (miss_ne).push(_pv87) };
        { let _a88 = crate::value::js_undefined().word; imm64(out, 0i64, _a88) };
        ret_ins(out);
        let mut miss: i64 = ((out).len() as i64);
        for &p in (miss_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, miss);
        }
        for &p in (miss_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, miss);
        }
        for &p in (miss_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, miss);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        str_x(out, 2i64, 19i64, 296i64);
        mov_x(out, 3i64, 2i64);
        mov_x(out, 2i64, 1i64);
        mov_x(out, 1i64, 0i64);
        mov_x(out, 0i64, 19i64);
        ldr_x(out, 16i64, 19i64, 552i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut ge_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 4i64);
        { let _a_ge = ((out).len() as i64); patch_b_cond(out, ge_ok, 1i64, _a_ge) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.set_elem = ((out).len() as i64);
    {
        let mut miss_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_lt: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv89 = emit_b_placeholder(out); (miss_ne).push(_pv89) };
        cmp_x(out, 1i64, 27i64);
        { let _pv90 = emit_b_placeholder(out); (miss_hs).push(_pv90) };
        fmov_d_x(out, 0i64, 1i64);
        fcvtzs_w_d(out, 10i64, 0i64);
        ucvtf_d_w(out, 1i64, 10i64);
        fcmp_d(out, 0i64, 1i64);
        { let _pv91 = emit_b_placeholder(out); (miss_ne).push(_pv91) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 11i64, 19i64, 192i64);
        cmp_x(out, 9i64, 11i64);
        { let _pv92 = emit_b_placeholder(out); (miss_lt).push(_pv92) };
        ldr_x(out, 11i64, 19i64, 88i64);
        ldr_w(out, 11i64, 11i64, 8i64);
        cmp_x(out, 9i64, 11i64);
        { let _pv93 = emit_b_placeholder(out); (miss_hs).push(_pv93) };
        ldr_x(out, 11i64, 19i64, 208i64);
        cmp_x(out, 9i64, 11i64);
        let mut skip_w: i64 = emit_b_placeholder(out);
        ldr_x(out, 11i64, 19i64, 200i64);
        lsr_x_imm(out, 12i64, 9i64, 6i64);
        ldr_x_idx(out, 13i64, 11i64, 12i64);
        and_x_low6(out, 12i64, 9i64);
        movz_x(out, 14i64, 1i64, 0i64);
        lsl_x_reg(out, 14i64, 14i64, 12i64);
        tst_x(out, 13i64, 14i64);
        { let _pv94 = emit_b_placeholder(out); (miss_ne).push(_pv94) };
        { let _a95 = ((out).len() as i64); patch_b_cond(out, skip_w, 2i64, _a95) };
        emit_node_ptr(out, 9i64, 0i64, 11i64);
        ldrsb_w(out, 11i64, 9i64, 0i64);
        cmp_w_imm(out, 11i64, 1i64);
        { let _pv96 = emit_b_placeholder(out); (miss_ne).push(_pv96) };
        ldr_x(out, 11i64, 19i64, 616i64);
        cmp_imm(out, 11i64, 0i64);
        { let _pv97 = emit_b_placeholder(out); (miss_eq).push(_pv97) };
        ldr_w(out, 11i64, 9i64, 16i64);
        cmp_w_imm(out, 11i64, 0i64);
        { let _pv98 = emit_b_placeholder(out); (miss_ne).push(_pv98) };
        ldrb(out, 11i64, 9i64, 1i64);
        movz_w(out, 12i64, 53i64, 0i64);
        tst_w(out, 11i64, 12i64);
        { let _pv99 = emit_b_placeholder(out); (miss_ne).push(_pv99) };
        ldr_w(out, 11i64, 9i64, 28i64);
        cmp_w(out, 10i64, 11i64);
        { let _pv100 = emit_b_placeholder(out); (miss_hs).push(_pv100) };
        ldr_w(out, 13i64, 9i64, 20i64);
        cmp_w(out, 10i64, 13i64);
        let mut is_gt_len: i64 = emit_b_placeholder(out);
        let mut is_eq_len: i64 = emit_b_placeholder(out);
        ldr_w(out, 11i64, 9i64, 24i64);
        add_x(out, 11i64, 11i64, 10i64, 0i64);
        ldr_x_idx(out, 12i64, 21i64, 11i64);
        lsr_x_imm(out, 14i64, 12i64, 32i64);
        imm32(out, 15i64, 4293918721i64);
        cmp_w(out, 14i64, 15i64);
        { let _pv101 = emit_b_placeholder(out); (miss_eq).push(_pv101) };
        str_x_idx(out, 2i64, 21i64, 11i64);
        mov_x(out, 0i64, 2i64);
        ret_ins(out);
        { let _a102 = ((out).len() as i64); patch_b_cond(out, is_eq_len, 0i64, _a102) };
        ldr_w(out, 11i64, 9i64, 24i64);
        add_x(out, 11i64, 11i64, 10i64, 0i64);
        str_x_idx(out, 2i64, 21i64, 11i64);
        add_w_imm(out, 13i64, 10i64, 1i64);
        str_w(out, 13i64, 9i64, 20i64);
        mov_x(out, 0i64, 2i64);
        ret_ins(out);
        let mut miss: i64 = ((out).len() as i64);
        patch_b_cond(out, is_gt_len, 8i64, miss);
        for &p in (miss_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, miss);
        }
        for &p in (miss_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, miss);
        }
        for &p in (miss_lt)[..].iter() {
            patch_b_cond(out, p, 11i64, miss);
        }
        for &p in (miss_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, miss);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        mov_x(out, 4i64, 3i64);
        mov_x(out, 3i64, 2i64);
        mov_x(out, 2i64, 1i64);
        mov_x(out, 1i64, 0i64);
        mov_x(out, 0i64, 19i64);
        ldr_x(out, 16i64, 19i64, 696i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut se_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 5i64);
        { let _a_se = ((out).len() as i64); patch_b_cond(out, se_ok, 1i64, _a_se) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.alloc_node = ((out).len() as i64);
    {
        ldr_x(out, 9i64, 19i64, 88i64);
        ldr_w(out, 10i64, 9i64, 8i64);
        ldr_x(out, 11i64, 19i64, 104i64);
        cmp_x(out, 10i64, 11i64);
        let mut slow: i64 = emit_b_placeholder(out);
        add_x(out, 12i64, 10i64, 10i64, 1i64);
        add_x(out, 12i64, 20i64, 12i64, 4i64);
        and_w_ff(out, 13i64, 0i64);
        and_w_ff(out, 14i64, 1i64);
        orr_w(out, 13i64, 13i64, 14i64, 8i64);
        stp_x(out, 13i64, 31i64, 12i64, 0i64);
        lsl_x_imm(out, 14i64, 2i64, 32i64);
        stp_x(out, 14i64, 31i64, 12i64, 16i64);
        { let _a103 = crate::value::js_undefined().word; imm64(out, 14i64, _a103) };
        { let _a104 = crate::value::js_null().word; imm64(out, 15i64, _a104) };
        stp_x(out, 14i64, 15i64, 12i64, 32i64);
        add_imm(out, 13i64, 10i64, 1i64);
        str_w(out, 13i64, 9i64, 8i64);
        imm64(out, 0i64, 18442240508441919488u64);
        orr_x(out, 0i64, 0i64, 10i64, 0i64);
        ret_ins(out);
        { let _a105 = ((out).len() as i64); patch_b_cond(out, slow, 2i64, _a105) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        str_x(out, 2i64, 19i64, 296i64);
        emit_yield_call(out, 6i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.alloc_clos = ((out).len() as i64);
    {
        let mut slow_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        ldr_x(out, 9i64, 19i64, 88i64);
        ldr_w(out, 10i64, 9i64, 8i64);
        ldr_x(out, 11i64, 19i64, 104i64);
        cmp_x(out, 10i64, 11i64);
        { let _pv106 = emit_b_placeholder(out); (slow_hs).push(_pv106) };
        ldr_x(out, 12i64, 19i64, 112i64);
        ldr_w(out, 13i64, 12i64, 8i64);
        add_x(out, 14i64, 13i64, 1i64, 0i64);
        ldr_x(out, 15i64, 19i64, 128i64);
        cmp_x(out, 14i64, 15i64);
        { let _pv107 = emit_b_placeholder(out); (slow_hs).push(_pv107) };
        let mut skip_copy: i64 = emit_b_placeholder(out);
        movz_x(out, 15i64, 0i64, 0i64);
        let mut copy_loop: i64 = ((out).len() as i64);
        ldr_x_idx(out, 11i64, 2i64, 15i64);
        add_x(out, 16i64, 13i64, 15i64, 0i64);
        str_x_idx(out, 11i64, 21i64, 16i64);
        add_imm(out, 15i64, 15i64, 1i64);
        cmp_x(out, 15i64, 1i64);
        { let _a108 = b_cond((copy_loop).wrapping_sub(((out).len() as i64)), 3i64); w32(out, _a108) };
        str_w(out, 14i64, 12i64, 8i64);
        { let _a109 = ((out).len() as i64); patch_cbz_x(out, skip_copy, 1i64, _a109) };
        add_x(out, 12i64, 10i64, 10i64, 1i64);
        add_x(out, 12i64, 20i64, 12i64, 4i64);
        movz_x(out, 14i64, 2i64, 0i64);
        stp_x(out, 14i64, 31i64, 12i64, 0i64);
        mov_w(out, 14i64, 0i64);
        orr_x(out, 15i64, 13i64, 1i64, 32i64);
        stp_x(out, 14i64, 15i64, 12i64, 16i64);
        { let _a110 = crate::value::js_null().word; imm64(out, 15i64, _a110) };
        stp_x(out, 3i64, 15i64, 12i64, 32i64);
        add_imm(out, 14i64, 10i64, 1i64);
        str_w(out, 14i64, 9i64, 8i64);
        imm64(out, 0i64, 18442240508441919488u64);
        orr_x(out, 0i64, 0i64, 10i64, 0i64);
        ret_ins(out);
        let mut slow: i64 = ((out).len() as i64);
        for &p in (slow_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, slow);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        emit_yield_call(out, 7i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.call = ((out).len() as i64);
    let mut call_entry: i64 = ((out).len() as i64);
    {
        let mut slow_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_le: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_ls: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_nz_w: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv111 = emit_b_placeholder(out); (slow_ne).push(_pv111) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 10i64, 19i64, 88i64);
        ldr_w(out, 10i64, 10i64, 8i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv112 = emit_b_placeholder(out); (slow_hs).push(_pv112) };
        ldr_x(out, 10i64, 19i64, 152i64);
        cmp_x(out, 9i64, 10i64);
        let mut no_intr: i64 = emit_b_placeholder(out);
        ldr_x(out, 11i64, 19i64, 144i64);
        ldrb_idx(out, 12i64, 11i64, 9i64);
        let mut has_intr: i64 = emit_b_placeholder(out);
        let mut after_intr: i64 = ((out).len() as i64);
        patch_b_cond(out, no_intr, 2i64, after_intr);
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        ldrsb_w(out, 10i64, 9i64, 0i64);
        cmp_w_imm(out, 10i64, 2i64);
        let mut not_clos: i64 = emit_b_placeholder(out);
        ldr_w(out, 10i64, 9i64, 16i64);
        ldr_x(out, 11i64, 19i64, 240i64);
        ldr_x(out, 12i64, 19i64, 248i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv113 = emit_b_placeholder(out); (slow_hs).push(_pv113) };
        cmp_imm(out, 28i64, 0i64);
        { let _pv114 = emit_b_placeholder(out); (slow_le).push(_pv114) };
        mov_from_sp(out, 11i64);
        ldr_x(out, 12i64, 19i64, 216i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv115 = emit_b_placeholder(out); (slow_ls).push(_pv115) };
        ldr_x(out, 11i64, 19i64, 72i64);
        cmp_x(out, 10i64, 11i64);
        let mut out_of_table: i64 = emit_b_placeholder(out);
        ldr_x(out, 11i64, 19i64, 64i64);
        ldr_x_idx(out, 16i64, 11i64, 10i64);
        cmp_imm(out, 16i64, 4095i64);
        let mut not_compiled: i64 = emit_b_placeholder(out);
        br_x(out, 16i64);
        { let _a116 = ((out).len() as i64); patch_b_cond(out, not_compiled, 9i64, _a116) };
        cmp_imm(out, 16i64, 1i64);
        { let _pv117 = emit_b_placeholder(out); (slow_eq).push(_pv117) };
        ldr_x(out, 11i64, 19i64, 80i64);
        ldrh_idx(out, 12i64, 11i64, 10i64);
        add_w_imm(out, 12i64, 12i64, 1i64);
        strh_idx(out, 12i64, 11i64, 10i64);
        cmp_w_imm(out, 12i64, 16i64);
        let mut below_warm: i64 = emit_b_placeholder(out);
        { let _a118 = ((out).len() as i64); patch_b_cond(out, out_of_table, 2i64, _a118) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        emit_yield_call(out, 10i64);
        mov_x(out, 16i64, 0i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ldr_x(out, 15i64, 19i64, 256i64);
        let mut compile_err: i64 = emit_b_placeholder(out);
        cmp_imm(out, 16i64, 4095i64);
        let mut already_ran: i64 = emit_b_placeholder(out);
        ldp_x(out, 0i64, 1i64, 19i64, 280i64);
        ldp_x(out, 2i64, 3i64, 19i64, 296i64);
        ldp_x(out, 4i64, 5i64, 19i64, 312i64);
        ldp_x(out, 6i64, 7i64, 19i64, 328i64);
        br_x(out, 16i64);
        { let _a119 = ((out).len() as i64); patch_cbnz_x(out, compile_err, 15i64, _a119) };
        { let _a120 = ((out).len() as i64); patch_b_cond(out, already_ran, 9i64, _a120) };
        ldr_x(out, 0i64, 19i64, 352i64);
        ret_ins(out);
        { let _a121 = ((out).len() as i64); patch_cbnz_w(out, has_intr, 12i64, _a121) };
        let mut intr_is_reduced: i64 = ((bbp_rt::bytes_of(&([crate::compiler_intrinsics::Intrinsic::IsReduced])[..])[(0i64) as usize]) as i64);
        cmp_w_imm(out, 12i64, intr_is_reduced);
        let mut not_is_reduced: i64 = emit_b_placeholder(out);
        cmp_imm(out, 2i64, 1i64);
        let mut ir_noarg: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 11i64, 3i64, 32i64);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        let mut ir_notobj: i64 = emit_b_placeholder(out);
        { let _a123 = b_uncond((after_intr).wrapping_sub(((out).len() as i64))); w32(out, _a123) };
        { let _a_nir = ((out).len() as i64); patch_b_cond(out, not_is_reduced, 1i64, _a_nir) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        mov_x(out, 0i64, 19i64);
        mov_w(out, 1i64, 12i64);
        ldr_x(out, 16i64, 19i64, 536i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut c_intr_ok: i64 = emit_b_placeholder(out);
        ldp_x(out, 0i64, 1i64, 19i64, 280i64);
        ldp_x(out, 2i64, 3i64, 19i64, 296i64);
        ldp_x(out, 4i64, 5i64, 19i64, 312i64);
        ldp_x(out, 6i64, 7i64, 19i64, 328i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        { let _a_cfb = b_uncond((after_intr).wrapping_sub(((out).len() as i64))); w32(out, _a_cfb) };
        { let _a_ci = ((out).len() as i64); patch_b_cond(out, c_intr_ok, 1i64, _a_ci) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
        { let _a124 = ((out).len() as i64); patch_b_cond(out, not_clos, 1i64, _a124) };
        cmp_w_imm(out, 10i64, 4i64);
        { let _pv125 = emit_b_placeholder(out); (slow_ne).push(_pv125) };
        ldr_w(out, 10i64, 9i64, 16i64);
        ldr_w(out, 11i64, 19i64, 640i64);
        cmp_w(out, 10i64, 11i64);
        let mut c_not_isa: i64 = emit_b_placeholder(out);
        cmp_imm(out, 2i64, 1i64);
        let mut isa_noarg: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 11i64, 3i64, 32i64);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        let mut isa_notobj: i64 = emit_b_placeholder(out);
        mov_w(out, 11i64, 3i64);
        ldr_x(out, 12i64, 19i64, 88i64);
        ldr_w(out, 12i64, 12i64, 8i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv127 = emit_b_placeholder(out); (slow_hs).push(_pv127) };
        emit_node_ptr(out, 11i64, 3i64, 12i64);
        ldrsb_w(out, 12i64, 11i64, 0i64);
        cmp_w_imm(out, 12i64, 24i64);
        { let _pv128 = emit_b_placeholder(out); (slow_eq).push(_pv128) };
        cmp_w_imm(out, 12i64, 1i64);
        cset_x(out, 15i64, 0i64);
        emit_boolean(out, 0i64, 15i64);
        ret_ins(out);
        { let _a_nisa = ((out).len() as i64); patch_b_cond(out, c_not_isa, 1i64, _a_nisa) };
        cmp_imm(out, 2i64, 5i64);
        { let _pv126 = emit_b_placeholder(out); (slow_hs).push(_pv126) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        mov_x(out, 7i64, 1i64);
        mov_x(out, 0i64, 19i64);
        mov_w(out, 1i64, 10i64);
        ldr_x(out, 16i64, 19i64, 544i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut c_bi_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 53i64);
        { let _a_cbi = ((out).len() as i64); patch_b_cond(out, c_bi_ok, 1i64, _a_cbi) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
        let mut c_ret_false: i64 = ((out).len() as i64);
        patch_b_cond(out, ir_noarg, 3i64, c_ret_false);
        patch_b_cond(out, ir_notobj, 1i64, c_ret_false);
        patch_b_cond(out, isa_noarg, 3i64, c_ret_false);
        patch_b_cond(out, isa_notobj, 1i64, c_ret_false);
        { let _a129 = crate::value::boolean(false).word; imm64(out, 0i64, _a129) };
        ret_ins(out);
        let mut slow: i64 = ((out).len() as i64);
        patch_b_cond(out, below_warm, 3i64, slow);
        for &p in (slow_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, slow);
        }
        for &p in (slow_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, slow);
        }
        for &p in (slow_le)[..].iter() {
            patch_b_cond(out, p, 13i64, slow);
        }
        for &p in (slow_ls)[..].iter() {
            patch_b_cond(out, p, 9i64, slow);
        }
        for &p in (slow_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, slow);
        }
        for &p in (slow_nz_w)[..].iter() {
            patch_cbnz_w(out, p, 12i64, slow);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        emit_yield_call(out, 8i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.call_method = ((out).len() as i64);
    {
        ldr_x(out, 9i64, 19i64, 176i64);
        cmp_x(out, 0i64, 9i64);
        let mut not_fp_call: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 9i64, 1i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        let mut fp_not_obj: i64 = emit_b_placeholder(out);
        mov_w(out, 9i64, 1i64);
        ldr_x(out, 10i64, 19i64, 88i64);
        ldr_w(out, 10i64, 10i64, 8i64);
        cmp_x(out, 9i64, 10i64);
        let mut fp_oob: i64 = emit_b_placeholder(out);
        emit_node_ptr(out, 9i64, 1i64, 10i64);
        ldrsb_w(out, 10i64, 9i64, 0i64);
        cmp_w_imm(out, 10i64, 2i64);
        let mut fp_not_clos: i64 = emit_b_placeholder(out);
        mov_x(out, 0i64, 1i64);
        let mut zero_args: i64 = emit_b_placeholder(out);
        mov_x(out, 1i64, 3i64);
        sub_imm(out, 2i64, 2i64, 1i64);
        mov_x(out, 3i64, 4i64);
        mov_x(out, 4i64, 5i64);
        mov_x(out, 5i64, 6i64);
        cmp_imm(out, 2i64, 4i64);
        let mut lt4: i64 = emit_b_placeholder(out);
        ldr_x(out, 6i64, 7i64, 0i64);
        add_imm(out, 7i64, 7i64, 8i64);
        { let _a130 = ((out).len() as i64); patch_b_cond(out, lt4, 3i64, _a130) };
        let mut after_unwrap1: i64 = emit_b_placeholder(out);
        { let _a131 = ((out).len() as i64); patch_cbz_x(out, zero_args, 2i64, _a131) };
        { let _a132 = crate::value::js_undefined().word; imm64(out, 1i64, _a132) };
        let mut method_dispatch: i64 = ((out).len() as i64);
        patch_b_cond(out, not_fp_call, 1i64, method_dispatch);
        patch_b_cond(out, fp_not_obj, 1i64, method_dispatch);
        patch_b_cond(out, fp_oob, 2i64, method_dispatch);
        patch_b_cond(out, fp_not_clos, 1i64, method_dispatch);
        patch_b(out, after_unwrap1, method_dispatch);
        let mut slow_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_le: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_ls: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_nz_w: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv133 = emit_b_placeholder(out); (slow_ne).push(_pv133) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 10i64, 19i64, 88i64);
        ldr_w(out, 10i64, 10i64, 8i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv134 = emit_b_placeholder(out); (slow_hs).push(_pv134) };
        ldr_x(out, 10i64, 19i64, 152i64);
        cmp_x(out, 9i64, 10i64);
        let mut no_intr: i64 = emit_b_placeholder(out);
        ldr_x(out, 11i64, 19i64, 144i64);
        ldrb_idx(out, 12i64, 11i64, 9i64);
        let mut m_has_intr: i64 = emit_b_placeholder(out);
        let mut m_after_intr: i64 = ((out).len() as i64);
        patch_b_cond(out, no_intr, 2i64, m_after_intr);
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        ldrsb_w(out, 10i64, 9i64, 0i64);
        cmp_w_imm(out, 10i64, 2i64);
        let mut m_not_clos: i64 = emit_b_placeholder(out);
        ldr_w(out, 10i64, 9i64, 16i64);
        ldr_x(out, 11i64, 19i64, 240i64);
        ldr_x(out, 12i64, 19i64, 248i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv135 = emit_b_placeholder(out); (slow_hs).push(_pv135) };
        cmp_imm(out, 28i64, 0i64);
        { let _pv136 = emit_b_placeholder(out); (slow_le).push(_pv136) };
        mov_from_sp(out, 11i64);
        ldr_x(out, 12i64, 19i64, 216i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv137 = emit_b_placeholder(out); (slow_ls).push(_pv137) };
        ldr_x(out, 11i64, 19i64, 72i64);
        cmp_x(out, 10i64, 11i64);
        let mut out_of_table: i64 = emit_b_placeholder(out);
        ldr_x(out, 11i64, 19i64, 64i64);
        ldr_x_idx(out, 16i64, 11i64, 10i64);
        cmp_imm(out, 16i64, 4095i64);
        let mut not_compiled: i64 = emit_b_placeholder(out);
        br_x(out, 16i64);
        { let _a138 = ((out).len() as i64); patch_b_cond(out, not_compiled, 9i64, _a138) };
        cmp_imm(out, 16i64, 1i64);
        { let _pv139 = emit_b_placeholder(out); (slow_eq).push(_pv139) };
        ldr_x(out, 11i64, 19i64, 80i64);
        ldrh_idx(out, 12i64, 11i64, 10i64);
        add_w_imm(out, 12i64, 12i64, 1i64);
        strh_idx(out, 12i64, 11i64, 10i64);
        cmp_w_imm(out, 12i64, 16i64);
        let mut below_warm: i64 = emit_b_placeholder(out);
        { let _a140 = ((out).len() as i64); patch_b_cond(out, out_of_table, 2i64, _a140) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        emit_yield_call(out, 52i64);
        mov_x(out, 16i64, 0i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ldr_x(out, 15i64, 19i64, 256i64);
        let mut compile_err: i64 = emit_b_placeholder(out);
        cmp_imm(out, 16i64, 4095i64);
        let mut already_ran: i64 = emit_b_placeholder(out);
        ldp_x(out, 0i64, 1i64, 19i64, 280i64);
        ldp_x(out, 2i64, 3i64, 19i64, 296i64);
        ldp_x(out, 4i64, 5i64, 19i64, 312i64);
        ldp_x(out, 6i64, 7i64, 19i64, 328i64);
        br_x(out, 16i64);
        { let _a141 = ((out).len() as i64); patch_cbnz_x(out, compile_err, 15i64, _a141) };
        { let _a142 = ((out).len() as i64); patch_b_cond(out, already_ran, 9i64, _a142) };
        ldr_x(out, 0i64, 19i64, 352i64);
        ret_ins(out);
        { let _a143 = ((out).len() as i64); patch_cbnz_w(out, m_has_intr, 12i64, _a143) };
        let mut m_intr_is_reduced: i64 = ((bbp_rt::bytes_of(&([crate::compiler_intrinsics::Intrinsic::IsReduced])[..])[(0i64) as usize]) as i64);
        cmp_w_imm(out, 12i64, m_intr_is_reduced);
        let mut m_not_is_reduced: i64 = emit_b_placeholder(out);
        cmp_imm(out, 2i64, 1i64);
        let mut m_ir_noarg: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 11i64, 3i64, 32i64);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        let mut m_ir_notobj: i64 = emit_b_placeholder(out);
        { let _a145 = b_uncond((m_after_intr).wrapping_sub(((out).len() as i64))); w32(out, _a145) };
        { let _a_mnir = ((out).len() as i64); patch_b_cond(out, m_not_is_reduced, 1i64, _a_mnir) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        mov_x(out, 0i64, 19i64);
        mov_w(out, 1i64, 12i64);
        ldr_x(out, 16i64, 19i64, 536i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut m_intr_ok: i64 = emit_b_placeholder(out);
        ldp_x(out, 0i64, 1i64, 19i64, 280i64);
        ldp_x(out, 2i64, 3i64, 19i64, 296i64);
        ldp_x(out, 4i64, 5i64, 19i64, 312i64);
        ldp_x(out, 6i64, 7i64, 19i64, 328i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        { let _a_mfb = b_uncond((m_after_intr).wrapping_sub(((out).len() as i64))); w32(out, _a_mfb) };
        { let _a_mi = ((out).len() as i64); patch_b_cond(out, m_intr_ok, 1i64, _a_mi) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
        let mut m_ret_false: i64 = ((out).len() as i64);
        patch_b_cond(out, m_ir_noarg, 3i64, m_ret_false);
        patch_b_cond(out, m_ir_notobj, 1i64, m_ret_false);
        { let _a146 = crate::value::boolean(false).word; imm64(out, 0i64, _a146) };
        ret_ins(out);
        { let _a147 = ((out).len() as i64); patch_b_cond(out, m_not_clos, 1i64, _a147) };
        cmp_w_imm(out, 10i64, 4i64);
        { let _pv148 = emit_b_placeholder(out); (slow_ne).push(_pv148) };
        ldr_w(out, 10i64, 9i64, 16i64);
        let mut bi_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut bi_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut bi_hi: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut bi_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        ldr_w(out, 11i64, 19i64, 752i64);
        cmp_w(out, 10i64, 11i64);
        let mut not_apply: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 11i64, 1i64, 32i64);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        { let _p = emit_b_placeholder(out); (bi_ne).push(_p) };
        mov_w(out, 11i64, 1i64);
        ldr_x(out, 12i64, 19i64, 88i64);
        ldr_w(out, 12i64, 12i64, 8i64);
        cmp_x(out, 11i64, 12i64);
        { let _p = emit_b_placeholder(out); (bi_hs).push(_p) };
        emit_node_ptr(out, 11i64, 1i64, 12i64);
        ldrsb_w(out, 12i64, 11i64, 0i64);
        cmp_w_imm(out, 12i64, 2i64);
        { let _p = emit_b_placeholder(out); (bi_ne).push(_p) };
        cmp_imm(out, 2i64, 2i64);
        let mut ap_argc_ne2: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 11i64, 4i64, 32i64);
        imm32(out, 12i64, 4293918723i64);
        cmp_w(out, 11i64, 12i64);
        let mut ap_empty_a: i64 = emit_b_placeholder(out);
        imm32(out, 12i64, 4293918724i64);
        cmp_w(out, 11i64, 12i64);
        let mut ap_empty_b: i64 = emit_b_placeholder(out);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        { let _p = emit_b_placeholder(out); (bi_ne).push(_p) };
        mov_w(out, 11i64, 4i64);
        ldr_x(out, 12i64, 19i64, 88i64);
        ldr_w(out, 12i64, 12i64, 8i64);
        cmp_x(out, 11i64, 12i64);
        { let _p = emit_b_placeholder(out); (bi_hs).push(_p) };
        emit_node_ptr(out, 11i64, 4i64, 12i64);
        ldrsb_w(out, 12i64, 11i64, 0i64);
        cmp_w_imm(out, 12i64, 1i64);
        { let _p = emit_b_placeholder(out); (bi_ne).push(_p) };
        ldrb(out, 12i64, 11i64, 1i64);
        movz_w(out, 13i64, 1i64, 0i64);
        tst_w(out, 12i64, 13i64);
        { let _p = emit_b_placeholder(out); (bi_ne).push(_p) };
        ldr_w(out, 12i64, 11i64, 16i64);
        movz_w(out, 13i64, 16i64, 0i64);
        tst_w(out, 12i64, 13i64);
        { let _p = emit_b_placeholder(out); (bi_ne).push(_p) };
        ldr_w(out, 12i64, 11i64, 20i64);
        cmp_w_imm(out, 12i64, 4i64);
        { let _p = emit_b_placeholder(out); (bi_hi).push(_p) };
        ldr_w(out, 13i64, 11i64, 28i64);
        cmp_w(out, 12i64, 13i64);
        { let _p = emit_b_placeholder(out); (bi_hi).push(_p) };
        ldr_w(out, 13i64, 11i64, 24i64);
        add_x(out, 11i64, 21i64, 13i64, 3i64);
        let mut ap_eq0: i64 = emit_b_placeholder(out);
        ldr_x(out, 13i64, 11i64, 0i64);
        lsr_x_imm(out, 9i64, 13i64, 32i64);
        imm32(out, 17i64, 4293918721i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        imm32(out, 17i64, 4293918722i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        cmp_w_imm(out, 12i64, 1i64);
        let mut ap_done1: i64 = emit_b_placeholder(out);
        ldr_x(out, 14i64, 11i64, 8i64);
        lsr_x_imm(out, 9i64, 14i64, 32i64);
        imm32(out, 17i64, 4293918721i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        imm32(out, 17i64, 4293918722i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        cmp_w_imm(out, 12i64, 2i64);
        let mut ap_done2: i64 = emit_b_placeholder(out);
        ldr_x(out, 15i64, 11i64, 16i64);
        lsr_x_imm(out, 9i64, 15i64, 32i64);
        imm32(out, 17i64, 4293918721i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        imm32(out, 17i64, 4293918722i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        cmp_w_imm(out, 12i64, 3i64);
        let mut ap_done3: i64 = emit_b_placeholder(out);
        ldr_x(out, 16i64, 11i64, 24i64);
        lsr_x_imm(out, 9i64, 16i64, 32i64);
        imm32(out, 17i64, 4293918721i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        imm32(out, 17i64, 4293918722i64);
        cmp_w(out, 9i64, 17i64);
        { let _p = emit_b_placeholder(out); (bi_eq).push(_p) };
        let mut ap_go: i64 = ((out).len() as i64);
        patch_b_cond(out, ap_done1, 0i64, ap_go);
        patch_b_cond(out, ap_done2, 0i64, ap_go);
        patch_b_cond(out, ap_done3, 0i64, ap_go);
        mov_x(out, 0i64, 1i64);
        mov_x(out, 1i64, 3i64);
        mov_w(out, 2i64, 12i64);
        mov_x(out, 3i64, 13i64);
        mov_x(out, 4i64, 14i64);
        mov_x(out, 5i64, 15i64);
        mov_x(out, 6i64, 16i64);
        movz_x(out, 7i64, 0i64, 0i64);
        { let _a_ap = b_uncond((method_dispatch).wrapping_sub(((out).len() as i64))); w32(out, _a_ap) };
        { let _a_ane2 = ((out).len() as i64); patch_b_cond(out, ap_argc_ne2, 1i64, _a_ane2) };
        cmp_imm(out, 2i64, 1i64);
        { let _p = emit_b_placeholder(out); (bi_hi).push(_p) };
        let mut ap_argc_is1: i64 = emit_b_placeholder(out);
        mov_x(out, 0i64, 1i64);
        { let _a_au = crate::value::js_undefined().word; imm64(out, 1i64, _a_au) };
        movz_x(out, 2i64, 0i64, 0i64);
        movz_x(out, 7i64, 0i64, 0i64);
        { let _a_ap0 = b_uncond((method_dispatch).wrapping_sub(((out).len() as i64))); w32(out, _a_ap0) };
        let mut ap_zero_this: i64 = ((out).len() as i64);
        patch_b_cond(out, ap_argc_is1, 0i64, ap_zero_this);
        patch_b_cond(out, ap_empty_a, 0i64, ap_zero_this);
        patch_b_cond(out, ap_empty_b, 0i64, ap_zero_this);
        patch_cbz_w(out, ap_eq0, 12i64, ap_zero_this);
        mov_x(out, 0i64, 1i64);
        mov_x(out, 1i64, 3i64);
        movz_x(out, 2i64, 0i64, 0i64);
        movz_x(out, 7i64, 0i64, 0i64);
        { let _a_ap1 = b_uncond((method_dispatch).wrapping_sub(((out).len() as i64))); w32(out, _a_ap1) };
        { let _a_na = ((out).len() as i64); patch_b_cond(out, not_apply, 1i64, _a_na) };
        ldr_w(out, 11i64, 19i64, 648i64);
        cmp_w(out, 10i64, 11i64);
        let mut not_push: i64 = emit_b_placeholder(out);
        cmp_imm(out, 2i64, 1i64);
        { let _pv149 = emit_b_placeholder(out); (bi_ne).push(_pv149) };
        lsr_x_imm(out, 11i64, 1i64, 32i64);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        { let _pv150 = emit_b_placeholder(out); (slow_ne).push(_pv150) };
        mov_w(out, 11i64, 1i64);
        ldr_x(out, 12i64, 19i64, 192i64);
        cmp_x(out, 11i64, 12i64);
        let mut push_ro: i64 = emit_b_placeholder(out);
        ldr_x(out, 12i64, 19i64, 88i64);
        ldr_w(out, 12i64, 12i64, 8i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv151 = emit_b_placeholder(out); (slow_hs).push(_pv151) };
        ldr_x(out, 12i64, 19i64, 208i64);
        cmp_x(out, 11i64, 12i64);
        let mut p_skip_w: i64 = emit_b_placeholder(out);
        ldr_x(out, 12i64, 19i64, 200i64);
        lsr_x_imm(out, 13i64, 11i64, 6i64);
        ldr_x_idx(out, 14i64, 12i64, 13i64);
        and_x_low6(out, 13i64, 11i64);
        movz_x(out, 15i64, 1i64, 0i64);
        lsl_x_reg(out, 15i64, 15i64, 13i64);
        tst_x(out, 14i64, 15i64);
        { let _pv152 = emit_b_placeholder(out); (slow_ne).push(_pv152) };
        { let _a153 = ((out).len() as i64); patch_b_cond(out, p_skip_w, 2i64, _a153) };
        emit_node_ptr(out, 11i64, 1i64, 12i64);
        ldrsb_w(out, 12i64, 11i64, 0i64);
        cmp_w_imm(out, 12i64, 1i64);
        { let _pv154 = emit_b_placeholder(out); (slow_ne).push(_pv154) };
        ldr_x(out, 12i64, 19i64, 616i64);
        cmp_imm(out, 12i64, 0i64);
        { let _pv155 = emit_b_placeholder(out); (slow_eq).push(_pv155) };
        ldr_w(out, 12i64, 11i64, 16i64);
        cmp_w_imm(out, 12i64, 0i64);
        { let _pv156 = emit_b_placeholder(out); (slow_ne).push(_pv156) };
        ldrb(out, 12i64, 11i64, 1i64);
        movz_w(out, 13i64, 53i64, 0i64);
        tst_w(out, 12i64, 13i64);
        { let _pv157 = emit_b_placeholder(out); (slow_ne).push(_pv157) };
        ldr_w(out, 12i64, 11i64, 20i64);
        ldr_w(out, 13i64, 11i64, 28i64);
        cmp_w(out, 12i64, 13i64);
        let mut p_need_alloc: i64 = emit_b_placeholder(out);
        ldr_w(out, 14i64, 11i64, 24i64);
        add_x(out, 14i64, 14i64, 12i64, 0i64);
        str_x_idx(out, 3i64, 21i64, 14i64);
        add_w_imm(out, 12i64, 12i64, 1i64);
        str_w(out, 12i64, 11i64, 20i64);
        ucvtf_d_w(out, 0i64, 12i64);
        fmov_x_d(out, 0i64, 0i64);
        ret_ins(out);
        { let _a158 = ((out).len() as i64); patch_b_cond(out, p_need_alloc, 2i64, _a158) };
        orr_w(out, 14i64, 12i64, 13i64, 0i64);
        let mut p_not_fresh: i64 = emit_b_placeholder(out);
        ldr_x(out, 12i64, 19i64, 112i64);
        ldr_w(out, 13i64, 12i64, 8i64);
        add_imm(out, 14i64, 13i64, 4i64);
        ldr_x(out, 15i64, 19i64, 128i64);
        cmp_x(out, 14i64, 15i64);
        let mut p_vlim: i64 = emit_b_placeholder(out);
        str_x_idx(out, 3i64, 21i64, 13i64);
        { let _a159 = crate::value::js_hole().word; imm64(out, 15i64, _a159) };
        add_x(out, 16i64, 21i64, 13i64, 3i64);
        stp_x(out, 15i64, 15i64, 16i64, 8i64);
        str_x(out, 15i64, 16i64, 24i64);
        str_w(out, 14i64, 12i64, 8i64);
        str_w(out, 13i64, 11i64, 24i64);
        movz_w(out, 14i64, 4i64, 0i64);
        str_w(out, 14i64, 11i64, 28i64);
        movz_w(out, 14i64, 1i64, 0i64);
        str_w(out, 14i64, 11i64, 20i64);
        imm64(out, 0i64, 4607182418800017408u64);
        ret_ins(out);
        { let _a160 = ((out).len() as i64); patch_b_cond(out, not_push, 1i64, _a160) };
        ldr_w(out, 11i64, 19i64, 656i64);
        cmp_w(out, 10i64, 11i64);
        let mut not_pop: i64 = emit_b_placeholder(out);
        cmp_imm(out, 2i64, 0i64);
        { let _pv161 = emit_b_placeholder(out); (bi_ne).push(_pv161) };
        lsr_x_imm(out, 11i64, 1i64, 32i64);
        imm32(out, 12i64, 4293918728i64);
        cmp_w(out, 11i64, 12i64);
        { let _pv162 = emit_b_placeholder(out); (slow_ne).push(_pv162) };
        mov_w(out, 11i64, 1i64);
        ldr_x(out, 12i64, 19i64, 192i64);
        cmp_x(out, 11i64, 12i64);
        let mut pop_ro: i64 = emit_b_placeholder(out);
        ldr_x(out, 12i64, 19i64, 88i64);
        ldr_w(out, 12i64, 12i64, 8i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv163 = emit_b_placeholder(out); (slow_hs).push(_pv163) };
        ldr_x(out, 12i64, 19i64, 208i64);
        cmp_x(out, 11i64, 12i64);
        let mut pop_skip_w: i64 = emit_b_placeholder(out);
        ldr_x(out, 12i64, 19i64, 200i64);
        lsr_x_imm(out, 13i64, 11i64, 6i64);
        ldr_x_idx(out, 14i64, 12i64, 13i64);
        and_x_low6(out, 13i64, 11i64);
        movz_x(out, 15i64, 1i64, 0i64);
        lsl_x_reg(out, 15i64, 15i64, 13i64);
        tst_x(out, 14i64, 15i64);
        { let _pv164 = emit_b_placeholder(out); (slow_ne).push(_pv164) };
        { let _a165 = ((out).len() as i64); patch_b_cond(out, pop_skip_w, 2i64, _a165) };
        emit_node_ptr(out, 11i64, 1i64, 12i64);
        ldrsb_w(out, 12i64, 11i64, 0i64);
        cmp_w_imm(out, 12i64, 1i64);
        { let _pv166 = emit_b_placeholder(out); (slow_ne).push(_pv166) };
        ldr_x(out, 12i64, 19i64, 616i64);
        cmp_imm(out, 12i64, 0i64);
        { let _pv167 = emit_b_placeholder(out); (slow_eq).push(_pv167) };
        ldr_w(out, 12i64, 11i64, 16i64);
        cmp_w_imm(out, 12i64, 0i64);
        { let _pv168 = emit_b_placeholder(out); (slow_ne).push(_pv168) };
        ldrb(out, 12i64, 11i64, 1i64);
        movz_w(out, 13i64, 53i64, 0i64);
        tst_w(out, 12i64, 13i64);
        { let _pv169 = emit_b_placeholder(out); (slow_ne).push(_pv169) };
        ldr_w(out, 12i64, 11i64, 20i64);
        let mut pop_empty: i64 = emit_b_placeholder(out);
        sub_imm(out, 12i64, 12i64, 1i64);
        ldr_w(out, 13i64, 11i64, 28i64);
        cmp_w(out, 12i64, 13i64);
        { let _pv170 = emit_b_placeholder(out); (slow_hs).push(_pv170) };
        ldr_w(out, 14i64, 11i64, 24i64);
        add_x(out, 14i64, 14i64, 12i64, 0i64);
        ldr_x_idx(out, 15i64, 21i64, 14i64);
        lsr_x_imm(out, 16i64, 15i64, 32i64);
        imm32(out, 13i64, 4293918721i64);
        cmp_w(out, 16i64, 13i64);
        { let _pv171 = emit_b_placeholder(out); (slow_eq).push(_pv171) };
        imm32(out, 13i64, 4293918722i64);
        cmp_w(out, 16i64, 13i64);
        { let _pv172 = emit_b_placeholder(out); (slow_eq).push(_pv172) };
        { let _a173 = crate::value::js_hole().word; imm64(out, 13i64, _a173) };
        str_x_idx(out, 13i64, 21i64, 14i64);
        str_w(out, 12i64, 11i64, 20i64);
        mov_x(out, 0i64, 15i64);
        ret_ins(out);
        { let _a174 = ((out).len() as i64); patch_cbz_w(out, pop_empty, 12i64, _a174) };
        { let _a175 = crate::value::js_undefined().word; imm64(out, 0i64, _a175) };
        ret_ins(out);
        { let _a176 = ((out).len() as i64); patch_b_cond(out, not_pop, 1i64, _a176) };
        ldr_w(out, 11i64, 19i64, 664i64);
        cmp_w(out, 10i64, 11i64);
        let mut m_not_cca: i64 = emit_b_placeholder(out);
        cmp_imm(out, 2i64, 1i64);
        { let _pv178 = emit_b_placeholder(out); (bi_ne).push(_pv178) };
        lsr_x_imm(out, 11i64, 1i64, 32i64);
        imm32(out, 12i64, 4293918727i64);
        cmp_w(out, 11i64, 12i64);
        { let _pv179 = emit_b_placeholder(out); (bi_ne).push(_pv179) };
        cmp_x(out, 3i64, 27i64);
        { let _pv180 = emit_b_placeholder(out); (bi_hs).push(_pv180) };
        fmov_d_x(out, 0i64, 3i64);
        fcvtzs_w_d(out, 13i64, 0i64);
        ucvtf_d_w(out, 1i64, 13i64);
        fcmp_d(out, 0i64, 1i64);
        { let _pv181 = emit_b_placeholder(out); (bi_ne).push(_pv181) };
        mov_w(out, 11i64, 1i64);
        ldr_x(out, 12i64, 19i64, 592i64);
        cmp_x(out, 11i64, 12i64);
        { let _pv182 = emit_b_placeholder(out); (bi_hs).push(_pv182) };
        add_x(out, 11i64, 11i64, 11i64, 1i64);
        ldr_x(out, 12i64, 19i64, 584i64);
        add_x(out, 11i64, 12i64, 11i64, 2i64);
        ldrb(out, 12i64, 11i64, 8i64);
        let mut cca_wide: i64 = emit_b_placeholder(out);
        ldr_w(out, 12i64, 11i64, 4i64);
        cmp_w(out, 13i64, 12i64);
        { let _pv183 = emit_b_placeholder(out); (bi_hs).push(_pv183) };
        ldr_w(out, 12i64, 11i64, 0i64);
        add_x(out, 12i64, 12i64, 13i64, 0i64);
        ldr_x(out, 11i64, 19i64, 600i64);
        ldrb_idx(out, 12i64, 11i64, 12i64);
        ucvtf_d_w(out, 0i64, 12i64);
        fmov_x_d(out, 0i64, 0i64);
        ret_ins(out);
        let mut m_direct_bi: i64 = ((out).len() as i64);
        patch_b_cond(out, m_not_cca, 1i64, m_direct_bi);
        patch_cbnz_w(out, p_not_fresh, 14i64, m_direct_bi);
        patch_b_cond(out, p_vlim, 8i64, m_direct_bi);
        patch_cbnz_w(out, cca_wide, 12i64, m_direct_bi);
        for &p in (bi_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, m_direct_bi);
        }
        for &p in (bi_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, m_direct_bi);
        }
        for &p in (bi_hi)[..].iter() {
            patch_b_cond(out, p, 8i64, m_direct_bi);
        }
        for &p in (bi_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, m_direct_bi);
        }
        cmp_imm(out, 2i64, 5i64);
        { let _pv177 = emit_b_placeholder(out); (slow_hs).push(_pv177) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        mov_x(out, 7i64, 1i64);
        mov_x(out, 0i64, 19i64);
        movz_x(out, 1i64, 1i64, 2i64);
        orr_x(out, 1i64, 10i64, 1i64, 0i64);
        ldr_x(out, 16i64, 19i64, 544i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut m_bi_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 54i64);
        { let _a_mbi = ((out).len() as i64); patch_b_cond(out, m_bi_ok, 1i64, _a_mbi) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
        let mut slow: i64 = ((out).len() as i64);
        patch_b_cond(out, push_ro, 11i64, slow);
        patch_b_cond(out, pop_ro, 11i64, slow);
        patch_b_cond(out, below_warm, 3i64, slow);
        for &p in (slow_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, slow);
        }
        for &p in (slow_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, slow);
        }
        for &p in (slow_le)[..].iter() {
            patch_b_cond(out, p, 13i64, slow);
        }
        for &p in (slow_ls)[..].iter() {
            patch_b_cond(out, p, 9i64, slow);
        }
        for &p in (slow_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, slow);
        }
        for &p in (slow_nz_w)[..].iter() {
            patch_cbnz_w(out, p, 12i64, slow);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        stp_x(out, 2i64, 3i64, 19i64, 296i64);
        stp_x(out, 4i64, 5i64, 19i64, 312i64);
        stp_x(out, 6i64, 7i64, 19i64, 328i64);
        emit_yield_call(out, 9i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.strict_eq = ((out).len() as i64);
    {
        cmp_x(out, 0i64, 27i64);
        let mut a_not_num: i64 = emit_b_placeholder(out);
        cmp_x(out, 1i64, 27i64);
        let mut b_not_num: i64 = emit_b_placeholder(out);
        fmov_d_x(out, 0i64, 0i64);
        fmov_d_x(out, 1i64, 1i64);
        fcmp_d(out, 0i64, 1i64);
        cset_x(out, 0i64, 0i64);
        ret_ins(out);
        { let _a184 = ((out).len() as i64); patch_b_cond(out, b_not_num, 2i64, _a184) };
        movz_x(out, 0i64, 0i64, 0i64);
        ret_ins(out);
        { let _a185 = ((out).len() as i64); patch_b_cond(out, a_not_num, 2i64, _a185) };
        cmp_x(out, 0i64, 1i64);
        let mut not_same: i64 = emit_b_placeholder(out);
        movz_x(out, 0i64, 1i64, 0i64);
        ret_ins(out);
        { let _a186 = ((out).len() as i64); patch_b_cond(out, not_same, 1i64, _a186) };
        cmp_x(out, 1i64, 27i64);
        let mut ret_false1: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        lsr_x_imm(out, 10i64, 1i64, 32i64);
        cmp_w(out, 9i64, 10i64);
        let mut ret_false2: i64 = emit_b_placeholder(out);
        imm32(out, 11i64, 4293918727i64);
        cmp_w(out, 9i64, 11i64);
        let mut is_str: i64 = emit_b_placeholder(out);
        imm32(out, 11i64, 4293918730i64);
        cmp_w(out, 9i64, 11i64);
        let mut slow2: i64 = emit_b_placeholder(out);
        imm32(out, 11i64, 4293918728i64);
        cmp_w(out, 9i64, 11i64);
        let mut ret_false3: i64 = emit_b_placeholder(out);
        emit_node_ptr(out, 11i64, 0i64, 12i64);
        ldrsb_w(out, 13i64, 11i64, 0i64);
        cmp_w_imm(out, 13i64, 10i64);
        let mut ret_false4: i64 = emit_b_placeholder(out);
        emit_node_ptr(out, 11i64, 1i64, 12i64);
        ldrsb_w(out, 13i64, 11i64, 0i64);
        cmp_w_imm(out, 13i64, 10i64);
        let mut slow3: i64 = emit_b_placeholder(out);
        let mut ret_false: i64 = ((out).len() as i64);
        patch_b_cond(out, ret_false1, 3i64, ret_false);
        patch_b_cond(out, ret_false2, 1i64, ret_false);
        patch_b_cond(out, ret_false3, 1i64, ret_false);
        patch_b_cond(out, ret_false4, 1i64, ret_false);
        movz_x(out, 0i64, 0i64, 0i64);
        ret_ins(out);
        { let _a187 = ((out).len() as i64); patch_b_cond(out, is_str, 0i64, _a187) };
        mov_w(out, 9i64, 0i64);
        mov_w(out, 10i64, 1i64);
        ldr_x(out, 11i64, 19i64, 592i64);
        cmp_x(out, 9i64, 11i64);
        let mut slow_s1: i64 = emit_b_placeholder(out);
        cmp_x(out, 10i64, 11i64);
        let mut slow_s2: i64 = emit_b_placeholder(out);
        ldr_x(out, 11i64, 19i64, 584i64);
        add_x(out, 9i64, 9i64, 9i64, 1i64);
        add_x(out, 9i64, 11i64, 9i64, 2i64);
        add_x(out, 10i64, 10i64, 10i64, 1i64);
        add_x(out, 10i64, 11i64, 10i64, 2i64);
        ldr_w(out, 12i64, 9i64, 4i64);
        ldr_w(out, 13i64, 10i64, 4i64);
        cmp_w(out, 12i64, 13i64);
        { let _a188 = b_cond((ret_false).wrapping_sub(((out).len() as i64)), 1i64); w32(out, _a188) };
        ldrb(out, 13i64, 9i64, 8i64);
        ldrb(out, 14i64, 10i64, 8i64);
        cmp_w(out, 13i64, 14i64);
        { let _a189 = b_cond((ret_false).wrapping_sub(((out).len() as i64)), 1i64); w32(out, _a189) };
        let mut slow_wide: i64 = emit_b_placeholder(out);
        let mut str_eq_true: i64 = emit_b_placeholder(out);
        ldr_w(out, 13i64, 9i64, 0i64);
        ldr_w(out, 14i64, 10i64, 0i64);
        ldr_x(out, 11i64, 19i64, 600i64);
        add_x(out, 13i64, 11i64, 13i64, 0i64);
        add_x(out, 14i64, 11i64, 14i64, 0i64);
        movz_x(out, 15i64, 0i64, 0i64);
        let mut cmp_loop: i64 = ((out).len() as i64);
        ldrb_idx(out, 9i64, 13i64, 15i64);
        ldrb_idx(out, 10i64, 14i64, 15i64);
        cmp_w(out, 9i64, 10i64);
        { let _a190 = b_cond((ret_false).wrapping_sub(((out).len() as i64)), 1i64); w32(out, _a190) };
        add_imm(out, 15i64, 15i64, 1i64);
        cmp_x(out, 15i64, 12i64);
        { let _a191 = b_cond((cmp_loop).wrapping_sub(((out).len() as i64)), 3i64); w32(out, _a191) };
        { let _a192 = ((out).len() as i64); patch_cbz_w(out, str_eq_true, 12i64, _a192) };
        movz_x(out, 0i64, 1i64, 0i64);
        ret_ins(out);
        let mut slow: i64 = ((out).len() as i64);
        patch_b_cond(out, slow_s1, 2i64, slow);
        patch_b_cond(out, slow_s2, 2i64, slow);
        patch_cbnz_w(out, slow_wide, 13i64, slow);
        patch_b_cond(out, slow2, 0i64, slow);
        patch_b_cond(out, slow3, 0i64, slow);
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        emit_yield_call(out, 11i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.truthy = ((out).len() as i64);
    {
        cmp_x(out, 0i64, 27i64);
        let mut is_num: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        let mut not_obj: i64 = emit_b_placeholder(out);
        movz_x(out, 0i64, 1i64, 0i64);
        ret_ins(out);
        { let _a193 = ((out).len() as i64); patch_b_cond(out, not_obj, 1i64, _a193) };
        imm32(out, 10i64, 4293918725i64);
        cmp_w(out, 9i64, 10i64);
        let mut not_bool: i64 = emit_b_placeholder(out);
        and_x_1(out, 0i64, 0i64);
        ret_ins(out);
        { let _a194 = ((out).len() as i64); patch_b_cond(out, not_bool, 1i64, _a194) };
        imm32(out, 10i64, 4293918723i64);
        cmp_w(out, 9i64, 10i64);
        let mut is_f1: i64 = emit_b_placeholder(out);
        imm32(out, 10i64, 4293918724i64);
        cmp_w(out, 9i64, 10i64);
        let mut is_f2: i64 = emit_b_placeholder(out);
        imm32(out, 10i64, 4293918727i64);
        cmp_w(out, 9i64, 10i64);
        let mut not_str: i64 = emit_b_placeholder(out);
        mov_w(out, 10i64, 0i64);
        ldr_x(out, 11i64, 19i64, 592i64);
        cmp_x(out, 10i64, 11i64);
        let mut str_slow: i64 = emit_b_placeholder(out);
        add_x(out, 10i64, 10i64, 10i64, 1i64);
        ldr_x(out, 11i64, 19i64, 584i64);
        add_x(out, 10i64, 11i64, 10i64, 2i64);
        ldr_w(out, 10i64, 10i64, 4i64);
        cmp_w_imm(out, 10i64, 0i64);
        cset_x(out, 0i64, 1i64);
        ret_ins(out);
        { let _a195 = ((out).len() as i64); patch_b_cond(out, not_str, 1i64, _a195) };
        imm32(out, 10i64, 4293918729i64);
        cmp_w(out, 9i64, 10i64);
        let mut is_t1: i64 = emit_b_placeholder(out);
        { let _a196 = ((out).len() as i64); patch_b_cond(out, str_slow, 2i64, _a196) };
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        str_x(out, 0i64, 19i64, 280i64);
        emit_yield_call(out, 12i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
        { let _a197 = ((out).len() as i64); patch_b_cond(out, is_num, 3i64, _a197) };
        fmov_d_x(out, 0i64, 0i64);
        fcmp_d_zero(out, 0i64);
        let mut n_zero: i64 = emit_b_placeholder(out);
        let mut n_nan: i64 = emit_b_placeholder(out);
        { let _a198 = ((out).len() as i64); patch_b_cond(out, is_t1, 0i64, _a198) };
        movz_x(out, 0i64, 1i64, 0i64);
        ret_ins(out);
        let mut ret_f: i64 = ((out).len() as i64);
        patch_b_cond(out, is_f1, 0i64, ret_f);
        patch_b_cond(out, is_f2, 0i64, ret_f);
        patch_b_cond(out, n_zero, 0i64, ret_f);
        patch_b_cond(out, n_nan, 6i64, ret_f);
        movz_x(out, 0i64, 0i64, 0i64);
        ret_ins(out);
    }
    align16(out);
    s.typeof_op = ((out).len() as i64);
    {
        cmp_x(out, 0i64, 27i64);
        let mut not_num: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 496i64);
        ret_ins(out);
        { let _a199 = ((out).len() as i64); patch_b_cond(out, not_num, 2i64, _a199) };
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918723i64);
        cmp_w(out, 9i64, 10i64);
        let mut n1: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 472i64);
        ret_ins(out);
        { let _a200 = ((out).len() as i64); patch_b_cond(out, n1, 1i64, _a200) };
        imm32(out, 10i64, 4293918724i64);
        cmp_w(out, 9i64, 10i64);
        let mut n2: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 480i64);
        ret_ins(out);
        { let _a201 = ((out).len() as i64); patch_b_cond(out, n2, 1i64, _a201) };
        imm32(out, 10i64, 4293918725i64);
        cmp_w(out, 9i64, 10i64);
        let mut n3: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 488i64);
        ret_ins(out);
        { let _a202 = ((out).len() as i64); patch_b_cond(out, n3, 1i64, _a202) };
        imm32(out, 10i64, 4293918727i64);
        cmp_w(out, 9i64, 10i64);
        let mut n4: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 504i64);
        ret_ins(out);
        { let _a203 = ((out).len() as i64); patch_b_cond(out, n4, 1i64, _a203) };
        imm32(out, 10i64, 4293918729i64);
        cmp_w(out, 9i64, 10i64);
        let mut n5: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 512i64);
        ret_ins(out);
        { let _a204 = ((out).len() as i64); patch_b_cond(out, n5, 1i64, _a204) };
        imm32(out, 10i64, 4293918730i64);
        cmp_w(out, 9i64, 10i64);
        let mut n6: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 520i64);
        ret_ins(out);
        { let _a205 = ((out).len() as i64); patch_b_cond(out, n6, 1i64, _a205) };
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        let mut slow1: i64 = emit_b_placeholder(out);
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        ldrsb_w(out, 10i64, 9i64, 0i64);
        cmp_w_imm(out, 10i64, 2i64);
        let mut fn1: i64 = emit_b_placeholder(out);
        cmp_w_imm(out, 10i64, 4i64);
        let mut fn2: i64 = emit_b_placeholder(out);
        cmp_w_imm(out, 10i64, 25i64);
        let mut fn3: i64 = emit_b_placeholder(out);
        cmp_w_imm(out, 10i64, 24i64);
        let mut slow2: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 480i64);
        ret_ins(out);
        let mut is_fn: i64 = ((out).len() as i64);
        patch_b_cond(out, fn1, 0i64, is_fn);
        patch_b_cond(out, fn2, 0i64, is_fn);
        patch_b_cond(out, fn3, 0i64, is_fn);
        ldr_x(out, 0i64, 19i64, 528i64);
        ret_ins(out);
        let mut slow: i64 = ((out).len() as i64);
        patch_b_cond(out, slow1, 1i64, slow);
        patch_b_cond(out, slow2, 0i64, slow);
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        str_x(out, 0i64, 19i64, 280i64);
        emit_yield_call(out, 13i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.binary_slow = ((out).len() as i64);
    {
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        str_x(out, 2i64, 19i64, 296i64);
        mov_x(out, 3i64, 2i64);
        mov_x(out, 2i64, 1i64);
        mov_x(out, 1i64, 0i64);
        mov_x(out, 0i64, 19i64);
        ldr_x(out, 16i64, 19i64, 680i64);
        blr_x(out, 16i64);
        ldp_x(out, 20i64, 21i64, 19i64, 32i64);
        ldp_x(out, 22i64, 23i64, 19i64, 48i64);
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918722i64);
        cmp_w(out, 9i64, 10i64);
        let mut bs_ok: i64 = emit_b_placeholder(out);
        emit_yield_call(out, 14i64);
        { let _a_bs = ((out).len() as i64); patch_b_cond(out, bs_ok, 1i64, _a_bs) };
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.append = ((out).len() as i64);
    {
        let mut slow_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_lt: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut slow_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv206 = emit_b_placeholder(out); (slow_ne).push(_pv206) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 10i64, 19i64, 192i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv207 = emit_b_placeholder(out); (slow_lt).push(_pv207) };
        ldr_x(out, 10i64, 19i64, 88i64);
        ldr_w(out, 10i64, 10i64, 8i64);
        cmp_x(out, 9i64, 10i64);
        { let _pv208 = emit_b_placeholder(out); (slow_hs).push(_pv208) };
        ldr_x(out, 10i64, 19i64, 208i64);
        cmp_x(out, 9i64, 10i64);
        let mut a_skip_w: i64 = emit_b_placeholder(out);
        ldr_x(out, 10i64, 19i64, 200i64);
        lsr_x_imm(out, 11i64, 9i64, 6i64);
        ldr_x_idx(out, 12i64, 10i64, 11i64);
        and_x_low6(out, 11i64, 9i64);
        movz_x(out, 13i64, 1i64, 0i64);
        lsl_x_reg(out, 13i64, 13i64, 11i64);
        tst_x(out, 12i64, 13i64);
        { let _pv209 = emit_b_placeholder(out); (slow_ne).push(_pv209) };
        { let _a210 = ((out).len() as i64); patch_b_cond(out, a_skip_w, 2i64, _a210) };
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        ldrsb_w(out, 10i64, 9i64, 0i64);
        cmp_w_imm(out, 10i64, 1i64);
        { let _pv211 = emit_b_placeholder(out); (slow_ne).push(_pv211) };
        ldr_x(out, 10i64, 19i64, 616i64);
        cmp_imm(out, 10i64, 0i64);
        { let _pv212 = emit_b_placeholder(out); (slow_eq).push(_pv212) };
        ldr_w(out, 10i64, 9i64, 16i64);
        cmp_w_imm(out, 10i64, 0i64);
        { let _pv213 = emit_b_placeholder(out); (slow_ne).push(_pv213) };
        ldrb(out, 10i64, 9i64, 1i64);
        movz_w(out, 11i64, 53i64, 0i64);
        tst_w(out, 10i64, 11i64);
        { let _pv214 = emit_b_placeholder(out); (slow_ne).push(_pv214) };
        ldr_w(out, 10i64, 9i64, 20i64);
        ldr_w(out, 11i64, 9i64, 28i64);
        cmp_w(out, 10i64, 11i64);
        let mut a_need_alloc: i64 = emit_b_placeholder(out);
        ldr_w(out, 12i64, 9i64, 24i64);
        add_x(out, 12i64, 12i64, 10i64, 0i64);
        str_x_idx(out, 1i64, 21i64, 12i64);
        add_w_imm(out, 10i64, 10i64, 1i64);
        str_w(out, 10i64, 9i64, 20i64);
        ret_ins(out);
        { let _a215 = ((out).len() as i64); patch_b_cond(out, a_need_alloc, 2i64, _a215) };
        orr_w(out, 12i64, 10i64, 11i64, 0i64);
        let mut a_not_fresh: i64 = emit_b_placeholder(out);
        ldr_x(out, 10i64, 19i64, 112i64);
        ldr_w(out, 11i64, 10i64, 8i64);
        add_imm(out, 12i64, 11i64, 4i64);
        ldr_x(out, 13i64, 19i64, 128i64);
        cmp_x(out, 12i64, 13i64);
        let mut a_vlim: i64 = emit_b_placeholder(out);
        str_x_idx(out, 1i64, 21i64, 11i64);
        { let _a216 = crate::value::js_hole().word; imm64(out, 13i64, _a216) };
        add_x(out, 14i64, 21i64, 11i64, 3i64);
        stp_x(out, 13i64, 13i64, 14i64, 8i64);
        str_x(out, 13i64, 14i64, 24i64);
        str_w(out, 12i64, 10i64, 8i64);
        str_w(out, 11i64, 9i64, 24i64);
        movz_w(out, 12i64, 4i64, 0i64);
        str_w(out, 12i64, 9i64, 28i64);
        movz_w(out, 12i64, 1i64, 0i64);
        str_w(out, 12i64, 9i64, 20i64);
        ret_ins(out);
        let mut slow: i64 = ((out).len() as i64);
        patch_cbnz_w(out, a_not_fresh, 12i64, slow);
        patch_b_cond(out, a_vlim, 8i64, slow);
        for &p in (slow_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, slow);
        }
        for &p in (slow_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, slow);
        }
        for &p in (slow_lt)[..].iter() {
            patch_b_cond(out, p, 11i64, slow);
        }
        for &p in (slow_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, slow);
        }
        stp_pre(out, 29i64, 30i64, 31i64, -16i64);
        stp_x(out, 0i64, 1i64, 19i64, 280i64);
        emit_yield_call(out, 22i64);
        ldp_post(out, 29i64, 30i64, 31i64, 16i64);
        ret_ins(out);
    }
    align16(out);
    s.array_iter_step = ((out).len() as i64);
    {
        let mut miss_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_lt: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let mut miss_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        lsr_x_imm(out, 9i64, 1i64, 32i64);
        imm32(out, 10i64, 4293918728i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv217 = emit_b_placeholder(out); (miss_ne).push(_pv217) };
        mov_w(out, 9i64, 1i64);
        ldr_x(out, 11i64, 19i64, 88i64);
        ldr_w(out, 11i64, 11i64, 8i64);
        cmp_x(out, 9i64, 11i64);
        { let _pv218 = emit_b_placeholder(out); (miss_hs).push(_pv218) };
        emit_node_ptr(out, 9i64, 1i64, 12i64);
        ldrsb_w(out, 12i64, 9i64, 0i64);
        cmp_w_imm(out, 12i64, 4i64);
        { let _pv219 = emit_b_placeholder(out); (miss_ne).push(_pv219) };
        ldr_w(out, 12i64, 9i64, 16i64);
        ldr_w(out, 13i64, 19i64, 672i64);
        cmp_w(out, 12i64, 13i64);
        { let _pv220 = emit_b_placeholder(out); (miss_ne).push(_pv220) };
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        cmp_w(out, 9i64, 10i64);
        { let _pv221 = emit_b_placeholder(out); (miss_ne).push(_pv221) };
        mov_w(out, 9i64, 0i64);
        ldr_x(out, 12i64, 19i64, 192i64);
        cmp_x(out, 9i64, 12i64);
        { let _pv222 = emit_b_placeholder(out); (miss_lt).push(_pv222) };
        cmp_x(out, 9i64, 11i64);
        { let _pv223 = emit_b_placeholder(out); (miss_hs).push(_pv223) };
        emit_node_ptr(out, 9i64, 0i64, 12i64);
        ldrsb_w(out, 12i64, 9i64, 0i64);
        cmp_w_imm(out, 12i64, 23i64);
        { let _pv224 = emit_b_placeholder(out); (miss_ne).push(_pv224) };
        ldr_w(out, 12i64, 9i64, 16i64);
        cmp_w_imm(out, 12i64, 0i64);
        { let _pv225 = emit_b_placeholder(out); (miss_ne).push(_pv225) };
        ldr_x(out, 12i64, 9i64, 32i64);
        ldr_w(out, 13i64, 9i64, 20i64);
        { let _a226 = crate::value::js_undefined().word; imm64(out, 14i64, _a226) };
        cmp_x(out, 12i64, 14i64);
        let mut already_done: i64 = emit_b_placeholder(out);
        lsr_x_imm(out, 15i64, 12i64, 32i64);
        cmp_w(out, 15i64, 10i64);
        { let _pv227 = emit_b_placeholder(out); (miss_ne).push(_pv227) };
        mov_w(out, 15i64, 12i64);
        cmp_x(out, 15i64, 11i64);
        { let _pv228 = emit_b_placeholder(out); (miss_hs).push(_pv228) };
        emit_node_ptr(out, 10i64, 12i64, 15i64);
        ldrsb_w(out, 15i64, 10i64, 0i64);
        cmp_w_imm(out, 15i64, 1i64);
        { let _pv229 = emit_b_placeholder(out); (miss_ne).push(_pv229) };
        ldr_w(out, 15i64, 10i64, 20i64);
        cmp_w(out, 13i64, 15i64);
        let mut now_done: i64 = emit_b_placeholder(out);
        ldrb(out, 15i64, 10i64, 1i64);
        movz_w(out, 16i64, 1i64, 0i64);
        tst_w(out, 15i64, 16i64);
        { let _pv230 = emit_b_placeholder(out); (miss_ne).push(_pv230) };
        ldr_w(out, 15i64, 10i64, 16i64);
        movz_w(out, 16i64, 16i64, 0i64);
        tst_w(out, 15i64, 16i64);
        { let _pv231 = emit_b_placeholder(out); (miss_ne).push(_pv231) };
        ldr_w(out, 15i64, 10i64, 28i64);
        cmp_w(out, 13i64, 15i64);
        { let _pv232 = emit_b_placeholder(out); (miss_hs).push(_pv232) };
        ldr_w(out, 15i64, 10i64, 24i64);
        add_x(out, 15i64, 15i64, 13i64, 0i64);
        ldr_x_idx(out, 1i64, 21i64, 15i64);
        lsr_x_imm(out, 15i64, 1i64, 32i64);
        imm32(out, 16i64, 4293918722i64);
        cmp_w(out, 15i64, 16i64);
        { let _pv233 = emit_b_placeholder(out); (miss_eq).push(_pv233) };
        imm32(out, 16i64, 4293918721i64);
        cmp_w(out, 15i64, 16i64);
        { let _pv234 = emit_b_placeholder(out); (miss_eq).push(_pv234) };
        add_w_imm(out, 13i64, 13i64, 1i64);
        str_w(out, 13i64, 9i64, 20i64);
        movz_x(out, 0i64, 1i64, 0i64);
        ret_ins(out);
        { let _a235 = ((out).len() as i64); patch_b_cond(out, now_done, 2i64, _a235) };
        str_x(out, 14i64, 9i64, 32i64);
        { let _a236 = ((out).len() as i64); patch_b_cond(out, already_done, 0i64, _a236) };
        movz_x(out, 0i64, 2i64, 0i64);
        ret_ins(out);
        let mut miss: i64 = ((out).len() as i64);
        for &p in (miss_ne)[..].iter() {
            patch_b_cond(out, p, 1i64, miss);
        }
        for &p in (miss_hs)[..].iter() {
            patch_b_cond(out, p, 2i64, miss);
        }
        for &p in (miss_lt)[..].iter() {
            patch_b_cond(out, p, 11i64, miss);
        }
        for &p in (miss_eq)[..].iter() {
            patch_b_cond(out, p, 0i64, miss);
        }
        movz_x(out, 0i64, 0i64, 0i64);
        ret_ins(out);
    }
    return s;
}

pub fn align16(out: &mut bbp_rt::ArenaVec<u8>) {
    while ((((out).len() as i64) & 15i64) != 0i64) {
        w32(out, 3573751839i64);
    }
}

#[inline(always)]
pub fn w32(out: &mut bbp_rt::ArenaVec<u8>, ins: i64) {
    { let _a0 = ((ins) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
}

pub fn add_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, rm: i64, lsl_amt: i64) {
    { let _a0 = ((((2332033024i64 | (rm).wrapping_shl((16i64) as u32)) | (lsl_amt).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn movz_w(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, imm16: i64, shift: i64) {
    { let _a0 = (((1384120320i64 | (shift).wrapping_shl((21i64) as u32)) | ((imm16 & 65535i64)).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn lsr_x_imm(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, shift: i64) {
    { let _a0 = (((3544251392i64 | (shift).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn imm32(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, val: i64) {
    let mut u: u64 = (((val) as u64) & 4294967295u64);
    let mut lo: i64 = (((u & 65535u64)) as i64);
    let mut hi: i64 = ((((u).wrapping_shr((16i64) as u32) & 65535u64)) as i64);
    if (hi == 0i64) {
        movz_w(out, rd, lo, 0i64);
    } else if (lo == 0i64) {
        movz_w(out, rd, hi, 1i64);
    } else {
        movz_w(out, rd, lo, 0i64);
        movk_w(out, rd, hi, 1i64);
    }
}

pub fn movk_w(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, imm16: i64, shift: i64) {
    { let _a0 = (((1920991232i64 | (shift).wrapping_shl((21i64) as u32)) | ((imm16 & 65535i64)).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn cmp_w(out: &mut bbp_rt::ArenaVec<u8>, rn: i64, rm: i64) {
    { let _a0 = ((1795162143i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn emit_b_placeholder(out: &mut bbp_rt::ArenaVec<u8>) -> i64 {
    let mut p: i64 = ((out).len() as i64);
    w32(out, 0i64);
    return p;
}

pub fn mov_w(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rm: i64) {
    { let _a0 = ((704644064i64 | rd) | (rm).wrapping_shl((16i64) as u32)); w32(out, _a0) };
}

pub fn ldr_x(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert((((off >= 0i64) && ((off & 7i64) == 0i64)) && (off < 32768i64)), 471);
    { let _a0 = (((4181721088i64 | ((off).wrapping_shr((3i64) as u32)).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn cmp_x(out: &mut bbp_rt::ArenaVec<u8>, rn: i64, rm: i64) {
    { let _a0 = ((3942645791i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn emit_node_ptr(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, reg_id: i64, reg_tmp: i64) {
    mov_w(out, reg_tmp, reg_id);
    add_x(out, reg_tmp, reg_tmp, reg_tmp, 1i64);
    add_x(out, rd, 20i64, reg_tmp, 4i64);
}

pub fn patch_b_cond(out: &mut bbp_rt::ArenaVec<u8>, at: i64, c: i64, target: i64) {
    { let _a0 = b_cond((target).wrapping_sub(at), c); patch_u32(out, at, _a0) };
}

pub fn b_cond(delta: i64, c: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -1048576i64)) && (delta < 1048576i64)), 565);
    return ((1409286144i64 | (((delta).wrapping_shr((2i64) as u32) & 524287i64)).wrapping_shl((5i64) as u32)) | c);
}

pub fn patch_u32(out: &mut bbp_rt::ArenaVec<u8>, at: i64, ins: i64) {
    { let _ix0 = (at) as usize; let _rhs1 = (((ins & 255i64)) as u8); out[_ix0] = _rhs1; }
    { let _ix2 = ((at).wrapping_add(1i64)) as usize; let _rhs3 = ((((ins).wrapping_shr((8i64) as u32) & 255i64)) as u8); out[_ix2] = _rhs3; }
    { let _ix4 = ((at).wrapping_add(2i64)) as usize; let _rhs5 = ((((ins).wrapping_shr((16i64) as u32) & 255i64)) as u8); out[_ix4] = _rhs5; }
    { let _ix6 = ((at).wrapping_add(3i64)) as usize; let _rhs7 = ((((ins).wrapping_shr((24i64) as u32) & 255i64)) as u8); out[_ix6] = _rhs7; }
}

pub fn patch_b(out: &mut bbp_rt::ArenaVec<u8>, at: i64, target: i64) {
    { let _a0 = b_uncond((target).wrapping_sub(at)); patch_u32(out, at, _a0) };
}

pub fn b_uncond(delta: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -134217728i64)) && (delta < 134217728i64)), 561);
    return (335544320i64 | ((delta).wrapping_shr((2i64) as u32) & 67108863i64));
}

pub fn ldr_w(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert((((off >= 0i64) && ((off & 3i64) == 0i64)) && (off < 16384i64)), 479);
    { let _a0 = (((3107979264i64 | ((off).wrapping_shr((2i64) as u32)).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn ldrb(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((off >= 0i64) && (off < 4096i64)), 487);
    { let _a0 = (((960495616i64 | (off).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn cmp_w_imm(out: &mut bbp_rt::ArenaVec<u8>, rn: i64, imm: i64) {
    bbp_rt::goose_assert(((imm >= 0i64) && (imm < 4096i64)), 419);
    { let _a0 = ((1895825439i64 | (imm).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn ldrsb_w(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((off >= 0i64) && (off < 4096i64)), 495);
    { let _a0 = (((968884224i64 | (off).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn ucvtf_d_w(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, wn: i64) {
    { let _a0 = ((509804544i64 | (wn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn fmov_x_d(out: &mut bbp_rt::ArenaVec<u8>, xd: i64, dn: i64) {
    { let _a0 = ((2657484800i64 | (dn).wrapping_shl((5i64) as u32)) | xd); w32(out, _a0) };
}

pub fn ret_ins(out: &mut bbp_rt::ArenaVec<u8>) {
    w32(out, 3596551104i64);
}

pub fn and_w(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, rm: i64) {
    { let _a0 = (((167772160i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn emit_check_reg_not_accessor(out: &mut bbp_rt::ArenaVec<u8>, reg: i64, misses: &mut bbp_rt::ArenaVec<i64>, check_empty: bool) {
    lsr_x_imm(out, 15i64, reg, 32i64);
    imm32(out, 16i64, 4293918721i64);
    cmp_w(out, 15i64, 16i64);
    { let _pv0 = emit_b_placeholder(out); (misses).push(_pv0) };
    if check_empty {
        imm32(out, 16i64, 4293918722i64);
        cmp_w(out, 15i64, 16i64);
        { let _pv1 = emit_b_placeholder(out); (misses).push(_pv1) };
    }
}

pub fn mov_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rm: i64) {
    { let _a0 = ((2852127712i64 | rd) | (rm).wrapping_shl((16i64) as u32)); w32(out, _a0) };
}

pub fn tst_w(out: &mut bbp_rt::ArenaVec<u8>, rn: i64, rm: i64) {
    { let _a0 = ((1778384927i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn ldr_x_idx(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, rm: i64) {
    { let _a0 = (((4167071744i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn patch_cbz_w(out: &mut bbp_rt::ArenaVec<u8>, at: i64, rt: i64, target: i64) {
    { let _a0 = cbz_w((target).wrapping_sub(at), rt); patch_u32(out, at, _a0) };
}

pub fn cbz_w(delta: i64, rt: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -1048576i64)) && (delta < 1048576i64)), 581);
    return ((872415232i64 | (((delta).wrapping_shr((2i64) as u32) & 524287i64)).wrapping_shl((5i64) as u32)) | rt);
}

pub fn add_imm(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, imm: i64) {
    bbp_rt::goose_assert(((imm >= 0i64) && (imm < 4096i64)), 402);
    { let _a0 = (((2432696320i64 | (imm).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn patch_cbnz_w(out: &mut bbp_rt::ArenaVec<u8>, at: i64, rt: i64, target: i64) {
    { let _a0 = cbnz_w((target).wrapping_sub(at), rt); patch_u32(out, at, _a0) };
}

pub fn cbnz_w(delta: i64, rt: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -1048576i64)) && (delta < 1048576i64)), 577);
    return ((889192448i64 | (((delta).wrapping_shr((2i64) as u32) & 524287i64)).wrapping_shl((5i64) as u32)) | rt);
}

pub fn stp_pre(out: &mut bbp_rt::ArenaVec<u8>, rt1: i64, rt2: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((((off & 7i64) == 0i64) && (off >= -512i64)) && (off <= 504i64)), 529);
    let mut imm7: i64 = ((off).wrapping_shr((3i64) as u32) & 127i64);
    { let _a0 = ((((2843738112i64 | (imm7).wrapping_shl((15i64) as u32)) | (rt2).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt1); w32(out, _a0) };
}

pub fn stp_x(out: &mut bbp_rt::ArenaVec<u8>, rt1: i64, rt2: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((((off & 7i64) == 0i64) && (off >= -512i64)) && (off <= 504i64)), 519);
    let mut imm7: i64 = ((off).wrapping_shr((3i64) as u32) & 127i64);
    { let _a0 = ((((2835349504i64 | (imm7).wrapping_shl((15i64) as u32)) | (rt2).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt1); w32(out, _a0) };
}

pub fn emit_yield_call(out: &mut bbp_rt::ArenaVec<u8>, op: i64) {
    movz_x(out, 0i64, op, 0i64);
    ldr_x(out, 16i64, 19i64, 360i64);
    blr_x(out, 16i64);
}

pub fn movz_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, imm16: i64, shift: i64) {
    { let _a0 = (((3531603968i64 | (shift).wrapping_shl((21i64) as u32)) | ((imm16 & 65535i64)).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn br_x(out: &mut bbp_rt::ArenaVec<u8>, rn: i64) {
    { let _a0 = (3592355840i64 | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn ldp_post(out: &mut bbp_rt::ArenaVec<u8>, rt1: i64, rt2: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((((off & 7i64) == 0i64) && (off >= -512i64)) && (off <= 504i64)), 534);
    let mut imm7: i64 = ((off).wrapping_shr((3i64) as u32) & 127i64);
    { let _a0 = ((((2831155200i64 | (imm7).wrapping_shl((15i64) as u32)) | (rt2).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt1); w32(out, _a0) };
}

pub fn and_x_low6(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64) {
    { let _a0 = ((2453672960i64 | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn lsl_x_reg(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, rm: i64) {
    { let _a0 = (((2596282368i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn tst_x(out: &mut bbp_rt::ArenaVec<u8>, rn: i64, rm: i64) {
    { let _a0 = ((3925868575i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn str_x(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert((((off >= 0i64) && ((off & 7i64) == 0i64)) && (off < 32768i64)), 475);
    { let _a0 = (((4177526784i64 | ((off).wrapping_shr((3i64) as u32)).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn str_x_idx(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, rm: i64) {
    { let _a0 = (((4162877440i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn patch_tbnz_x(out: &mut bbp_rt::ArenaVec<u8>, at: i64, rt: i64, bit: i64, target: i64) {
    { let _a0 = tbnz_x((target).wrapping_sub(at), rt, bit); patch_u32(out, at, _a0) };
}

pub fn tbnz_x(delta: i64, rt: i64, bit: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -32768i64)) && (delta < 32768i64)), 585);
    let mut b5: i64 = ((bit).wrapping_shr((5i64) as u32) & 1i64);
    let mut b40: i64 = (bit & 31i64);
    return ((((922746880i64 | (b5).wrapping_shl((31i64) as u32)) | (b40).wrapping_shl((19i64) as u32)) | (((delta).wrapping_shr((2i64) as u32) & 16383i64)).wrapping_shl((5i64) as u32)) | rt);
}

pub fn fmov_d_x(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, xn: i64) {
    { let _a0 = ((2657550336i64 | (xn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn fcvtzs_w_d(out: &mut bbp_rt::ArenaVec<u8>, wd: i64, dn: i64) {
    { let _a0 = ((511180800i64 | (dn).wrapping_shl((5i64) as u32)) | wd); w32(out, _a0) };
}

pub fn fcmp_d(out: &mut bbp_rt::ArenaVec<u8>, dn: i64, dm: i64) {
    { let _a0 = ((509616128i64 | (dm).wrapping_shl((16i64) as u32)) | (dn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn cmp_imm(out: &mut bbp_rt::ArenaVec<u8>, rn: i64, imm: i64) {
    subs_imm(out, 31i64, rn, imm);
}

pub fn subs_imm(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, imm: i64) {
    bbp_rt::goose_assert(((imm >= 0i64) && (imm < 4096i64)), 410);
    { let _a0 = (((4043309056i64 | (imm).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn imm64(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, val: u64) {
    if (val == 0u64) {
        movz_x(out, rd, 0i64, 0i64);
        return;
    }
    let mut first: bool = true;
    for i in 0i64..(4i64) {
        let mut part: i64 = ((((val).wrapping_shr(((16i64).wrapping_mul(i)) as u32) & 65535u64)) as i64);
        if (part == 0i64) {
            continue;
        }
        if first {
            movz_x(out, rd, part, i);
            first = false;
        } else {
            movk_x(out, rd, part, i);
        }
    }
}

pub fn movk_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, imm16: i64, shift: i64) {
    { let _a0 = (((4068474880i64 | (shift).wrapping_shl((21i64) as u32)) | ((imm16 & 65535i64)).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn add_w_imm(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, imm: i64) {
    bbp_rt::goose_assert(((imm >= 0i64) && (imm < 4096i64)), 414);
    { let _a0 = (((285212672i64 | (imm).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn str_w(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert((((off >= 0i64) && ((off & 3i64) == 0i64)) && (off < 16384i64)), 483);
    { let _a0 = (((3103784960i64 | ((off).wrapping_shr((2i64) as u32)).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn and_w_ff(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64) {
    { let _a0 = ((301997056i64 | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn orr_w(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, rm: i64, lsl_amt: i64) {
    { let _a0 = ((((704643072i64 | (rm).wrapping_shl((16i64) as u32)) | (lsl_amt).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn lsl_x_imm(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, shift: i64) {
    { let _a0 = ((((3544186880i64 | (((64i64).wrapping_sub(shift) & 63i64)).wrapping_shl((16i64) as u32)) | ((63i64).wrapping_sub(shift)).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn orr_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, rm: i64, lsl_amt: i64) {
    { let _a0 = ((((2852126720i64 | (rm).wrapping_shl((16i64) as u32)) | (lsl_amt).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn patch_cbz_x(out: &mut bbp_rt::ArenaVec<u8>, at: i64, rt: i64, target: i64) {
    { let _a0 = cbz_x((target).wrapping_sub(at), rt); patch_u32(out, at, _a0) };
}

pub fn cbz_x(delta: i64, rt: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -1048576i64)) && (delta < 1048576i64)), 569);
    return ((3019898880i64 | (((delta).wrapping_shr((2i64) as u32) & 524287i64)).wrapping_shl((5i64) as u32)) | rt);
}

pub fn ldrb_idx(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, rm: i64) {
    { let _a0 = (((945842176i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn mov_from_sp(out: &mut bbp_rt::ArenaVec<u8>, rd: i64) {
    { let _a0 = (2432697312i64 | rd); w32(out, _a0) };
}

pub fn ldrh_idx(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, rm: i64) {
    { let _a0 = (((2019588096i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn strh_idx(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, rm: i64) {
    { let _a0 = (((2015393792i64 | (rm).wrapping_shl((16i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn ldp_x(out: &mut bbp_rt::ArenaVec<u8>, rt1: i64, rt2: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((((off & 7i64) == 0i64) && (off >= -512i64)) && (off <= 504i64)), 524);
    let mut imm7: i64 = ((off).wrapping_shr((3i64) as u32) & 127i64);
    { let _a0 = ((((2839543808i64 | (imm7).wrapping_shl((15i64) as u32)) | (rt2).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt1); w32(out, _a0) };
}

pub fn patch_cbnz_x(out: &mut bbp_rt::ArenaVec<u8>, at: i64, rt: i64, target: i64) {
    { let _a0 = cbnz_x((target).wrapping_sub(at), rt); patch_u32(out, at, _a0) };
}

pub fn cbnz_x(delta: i64, rt: i64) -> i64 {
    bbp_rt::goose_assert(((((delta & 3i64) == 0i64) && (delta >= -1048576i64)) && (delta < 1048576i64)), 573);
    return ((3036676096i64 | (((delta).wrapping_shr((2i64) as u32) & 524287i64)).wrapping_shl((5i64) as u32)) | rt);
}

pub fn cset_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, c: i64) {
    { let _a0 = ((2594113504i64 | ((c ^ 1i64)).wrapping_shl((12i64) as u32)) | rd); w32(out, _a0) };
}

pub fn emit_boolean(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, flag_reg: i64) {
    imm64(out, 14i64, 18442240495557017600u64);
    orr_x(out, rd, 14i64, flag_reg, 0i64);
}

pub fn sub_imm(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, imm: i64) {
    bbp_rt::goose_assert(((imm >= 0i64) && (imm < 4096i64)), 406);
    { let _a0 = (((3506438144i64 | (imm).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn and_x_1(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64) {
    { let _a0 = ((2453667840i64 | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

pub fn fcmp_d_zero(out: &mut bbp_rt::ArenaVec<u8>, dn: i64) {
    { let _a0 = (509616136i64 | (dn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn compile_function(code: &crate::source_vm::Code, fid: i64, out: &mut bbp_rt::ArenaVec<u8>, next_ic: i64, ic_limit: i64) -> (bool, i64, i64) {
    if !(eligible(code, fid)) {
        return (false, next_ic, 0i64);
    }
    let f: crate::source_vm::Function = *(&code.functions[(fid) as usize]);
    let mut start: i64 = ((f.start) as i64);
    let mut count: i64 = ((f.count) as i64);
    let mut locals: i64 = ((f.locals) as i64);
    let mut params: i64 = ((f.params) as i64);
    let mut max_depth: i64 = (((code.heights[(fid) as usize]) as i64)).wrapping_add(4i64);
    let mut has_handlers: bool = false;
    let mut is_target: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn0 = ((count).wrapping_add(1i64)) as usize; let _rv1 = false; (is_target).resize_with_val(_rn0, _rv1) };
    let mut osr_targets: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn2 = ((count).wrapping_add(1i64)) as usize; let _rv3 = false; (osr_targets).resize_with_val(_rn2, _rv3) };
    let mut has_osr: bool = false;
    let mut deferred_slot: i64 = -1i64;
    let mut arg_slot_writes: i64 = 0i64;
    if (f.strict && (count >= 2i64)) {
        match code.ins[(start) as usize] {
            crate::source_vm::Ins::ArgumentsStore { slot: st__slot, } => {
                struct _Payload { slot: u16, }
                let st = _Payload { slot: st__slot, };
                {
                    deferred_slot = ((st.slot) as i64);
                }
            },
            crate::source_vm::Ins::Arguments => match code.ins[((start).wrapping_add(1i64)) as usize] {
                crate::source_vm::Ins::Store { slot: st__slot, } => {
                    struct _Payload { slot: u16, }
                    let st = _Payload { slot: st__slot, };
                    {
                        deferred_slot = ((st.slot) as i64);
                    }
                },
                _ => {
                },
            },
            _ => {
            },
        }
        if (deferred_slot < params) {
            deferred_slot = -1i64;
        }
    }
    for i in 0i64..(count) {
        let mut ins: crate::source_vm::Ins = code.ins[((start).wrapping_add(i)) as usize];
        match ins {
            crate::source_vm::Ins::Try { to: t__to, } => {
                struct _Payload { to: u32, }
                let t = _Payload { to: t__to, };
                {
                    has_handlers = true;
                    let mut rel: i64 = (((t.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::PushFinally { to: pf__to, } => {
                struct _Payload { to: u32, }
                let pf = _Payload { to: pf__to, };
                {
                    has_handlers = true;
                    let mut rel: i64 = (((pf.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::EndTry | crate::source_vm::Ins::PopFinally | crate::source_vm::Ins::EndFinally | crate::source_vm::Ins::CallFinally | crate::source_vm::Ins::DropCompletion | crate::source_vm::Ins::Pending { .. } => {
                has_handlers = true;
            },
            crate::source_vm::Ins::Jump { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                        if ((rel <= i) && ((rel == 0i64) || ({ let _a4 = ((j.to) as i64); crate::source_vm::op_depth(code, _a4) } == 0i64))) {
                            osr_targets[(rel) as usize] = true;
                            has_osr = true;
                        }
                    }
                }
            },
            crate::source_vm::Ins::JumpUnless { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::LoadJumpUnless { slot: l__slot, rel: l__rel, } => {
                struct _Payload { slot: u16, rel: i16, }
                let l = _Payload { slot: l__slot, rel: l__rel, };
                {
                    let mut rel: i64 = ((i).wrapping_add(1i64)).wrapping_add(((l.rel) as i64));
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::DupAnd { to: d__to, } => {
                struct _Payload { to: u32, }
                let d = _Payload { to: d__to, };
                {
                    let mut rel: i64 = (((d.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::DupOr { to: d__to, } => {
                struct _Payload { to: u32, }
                let d = _Payload { to: d__to, };
                {
                    let mut rel: i64 = (((d.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::DupPresent { to: d__to, } => {
                struct _Payload { to: u32, }
                let d = _Payload { to: d__to, };
                {
                    let mut rel: i64 = (((d.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::DupNullish { to: d__to, } => {
                struct _Payload { to: u32, }
                let d = _Payload { to: d__to, };
                {
                    let mut rel: i64 = (((d.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::StrictEqJumpUnless { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::StrictEqNotBranch { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::NotBranch { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                }
            },
            crate::source_vm::Ins::CallIterNext { done_to: ci__done_to, } => {
                struct _Payload { done_to: u32, }
                let ci = _Payload { done_to: ci__done_to, };
                {
                    let mut rel: i64 = (((ci.done_to) as i64)).wrapping_sub(start);
                    if ((rel >= 0i64) && (rel < count)) {
                        is_target[(rel) as usize] = true;
                    }
                    if ((i).wrapping_add(8i64) < count) {
                        { let _ix5 = ((i).wrapping_add(8i64)) as usize; let _rhs6 = true; is_target[_ix5] = _rhs6; }
                    }
                }
            },
            crate::source_vm::Ins::Store { slot: st__slot, } => {
                struct _Payload { slot: u16, }
                let st = _Payload { slot: st__slot, };
                if (((deferred_slot >= 0i64) && (((st.slot) as i64) == deferred_slot)) && (i != 1i64)) {
                    arg_slot_writes = (arg_slot_writes).wrapping_add(1i64);
                }
            },
            crate::source_vm::Ins::DupStorePop { slot: st__slot, } => {
                struct _Payload { slot: u16, }
                let st = _Payload { slot: st__slot, };
                if ((deferred_slot >= 0i64) && (((st.slot) as i64) == deferred_slot)) {
                    arg_slot_writes = (arg_slot_writes).wrapping_add(1i64);
                }
            },
            crate::source_vm::Ins::LoadGetNamedStore { slot: st__slot, dst: st__dst, k: st__k, } => {
                struct _Payload { slot: u8, dst: u8, k: u16, }
                let st = _Payload { slot: st__slot, dst: st__dst, k: st__k, };
                if ((deferred_slot >= 0i64) && (((st.dst) as i64) == deferred_slot)) {
                    arg_slot_writes = (arg_slot_writes).wrapping_add(1i64);
                }
            },
            _ => {
            },
        }
    }
    if (arg_slot_writes > 0i64) {
        deferred_slot = -1i64;
    }
    let mut handlers_bytes: i64 = if has_handlers {
        512i64
    } else { 0i64 };
    let mut raw_frame: i64 = ((128i64).wrapping_add(((locals).wrapping_add(max_depth)).wrapping_mul(8i64))).wrapping_add(handlers_bytes);
    let mut frame_size: i64 = ((raw_frame).wrapping_add(15i64) & -16i64);
    if (frame_size >= 4096i64) {
        return (false, next_ic, 0i64);
    }
    let mut b: FnBuild = FnBuild { fid: fid, start: start, count: count, const_base: ((f.constants) as i64), locals: locals, params: params, max_depth: max_depth, frame_size: frame_size, has_handlers: has_handlers, strict: f.strict, next_ic: next_ic, ic_limit: ic_limit, };
    let mut pc_offsets: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    { let _rn7 = ((count).wrapping_add(1i64)) as usize; let _rv8 = -1i64; (pc_offsets).resize_with_val(_rn7, _rv8) };
    let mut fixups: bbp_rt::ArenaVec<BranchFix> = bbp_rt::ArenaVec::new();
    let mut ret_fixups: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut throw_fixups: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    sub_imm(out, 31i64, 31i64, frame_size);
    stp_x(out, 29i64, 30i64, 31i64, 0i64);
    mov_from_sp(out, 29i64);
    stp_x(out, 24i64, 25i64, 29i64, 16i64);
    str_x(out, 26i64, 29i64, 32i64);
    imm32(out, 9i64, fid);
    orr_x(out, 9i64, 9i64, 2i64, 32i64);
    str_x(out, 9i64, 29i64, 40i64);
    stp_x(out, 0i64, 1i64, 29i64, 48i64);
    stp_x(out, 7i64, 31i64, 29i64, 64i64);
    stp_x(out, 3i64, 4i64, 29i64, 80i64);
    stp_x(out, 5i64, 6i64, 29i64, 96i64);
    if has_handlers {
        let mut h_off: i64 = (128i64).wrapping_add(((locals).wrapping_add(max_depth)).wrapping_mul(8i64));
        add_imm(out, 9i64, 29i64, h_off);
        stp_x(out, 9i64, 31i64, 29i64, 112i64);
    } else {
        stp_x(out, 31i64, 31i64, 29i64, 112i64);
    }
    add_imm(out, 24i64, 29i64, 128i64);
    { let _a9 = (locals).wrapping_mul(8i64); add_imm(out, 25i64, 24i64, _a9) };
    if (f.captures > 0u32) {
        emit_node_ptr(out, 9i64, 0i64, 10i64);
        ldr_w(out, 26i64, 9i64, 24i64);
    } else {
        movz_x(out, 26i64, 0i64, 0i64);
    }
    ldr_x(out, 9i64, 19i64, 240i64);
    add_imm(out, 9i64, 9i64, 1i64);
    str_x(out, 9i64, 19i64, 240i64);
    subs_imm(out, 28i64, 28i64, 1i64);
    { let _a10 = crate::value::js_undefined().word; imm64(out, 15i64, _a10) };
    for l in 0i64..(locals) {
        if (l < params) {
            if (l < 4i64) {
                cmp_imm(out, 2i64, l);
                { let _a11 = (3i64).wrapping_add(l); csel_x(out, 9i64, _a11, 15i64, 8i64) };
                store_loc(out, 9i64, l);
            } else {
                cmp_imm(out, 2i64, l);
                let mut l_und: i64 = emit_b_placeholder(out);
                { let _a12 = ((l).wrapping_sub(4i64)).wrapping_mul(8i64); ldr_x(out, 9i64, 7i64, _a12) };
                let mut l_st: i64 = emit_b_placeholder(out);
                { let _a13 = ((out).len() as i64); patch_b_cond(out, l_und, 9i64, _a13) };
                mov_x(out, 9i64, 15i64);
                { let _a14 = ((out).len() as i64); patch_b(out, l_st, _a14) };
                store_loc(out, 9i64, l);
            }
        } else {
            store_loc(out, 15i64, l);
        }
    }
    let mut i: i64 = 0i64;
    let mut x0_slot: i64 = -1i64;
    while (i < count) {
        { let _ix15 = (i) as usize; let _rhs16 = ((out).len() as i64); pc_offsets[_ix15] = _rhs16; }
        if bbp_rt::idx_nobc(&(is_target)[..], (i) as usize) {
            x0_slot = -1i64;
        }
        let mut abs_pc: i64 = (start).wrapping_add(i);
        let mut d: i64 = if (i == 0i64) {
            0i64
        } else { crate::source_vm::op_depth(code, abs_pc) };
        if (d < 0i64) {
            x0_slot = -1i64;
            i = (i).wrapping_add(1i64);
            continue;
        }
        let mut ins: crate::source_vm::Ins = code.ins[(abs_pc) as usize];
        let mut site_pc: i64 = (536870912i64).wrapping_add((fid).wrapping_shl(14u32)).wrapping_add(i);
        if ((i == 0i64) && (deferred_slot >= 0i64)) {
            { let _a17 = crate::value::js_hole().word; imm64(out, 9i64, _a17) };
            store_loc(out, 9i64, deferred_slot);
            if !(bbp_rt::idx_nobc(&(is_target)[..], (1i64) as usize)) {
                x0_slot = -1i64;
                i = (i).wrapping_add(2i64);
                continue;
            }
        }
        if (deferred_slot >= 0i64) {
            let mut arg_len_k: i64 = -1i64;
            let mut arg_len_dst: i64 = -1i64;
            match ins {
                crate::source_vm::Ins::LoadGetNamed { slot: l__slot, k: l__k, } => {
                    struct _Payload { slot: u16, k: u16, }
                    let l = _Payload { slot: l__slot, k: l__k, };
                    if (((((l.slot) as i64) == deferred_slot) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                        arg_len_k = ((l.k) as i64);
                    }
                },
                crate::source_vm::Ins::LoadGetNamedStore { slot: l__slot, dst: l__dst, k: l__k, } => {
                    struct _Payload { slot: u8, dst: u8, k: u16, }
                    let l = _Payload { slot: l__slot, dst: l__dst, k: l__k, };
                    if ((((((l.slot) as i64) == deferred_slot) && ((i).wrapping_add(2i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) {
                        arg_len_k = ((l.k) as i64);
                        arg_len_dst = ((l.dst) as i64);
                    }
                },
                _ => {
                },
            }
            if ((arg_len_k >= 0i64) && { let _a18 = (((f.constants) as i64)).wrapping_add(arg_len_k); const_is_ascii(code, _a18, b"length" as &[u8]) }) {
                let mut skip_n: i64 = if (arg_len_dst >= 0i64) {
                    3i64
                } else { 2i64 };
                load_loc(out, 0i64, deferred_slot);
                { let _a19 = crate::value::js_hole().word; imm64(out, 14i64, _a19) };
                cmp_x(out, 0i64, 14i64);
                let mut not_hole: i64 = emit_b_placeholder(out);
                ldr_w(out, 9i64, 29i64, 44i64);
                ucvtf_d_w(out, 0i64, 9i64);
                fmov_x_d(out, 0i64, 0i64);
                let mut done_al: i64 = emit_b_placeholder(out);
                { let _a20 = ((out).len() as i64); patch_b_cond(out, not_hole, 1i64, _a20) };
                let mut ic_id: i64 = alloc_ic_pair(&mut b);
                { let _a21 = (i).wrapping_add(2i64); emit_safepoint(out, _a21, d) };
                { let _a22 = (site_pc).wrapping_add(1i64); imm32(out, 2i64, _a22) };
                { let _a23: FnBuild = *(&b); emit_const(out, code, &_a23, 3i64, arg_len_k) };
                if (ic_id >= 0i64) {
                    imm32(out, 1i64, ic_id);
                    ldr_x(out, 16i64, 19i64, 368i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                } else {
                    imm32(out, 1i64, -1i64);
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    stp_x(out, 2i64, 3i64, 19i64, 296i64);
                    emit_helper_yield(out, 1i64, &mut throw_fixups, true);
                }
                { let _a24 = ((out).len() as i64); patch_b(out, done_al, _a24) };
                if (arg_len_dst >= 0i64) {
                    store_loc(out, 0i64, arg_len_dst);
                    x0_slot = -1i64;
                } else {
                    store_op(out, 0i64, d);
                    x0_slot = d;
                }
                i = (i).wrapping_add(skip_n);
                continue;
            }
            let mut arg_ck: i64 = match ins {
                crate::source_vm::Ins::LoadConst { slot: lc__slot, k: lc__k, } => {
                    struct _Payload { slot: u16, k: u16, }
                    let lc = _Payload { slot: lc__slot, k: lc__k, };
                    if (((((((lc.slot) as i64) == deferred_slot) && ((i).wrapping_add(2i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(2i64)) as usize] {
                        crate::source_vm::Ins::GetIndexed => true,
                        _ => false,
                    }) {
                        ((lc.k) as i64)
                    } else { -1i64 }
                },
                _ => -1i64,
            };
            if (arg_ck >= 0i64) {
                let mut cv: crate::value::Value = code.constants[((((f.constants) as i64)).wrapping_add(arg_ck)) as usize];
                let mut idx: i64 = if (((crate::value::is_number(cv) && (crate::value::num(cv) >= 0.0f64)) && (crate::value::num(cv) < 1024.0f64)) && (crate::gs_std_math::trunc__f64(crate::value::num(cv)) == crate::value::num(cv))) {
                    ((crate::value::num(cv)) as i64)
                } else { -1i64 };
                if (idx >= 0i64) {
                    load_loc(out, 0i64, deferred_slot);
                    { let _a25 = crate::value::js_hole().word; imm64(out, 14i64, _a25) };
                    cmp_x(out, 0i64, 14i64);
                    let mut not_h: i64 = emit_b_placeholder(out);
                    ldr_w(out, 9i64, 29i64, 44i64);
                    cmp_w_imm(out, 9i64, idx);
                    let mut oob_a: i64 = emit_b_placeholder(out);
                    if (idx < 4i64) {
                        { let _a26 = (80i64).wrapping_add((idx).wrapping_mul(8i64)); ldr_x(out, 0i64, 29i64, _a26) };
                    } else {
                        ldr_x(out, 10i64, 29i64, 64i64);
                        { let _a27 = ((idx).wrapping_sub(4i64)).wrapping_mul(8i64); ldr_x(out, 0i64, 10i64, _a27) };
                    }
                    let mut done_ai: i64 = emit_b_placeholder(out);
                    let mut slow_ai: i64 = ((out).len() as i64);
                    patch_b_cond(out, not_h, 1i64, slow_ai);
                    patch_b_cond(out, oob_a, 9i64, slow_ai);
                    { let _a28: FnBuild = *(&b); emit_materialize_args_if_hole(out, &_a28, deferred_slot, i, d, &mut throw_fixups) };
                    load_loc(out, 0i64, deferred_slot);
                    { let _a29: FnBuild = *(&b); emit_const(out, code, &_a29, 1i64, arg_ck) };
                    { let _a30 = (i).wrapping_add(3i64); emit_safepoint(out, _a30, d) };
                    { let _a31 = (site_pc).wrapping_add(2i64); imm32(out, 2i64, _a31) };
                    ldr_x(out, 16i64, 19i64, 392i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    { let _a32 = ((out).len() as i64); patch_b(out, done_ai, _a32) };
                    store_op(out, 0i64, d);
                    x0_slot = d;
                    i = (i).wrapping_add(3i64);
                    continue;
                }
            }
            let mut arg_lidx: i64 = match ins {
                crate::source_vm::Ins::LoadLoad { a: ll__a, b: ll__b, } => {
                    struct _Payload { a: u16, b: u16, }
                    let ll = _Payload { a: ll__a, b: ll__b, };
                    if ((((((((ll.a) as i64) == deferred_slot) && (((ll.b) as i64) != deferred_slot)) && ((i).wrapping_add(2i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(2i64)) as usize] {
                        crate::source_vm::Ins::GetIndexed => true,
                        _ => false,
                    }) {
                        ((ll.b) as i64)
                    } else { -1i64 }
                },
                _ => -1i64,
            };
            if (arg_lidx >= 0i64) {
                load_loc(out, 0i64, deferred_slot);
                { let _a33 = crate::value::js_hole().word; imm64(out, 14i64, _a33) };
                cmp_x(out, 0i64, 14i64);
                let mut not_hl: i64 = emit_b_placeholder(out);
                load_loc(out, 1i64, arg_lidx);
                cmp_x(out, 1i64, 27i64);
                let mut not_numl: i64 = emit_b_placeholder(out);
                fmov_d_x(out, 0i64, 1i64);
                fcvtzs_w_d(out, 10i64, 0i64);
                ucvtf_d_w(out, 1i64, 10i64);
                fcmp_d(out, 0i64, 1i64);
                let mut not_intl: i64 = emit_b_placeholder(out);
                ldr_w(out, 9i64, 29i64, 44i64);
                cmp_w(out, 10i64, 9i64);
                let mut oob_al: i64 = emit_b_placeholder(out);
                cmp_w_imm(out, 10i64, 4i64);
                let mut is_extral: i64 = emit_b_placeholder(out);
                add_imm(out, 9i64, 29i64, 80i64);
                ldr_x_idx(out, 0i64, 9i64, 10i64);
                let mut done_ail: i64 = emit_b_placeholder(out);
                { let _a34 = ((out).len() as i64); patch_b_cond(out, is_extral, 2i64, _a34) };
                ldr_x(out, 9i64, 29i64, 64i64);
                sub_imm(out, 10i64, 10i64, 4i64);
                ldr_x_idx(out, 0i64, 9i64, 10i64);
                let mut done_ail2: i64 = emit_b_placeholder(out);
                let mut slow_ail: i64 = ((out).len() as i64);
                patch_b_cond(out, not_hl, 1i64, slow_ail);
                patch_b_cond(out, not_numl, 2i64, slow_ail);
                patch_b_cond(out, not_intl, 1i64, slow_ail);
                patch_b_cond(out, oob_al, 2i64, slow_ail);
                { let _a35: FnBuild = *(&b); emit_materialize_args_if_hole(out, &_a35, deferred_slot, i, d, &mut throw_fixups) };
                load_loc(out, 0i64, deferred_slot);
                load_loc(out, 1i64, arg_lidx);
                { let _a36 = (i).wrapping_add(3i64); emit_safepoint(out, _a36, d) };
                { let _a37 = (site_pc).wrapping_add(2i64); imm32(out, 2i64, _a37) };
                ldr_x(out, 16i64, 19i64, 392i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                { let _a38 = ((out).len() as i64); patch_b(out, done_ail, _a38) };
                { let _a39 = ((out).len() as i64); patch_b(out, done_ail2, _a39) };
                store_op(out, 0i64, d);
                x0_slot = d;
                i = (i).wrapping_add(3i64);
                continue;
            }
        }
        let mut handled_const_test: bool = match ins {
            crate::source_vm::Ins::ConstTest { k: ct__k, nullish: ct__nullish, } => {
                struct _Payload { k: u16, nullish: bool, }
                let ct = _Payload { k: ct__k, nullish: ct__nullish, };
                {
                    let mut skip: i64 = if ct.nullish {
                        3i64
                    } else { 2i64 };
                    if (((((i).wrapping_add(skip) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && (!(ct.nullish) || !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(3i64)) as usize)))) {
                        let mut target_rel: i64 = match code.ins[((abs_pc).wrapping_add(skip)) as usize] {
                            crate::source_vm::Ins::JumpUnless { to: j__to, } => {
                                struct _Payload { to: u32, }
                                let j = _Payload { to: j__to, };
                                (((j.to) as i64)).wrapping_sub(start)
                            },
                            _ => -1i64,
                        };
                        if (target_rel >= 0i64) {
                            if (x0_slot != (d).wrapping_sub(1i64)) {
                                { let _a40 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a40) };
                            }
                            lsr_x_imm(out, 9i64, 0i64, 32i64);
                            imm32(out, 10i64, 4293918723i64);
                            cmp_w(out, 9i64, 10i64);
                            cset_x(out, 11i64, 0i64);
                            imm32(out, 10i64, 4293918724i64);
                            cmp_w(out, 9i64, 10i64);
                            cset_x(out, 12i64, 0i64);
                            orr_x(out, 11i64, 11i64, 12i64, 0i64);
                            if (target_rel <= i) {
                                if ct.nullish {
                                    let mut fall: i64 = emit_b_placeholder(out);
                                    { let _a41 = (d).wrapping_sub(1i64); let _a42 = (skip).wrapping_add(1i64); emit_backedge_check(out, target_rel, _a41, _a42, &mut throw_fixups) };
                                    { let _pv43 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv43) };
                                    { let _a44 = ((out).len() as i64); patch_cbz_x(out, fall, 11i64, _a44) };
                                } else {
                                    let mut fall: i64 = emit_b_placeholder(out);
                                    { let _a45 = (d).wrapping_sub(1i64); let _a46 = (skip).wrapping_add(1i64); emit_backedge_check(out, target_rel, _a45, _a46, &mut throw_fixups) };
                                    { let _pv47 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv47) };
                                    { let _a48 = ((out).len() as i64); patch_cbnz_x(out, fall, 11i64, _a48) };
                                }
                            } else {
                                { let _pv49 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: if ct.nullish {
                                    3i64
                                } else { 2i64 }, cond_or_reg: 11i64, }; (fixups).push(_pv49) };
                            }
                            x0_slot = -1i64;
                            i = (i).wrapping_add((skip).wrapping_add(1i64));
                            true
                        } else { false }
                    } else { false }
                }
            },
            _ => false,
        };
        if handled_const_test {
            continue;
        }
        let mut handled_cap_read: bool = match ins {
            crate::source_vm::Ins::CaptureRead { slot: cr__slot, } => {
                struct _Payload { slot: u16, }
                let cr = _Payload { slot: cr__slot, };
                if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    { let _a50 = ((cr.slot) as i64); imm32(out, 9i64, _a50) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    { let _a51 = (i).wrapping_add(2i64); emit_read_cell(out, _a51, d, &mut throw_fixups) };
                    store_op(out, 0i64, d);
                    x0_slot = d;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::CaptureReadLoad { slot: cr__slot, local: cr__local, } => {
                struct _Payload { slot: u16, local: u16, }
                let cr = _Payload { slot: cr__slot, local: cr__local, };
                if (((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && (deferred_slot != ((cr.local) as i64))) {
                    { let _a52 = ((cr.slot) as i64); imm32(out, 9i64, _a52) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    { let _a53 = (i).wrapping_add(2i64); emit_read_cell(out, _a53, d, &mut throw_fixups) };
                    store_op(out, 0i64, d);
                    { let _a54 = ((cr.local) as i64); load_loc(out, 0i64, _a54) };
                    { let _a55 = (d).wrapping_add(1i64); store_op(out, 0i64, _a55) };
                    x0_slot = (d).wrapping_add(1i64);
                    i = (i).wrapping_add(3i64);
                    true
                } else if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    { let _a56 = ((cr.slot) as i64); imm32(out, 9i64, _a56) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    { let _a57 = (i).wrapping_add(2i64); emit_read_cell(out, _a57, d, &mut throw_fixups) };
                    store_op(out, 0i64, d);
                    x0_slot = d;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::CaptureReadConst { slot: cr__slot, k: cr__k, } => {
                struct _Payload { slot: u16, k: u16, }
                let cr = _Payload { slot: cr__slot, k: cr__k, };
                if ((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) {
                    { let _a58 = ((cr.slot) as i64); imm32(out, 9i64, _a58) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    { let _a59 = (i).wrapping_add(2i64); emit_read_cell(out, _a59, d, &mut throw_fixups) };
                    store_op(out, 0i64, d);
                    { let _a60: FnBuild = *(&b); let _a61 = ((cr.k) as i64); emit_const(out, code, &_a60, 0i64, _a61) };
                    { let _a62 = (d).wrapping_add(1i64); store_op(out, 0i64, _a62) };
                    x0_slot = (d).wrapping_add(1i64);
                    i = (i).wrapping_add(3i64);
                    true
                } else if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    { let _a63 = ((cr.slot) as i64); imm32(out, 9i64, _a63) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    { let _a64 = (i).wrapping_add(2i64); emit_read_cell(out, _a64, d, &mut throw_fixups) };
                    store_op(out, 0i64, d);
                    x0_slot = d;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_cap_read {
            continue;
        }
        let mut handled_seq: bool = match ins {
            crate::source_vm::Ins::StrictEqJumpUnless { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    let mut target_rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    { let _a65 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a65) };
                    { let _a66 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a66) };
                    { let _a67 = (i).wrapping_add(1i64); let _a68 = (d).wrapping_sub(2i64); emit_safepoint(out, _a67, _a68) };
                    ldr_x(out, 16i64, 19i64, 440i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        { let _a69 = (d).wrapping_sub(2i64); emit_backedge_check(out, target_rel, _a69, 2i64, &mut throw_fixups) };
                        { let _pv70 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv70) };
                        { let _a71 = ((out).len() as i64); patch_cbnz_x(out, fall, 0i64, _a71) };
                    } else {
                        { let _pv72 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 2i64, cond_or_reg: 0i64, }; (fixups).push(_pv72) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::StrictEqNotBranch { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                if ((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) {
                    let mut target_rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    { let _a73 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a73) };
                    { let _a74 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a74) };
                    { let _a75 = (i).wrapping_add(1i64); let _a76 = (d).wrapping_sub(2i64); emit_safepoint(out, _a75, _a76) };
                    ldr_x(out, 16i64, 19i64, 440i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        { let _a77 = (d).wrapping_sub(2i64); emit_backedge_check(out, target_rel, _a77, 3i64, &mut throw_fixups) };
                        { let _pv78 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv78) };
                        { let _a79 = ((out).len() as i64); patch_cbz_x(out, fall, 0i64, _a79) };
                    } else {
                        { let _pv80 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 3i64, cond_or_reg: 0i64, }; (fixups).push(_pv80) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(3i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::StrictEqNot => if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                { let _a81 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a81) };
                { let _a82 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a82) };
                { let _a83 = (i).wrapping_add(1i64); let _a84 = (d).wrapping_sub(2i64); emit_safepoint(out, _a83, _a84) };
                ldr_x(out, 16i64, 19i64, 440i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                cmp_imm(out, 0i64, 0i64);
                cset_x(out, 15i64, 0i64);
                emit_boolean(out, 0i64, 15i64);
                { let _a85 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a85) };
                x0_slot = (d).wrapping_sub(2i64);
                i = (i).wrapping_add(2i64);
                true
            } else { false },
            _ => false,
        };
        if handled_seq {
            continue;
        }
        let mut handled_nb: bool = match ins {
            crate::source_vm::Ins::NotBranch { to: nb__to, } => {
                struct _Payload { to: u32, }
                let nb = _Payload { to: nb__to, };
                if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    let mut target_rel: i64 = (((nb.to) as i64)).wrapping_sub(start);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a86 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a86) };
                    }
                    emit_truthy(out, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        { let _a87 = (d).wrapping_sub(1i64); emit_backedge_check(out, target_rel, _a87, 2i64, &mut throw_fixups) };
                        { let _pv88 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv88) };
                        { let _a89 = ((out).len() as i64); patch_cbz_x(out, fall, 0i64, _a89) };
                    } else {
                        { let _pv90 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 3i64, cond_or_reg: 0i64, }; (fixups).push(_pv90) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            _ => false,
        };
        if handled_nb {
            continue;
        }
        let mut handled_iter: bool = match ins {
            crate::source_vm::Ins::CallIterNext { done_to: ci__done_to, } => {
                struct _Payload { done_to: u32, }
                let ci = _Payload { done_to: ci__done_to, };
                {
                    let mut done_rel: i64 = (((ci.done_to) as i64)).wrapping_sub(start);
                    if ((((i).wrapping_add(8i64) <= count) && (done_rel >= 0i64)) && (done_rel < count)) {
                        let mut base: i64 = (d).wrapping_sub(2i64);
                        load_op(out, 0i64, base);
                        { let _a91 = (base).wrapping_add(1i64); load_op(out, 1i64, _a91) };
                        ldr_x(out, 16i64, 19i64, 632i64);
                        blr_x(out, 16i64);
                        cmp_imm(out, 0i64, 1i64);
                        let mut not_item: i64 = emit_b_placeholder(out);
                        mov_x(out, 0i64, 1i64);
                        store_op(out, 0i64, base);
                        { let _pv92 = BranchFix { at: emit_b_placeholder(out), target_rel: (i).wrapping_add(8i64), kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv92) };
                        { let _a93 = ((out).len() as i64); patch_b_cond(out, not_item, 1i64, _a93) };
                        cmp_imm(out, 0i64, 2i64);
                        let mut not_done: i64 = emit_b_placeholder(out);
                        { let _pv94 = BranchFix { at: emit_b_placeholder(out), target_rel: done_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv94) };
                        { let _a95 = ((out).len() as i64); patch_b_cond(out, not_done, 1i64, _a95) };
                        load_op(out, 1i64, base);
                        { let _a96 = (base).wrapping_add(1i64); load_op(out, 0i64, _a96) };
                        movz_x(out, 2i64, 0i64, 0i64);
                        movz_x(out, 7i64, 0i64, 0i64);
                        { let _a97 = (i).wrapping_add(1i64); emit_safepoint(out, _a97, base) };
                        ldr_x(out, 16i64, 19i64, 416i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                        store_op(out, 0i64, base);
                        x0_slot = base;
                        i = (i).wrapping_add(1i64);
                        true
                    } else { false }
                }
            },
            _ => false,
        };
        if handled_iter {
            continue;
        }
        let mut handled_super: bool = match ins {
            crate::source_vm::Ins::LoadGetNamed { slot: l__slot, k: l__k, } => {
                struct _Payload { slot: u16, k: u16, }
                let l = _Payload { slot: l__slot, k: l__k, };
                if (((deferred_slot != ((l.slot) as i64)) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    let mut ic_id: i64 = alloc_ic_pair(&mut b);
                    { let _a98 = ((l.slot) as i64); load_loc(out, 0i64, _a98) };
                    { let _a99 = (i).wrapping_add(2i64); emit_safepoint(out, _a99, d) };
                    { let _a100 = (site_pc).wrapping_add(1i64); imm32(out, 2i64, _a100) };
                    { let _a101: FnBuild = *(&b); let _a102 = ((l.k) as i64); emit_const(out, code, &_a101, 3i64, _a102) };
                    if (ic_id >= 0i64) {
                        imm32(out, 1i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 368i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 1i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        emit_helper_yield(out, 1i64, &mut throw_fixups, true);
                    }
                    store_op(out, 0i64, d);
                    x0_slot = d;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::LoadGetNamedStore { slot: l__slot, dst: l__dst, k: l__k, } => {
                struct _Payload { slot: u8, dst: u8, k: u16, }
                let l = _Payload { slot: l__slot, dst: l__dst, k: l__k, };
                if ((((deferred_slot != ((l.slot) as i64)) && ((i).wrapping_add(2i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) {
                    let mut ic_id: i64 = alloc_ic_pair(&mut b);
                    { let _a103 = ((l.slot) as i64); load_loc(out, 0i64, _a103) };
                    { let _a104 = (i).wrapping_add(2i64); emit_safepoint(out, _a104, d) };
                    { let _a105 = (site_pc).wrapping_add(1i64); imm32(out, 2i64, _a105) };
                    { let _a106: FnBuild = *(&b); let _a107 = ((l.k) as i64); emit_const(out, code, &_a106, 3i64, _a107) };
                    if (ic_id >= 0i64) {
                        imm32(out, 1i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 368i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 1i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        emit_helper_yield(out, 1i64, &mut throw_fixups, true);
                    }
                    { let _a108 = ((l.dst) as i64); store_loc(out, 0i64, _a108) };
                    x0_slot = -1i64;
                    i = (i).wrapping_add(3i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::LoadJumpUnless { slot: l__slot, rel: l__rel, } => {
                struct _Payload { slot: u16, rel: i16, }
                let l = _Payload { slot: l__slot, rel: l__rel, };
                if (((deferred_slot != ((l.slot) as i64)) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    let mut target_rel: i64 = ((i).wrapping_add(1i64)).wrapping_add(((l.rel) as i64));
                    { let _a109 = ((l.slot) as i64); load_loc(out, 0i64, _a109) };
                    emit_truthy(out, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 2i64, &mut throw_fixups);
                        { let _pv110 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv110) };
                        { let _a111 = ((out).len() as i64); patch_cbnz_x(out, fall, 0i64, _a111) };
                    } else {
                        { let _pv112 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 2i64, cond_or_reg: 0i64, }; (fixups).push(_pv112) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::LoadLoad { a: l__a, b: l__b, } => {
                struct _Payload { a: u16, b: u16, }
                let l = _Payload { a: l__a, b: l__b, };
                if ((((deferred_slot != ((l.a) as i64)) && (deferred_slot != ((l.b) as i64))) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    { let _a113 = ((l.a) as i64); load_loc(out, 1i64, _a113) };
                    { let _a114 = ((l.b) as i64); load_loc(out, 0i64, _a114) };
                    store_op(out, 1i64, d);
                    { let _a115 = (d).wrapping_add(1i64); store_op(out, 0i64, _a115) };
                    x0_slot = (d).wrapping_add(1i64);
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::LoadConst { slot: l__slot, k: l__k, } => {
                struct _Payload { slot: u16, k: u16, }
                let l = _Payload { slot: l__slot, k: l__k, };
                if (((deferred_slot != ((l.slot) as i64)) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    { let _a116 = ((l.slot) as i64); load_loc(out, 1i64, _a116) };
                    { let _a117: FnBuild = *(&b); let _a118 = ((l.k) as i64); emit_const(out, code, &_a117, 0i64, _a118) };
                    store_op(out, 1i64, d);
                    { let _a119 = (d).wrapping_add(1i64); store_op(out, 0i64, _a119) };
                    x0_slot = (d).wrapping_add(1i64);
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupStorePop { slot: st__slot, } => {
                struct _Payload { slot: u16, }
                let st = _Payload { slot: st__slot, };
                if ((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) {
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a120 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a120) };
                    }
                    { let _a121 = ((st.slot) as i64); store_loc(out, 0i64, _a121) };
                    x0_slot = -1i64;
                    i = (i).wrapping_add(3i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupGetNamed { k: gn__k, } => {
                struct _Payload { k: u16, }
                let gn = _Payload { k: gn__k, };
                if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    let mut ic_id: i64 = alloc_ic_pair(&mut b);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a122 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a122) };
                    }
                    { let _a123 = (i).wrapping_add(2i64); emit_safepoint(out, _a123, d) };
                    { let _a124 = (site_pc).wrapping_add(1i64); imm32(out, 2i64, _a124) };
                    { let _a125: FnBuild = *(&b); let _a126 = ((gn.k) as i64); emit_const(out, code, &_a125, 3i64, _a126) };
                    if (ic_id >= 0i64) {
                        imm32(out, 1i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 368i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 1i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        emit_helper_yield(out, 1i64, &mut throw_fixups, true);
                    }
                    store_op(out, 0i64, d);
                    x0_slot = d;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupGetNamedLoad { k: gn__k, slot: gn__slot, } => {
                struct _Payload { k: u16, slot: u16, }
                let gn = _Payload { k: gn__k, slot: gn__slot, };
                if (((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && (deferred_slot != ((gn.slot) as i64))) {
                    let mut ic_id: i64 = alloc_ic_pair(&mut b);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a127 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a127) };
                    }
                    { let _a128 = (i).wrapping_add(2i64); emit_safepoint(out, _a128, d) };
                    { let _a129 = (site_pc).wrapping_add(1i64); imm32(out, 2i64, _a129) };
                    { let _a130: FnBuild = *(&b); let _a131 = ((gn.k) as i64); emit_const(out, code, &_a130, 3i64, _a131) };
                    if (ic_id >= 0i64) {
                        imm32(out, 1i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 368i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 1i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        emit_helper_yield(out, 1i64, &mut throw_fixups, true);
                    }
                    store_op(out, 0i64, d);
                    { let _a132 = ((gn.slot) as i64); load_loc(out, 0i64, _a132) };
                    { let _a133 = (d).wrapping_add(1i64); store_op(out, 0i64, _a133) };
                    x0_slot = (d).wrapping_add(1i64);
                    i = (i).wrapping_add(3i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupAnd { to: da__to, } => {
                struct _Payload { to: u32, }
                let da = _Payload { to: da__to, };
                if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    let mut has_pop: bool = ((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(2i64)) as usize] {
                        crate::source_vm::Ins::Pop => true,
                        _ => false,
                    });
                    let mut target_rel: i64 = (((da.to) as i64)).wrapping_sub(start);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a134 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a134) };
                    }
                    emit_truthy(out, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 2i64, &mut throw_fixups);
                        { let _pv135 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv135) };
                        { let _a136 = ((out).len() as i64); patch_cbnz_x(out, fall, 0i64, _a136) };
                    } else {
                        { let _pv137 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 2i64, cond_or_reg: 0i64, }; (fixups).push(_pv137) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(if has_pop {
                        3i64
                    } else { 2i64 });
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupOr { to: dor__to, } => {
                struct _Payload { to: u32, }
                let dor = _Payload { to: dor__to, };
                if ((((i).wrapping_add(2i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) {
                    let mut has_pop: bool = ((((i).wrapping_add(3i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(3i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(3i64)) as usize] {
                        crate::source_vm::Ins::Pop => true,
                        _ => false,
                    });
                    let mut target_rel: i64 = (((dor.to) as i64)).wrapping_sub(start);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a138 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a138) };
                    }
                    emit_truthy(out, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 3i64, &mut throw_fixups);
                        { let _pv139 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv139) };
                        { let _a140 = ((out).len() as i64); patch_cbz_x(out, fall, 0i64, _a140) };
                    } else {
                        { let _pv141 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 3i64, cond_or_reg: 0i64, }; (fixups).push(_pv141) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(if has_pop {
                        4i64
                    } else { 3i64 });
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupPresent { to: dp__to, } => {
                struct _Payload { to: u32, }
                let dp = _Payload { to: dp__to, };
                if (((((i).wrapping_add(3i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(3i64)) as usize))) {
                    let mut has_pop: bool = ((((i).wrapping_add(4i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(4i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(4i64)) as usize] {
                        crate::source_vm::Ins::Pop => true,
                        _ => false,
                    });
                    let mut target_rel: i64 = (((dp.to) as i64)).wrapping_sub(start);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a142 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a142) };
                    }
                    lsr_x_imm(out, 9i64, 0i64, 32i64);
                    imm32(out, 10i64, 4293918723i64);
                    cmp_w(out, 9i64, 10i64);
                    cset_x(out, 11i64, 0i64);
                    imm32(out, 10i64, 4293918724i64);
                    cmp_w(out, 9i64, 10i64);
                    cset_x(out, 12i64, 0i64);
                    orr_x(out, 11i64, 11i64, 12i64, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 4i64, &mut throw_fixups);
                        { let _pv143 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv143) };
                        { let _a144 = ((out).len() as i64); patch_cbnz_x(out, fall, 11i64, _a144) };
                    } else {
                        { let _pv145 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 2i64, cond_or_reg: 11i64, }; (fixups).push(_pv145) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(if has_pop {
                        5i64
                    } else { 4i64 });
                    true
                } else { false }
            },
            crate::source_vm::Ins::DupNullish { to: dn__to, } => {
                struct _Payload { to: u32, }
                let dn = _Payload { to: dn__to, };
                if ((((((i).wrapping_add(4i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(2i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(3i64)) as usize))) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(4i64)) as usize))) {
                    let mut has_pop: bool = ((((i).wrapping_add(5i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(5i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(5i64)) as usize] {
                        crate::source_vm::Ins::Pop => true,
                        _ => false,
                    });
                    let mut target_rel: i64 = (((dn.to) as i64)).wrapping_sub(start);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a146 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a146) };
                    }
                    lsr_x_imm(out, 9i64, 0i64, 32i64);
                    imm32(out, 10i64, 4293918723i64);
                    cmp_w(out, 9i64, 10i64);
                    cset_x(out, 11i64, 0i64);
                    imm32(out, 10i64, 4293918724i64);
                    cmp_w(out, 9i64, 10i64);
                    cset_x(out, 12i64, 0i64);
                    orr_x(out, 11i64, 11i64, 12i64, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        emit_backedge_check(out, target_rel, d, 5i64, &mut throw_fixups);
                        { let _pv147 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv147) };
                        { let _a148 = ((out).len() as i64); patch_cbz_x(out, fall, 11i64, _a148) };
                    } else {
                        { let _pv149 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 3i64, cond_or_reg: 11i64, }; (fixups).push(_pv149) };
                    }
                    x0_slot = -1i64;
                    i = (i).wrapping_add(if has_pop {
                        6i64
                    } else { 5i64 });
                    true
                } else { false }
            },
            crate::source_vm::Ins::CapturePair { a: cp__a, b: cp__b, } => {
                struct _Payload { a: u16, b: u16, }
                let cp = _Payload { a: cp__a, b: cp__b, };
                if (((i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    { let _a150 = ((cp.a) as i64); imm32(out, 9i64, _a150) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 1i64, 21i64, 9i64);
                    { let _a151 = ((cp.b) as i64); imm32(out, 9i64, _a151) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    store_op(out, 1i64, d);
                    { let _a152 = (d).wrapping_add(1i64); store_op(out, 0i64, _a152) };
                    x0_slot = (d).wrapping_add(1i64);
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::Load { slot: l__slot, } => {
                struct _Payload { slot: u16, }
                let l = _Payload { slot: l__slot, };
                if (((deferred_slot != ((l.slot) as i64)) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) {
                    match code.ins[((abs_pc).wrapping_add(1i64)) as usize] {
                        crate::source_vm::Ins::Store { slot: st__slot, } => {
                            struct _Payload { slot: u16, }
                            let st = _Payload { slot: st__slot, };
                            {
                                { let _a153 = ((l.slot) as i64); load_loc(out, 0i64, _a153) };
                                { let _a154 = ((st.slot) as i64); store_loc(out, 0i64, _a154) };
                                x0_slot = -1i64;
                                i = (i).wrapping_add(2i64);
                                true
                            }
                        },
                        crate::source_vm::Ins::Return => if !(has_handlers) {
                            { let _a155 = ((l.slot) as i64); load_loc(out, 0i64, _a155) };
                            { let _pv156 = emit_b_placeholder(out); (ret_fixups).push(_pv156) };
                            x0_slot = -1i64;
                            i = (i).wrapping_add(2i64);
                            true
                        } else { false },
                        _ => false,
                    }
                } else { false }
            },
            crate::source_vm::Ins::Const { k: c__k, } => {
                struct _Payload { k: u16, }
                let c = _Payload { k: c__k, };
                if (((!(has_handlers) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(1i64)) as usize] {
                    crate::source_vm::Ins::Return => true,
                    _ => false,
                }) {
                    { let _a157: FnBuild = *(&b); let _a158 = ((c.k) as i64); emit_const(out, code, &_a157, 0i64, _a158) };
                    { let _pv159 = emit_b_placeholder(out); (ret_fixups).push(_pv159) };
                    x0_slot = -1i64;
                    i = (i).wrapping_add(2i64);
                    true
                } else { false }
            },
            crate::source_vm::Ins::Undefined => if (((!(has_handlers) && ((i).wrapping_add(1i64) < count)) && !(bbp_rt::idx_nobc(&(is_target)[..], ((i).wrapping_add(1i64)) as usize))) && match code.ins[((abs_pc).wrapping_add(1i64)) as usize] {
                crate::source_vm::Ins::Return => true,
                _ => false,
            }) {
                { let _a160 = crate::value::js_undefined().word; imm64(out, 0i64, _a160) };
                { let _pv161 = emit_b_placeholder(out); (ret_fixups).push(_pv161) };
                x0_slot = -1i64;
                i = (i).wrapping_add(2i64);
                true
            } else { false },
            _ => false,
        };
        if handled_super {
            continue;
        }
        let mut next_x0: i64 = -1i64;
        match ins {
            crate::source_vm::Ins::Const { k: c__k, } => {
                struct _Payload { k: u16, }
                let c = _Payload { k: c__k, };
                {
                    { let _a162: FnBuild = *(&b); let _a163 = ((c.k) as i64); emit_const(out, code, &_a162, 0i64, _a163) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::ConstTest { k: c__k, nullish: c__nullish, } => {
                struct _Payload { k: u16, nullish: bool, }
                let c = _Payload { k: c__k, nullish: c__nullish, };
                {
                    { let _a164: FnBuild = *(&b); let _a165 = ((c.k) as i64); emit_const(out, code, &_a164, 0i64, _a165) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::Undefined => {
                { let _a166 = crate::value::js_undefined().word; imm64(out, 0i64, _a166) };
                store_op(out, 0i64, d);
                next_x0 = d;
            },
            crate::source_vm::Ins::Load { slot: l__slot, } => {
                struct _Payload { slot: u16, }
                let l = _Payload { slot: l__slot, };
                {
                    if (deferred_slot == ((l.slot) as i64)) {
                        { let _a167: FnBuild = *(&b); let _a168 = ((l.slot) as i64); emit_materialize_args_if_hole(out, &_a167, _a168, i, d, &mut throw_fixups) };
                    }
                    { let _a169 = ((l.slot) as i64); load_loc(out, 0i64, _a169) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::LoadGetNamed { slot: l__slot, k: l__k, } => {
                struct _Payload { slot: u16, k: u16, }
                let l = _Payload { slot: l__slot, k: l__k, };
                {
                    if (deferred_slot == ((l.slot) as i64)) {
                        { let _a170: FnBuild = *(&b); let _a171 = ((l.slot) as i64); emit_materialize_args_if_hole(out, &_a170, _a171, i, d, &mut throw_fixups) };
                    }
                    { let _a172 = ((l.slot) as i64); load_loc(out, 0i64, _a172) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::LoadGetNamedStore { slot: l__slot, dst: l__dst, k: l__k, } => {
                struct _Payload { slot: u8, dst: u8, k: u16, }
                let l = _Payload { slot: l__slot, dst: l__dst, k: l__k, };
                {
                    if (deferred_slot == ((l.slot) as i64)) {
                        { let _a173: FnBuild = *(&b); let _a174 = ((l.slot) as i64); emit_materialize_args_if_hole(out, &_a173, _a174, i, d, &mut throw_fixups) };
                    }
                    { let _a175 = ((l.slot) as i64); load_loc(out, 0i64, _a175) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::LoadJumpUnless { slot: l__slot, rel: l__rel, } => {
                struct _Payload { slot: u16, rel: i16, }
                let l = _Payload { slot: l__slot, rel: l__rel, };
                {
                    if (deferred_slot == ((l.slot) as i64)) {
                        { let _a176: FnBuild = *(&b); let _a177 = ((l.slot) as i64); emit_materialize_args_if_hole(out, &_a176, _a177, i, d, &mut throw_fixups) };
                    }
                    { let _a178 = ((l.slot) as i64); load_loc(out, 0i64, _a178) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::LoadLoad { a: l__a, b: l__b, } => {
                struct _Payload { a: u16, b: u16, }
                let l = _Payload { a: l__a, b: l__b, };
                {
                    if (deferred_slot == ((l.a) as i64)) {
                        { let _a179: FnBuild = *(&b); let _a180 = ((l.a) as i64); emit_materialize_args_if_hole(out, &_a179, _a180, i, d, &mut throw_fixups) };
                    }
                    { let _a181 = ((l.a) as i64); load_loc(out, 0i64, _a181) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::LoadConst { slot: l__slot, k: l__k, } => {
                struct _Payload { slot: u16, k: u16, }
                let l = _Payload { slot: l__slot, k: l__k, };
                {
                    if (deferred_slot == ((l.slot) as i64)) {
                        { let _a182: FnBuild = *(&b); let _a183 = ((l.slot) as i64); emit_materialize_args_if_hole(out, &_a182, _a183, i, d, &mut throw_fixups) };
                    }
                    { let _a184 = ((l.slot) as i64); load_loc(out, 0i64, _a184) };
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::Store { slot: st__slot, } => {
                struct _Payload { slot: u16, }
                let st = _Payload { slot: st__slot, };
                {
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a185 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a185) };
                    }
                    { let _a186 = ((st.slot) as i64); store_loc(out, 0i64, _a186) };
                }
            },
            crate::source_vm::Ins::Pop => {
            },
            crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } => {
                if (x0_slot != (d).wrapping_sub(1i64)) {
                    { let _a187 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a187) };
                }
                store_op(out, 0i64, d);
                next_x0 = d;
            },
            crate::source_vm::Ins::Dup2 => {
                { let _a188 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a188) };
                { let _a189 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a189) };
                store_op(out, 0i64, d);
                { let _a190 = (d).wrapping_add(1i64); store_op(out, 1i64, _a190) };
            },
            crate::source_vm::Ins::Dup3 => {
                { let _a191 = (d).wrapping_sub(3i64); load_op(out, 0i64, _a191) };
                { let _a192 = (d).wrapping_sub(2i64); load_op(out, 1i64, _a192) };
                { let _a193 = (d).wrapping_sub(1i64); load_op(out, 2i64, _a193) };
                store_op(out, 0i64, d);
                { let _a194 = (d).wrapping_add(1i64); store_op(out, 1i64, _a194) };
                { let _a195 = (d).wrapping_add(2i64); store_op(out, 2i64, _a195) };
            },
            crate::source_vm::Ins::StrictEq | crate::source_vm::Ins::StrictEqJumpUnless { .. } | crate::source_vm::Ins::StrictEqNot | crate::source_vm::Ins::StrictEqNotBranch { .. } => {
                { let _a196 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a196) };
                { let _a197 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a197) };
                { let _a198 = (i).wrapping_add(1i64); let _a199 = (d).wrapping_sub(2i64); emit_safepoint(out, _a198, _a199) };
                ldr_x(out, 16i64, 19i64, 440i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                emit_boolean(out, 0i64, 0i64);
                { let _a200 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a200) };
                next_x0 = (d).wrapping_sub(2i64);
            },
            crate::source_vm::Ins::Not | crate::source_vm::Ins::NotBranch { .. } => {
                if (x0_slot != (d).wrapping_sub(1i64)) {
                    { let _a201 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a201) };
                }
                emit_truthy(out, 0i64);
                cmp_imm(out, 0i64, 0i64);
                cset_x(out, 15i64, 0i64);
                emit_boolean(out, 0i64, 15i64);
                { let _a202 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a202) };
                next_x0 = (d).wrapping_sub(1i64);
            },
            crate::source_vm::Ins::Binary { op: bin__op, } => {
                struct _Payload { op: u8, }
                let bin = _Payload { op: bin__op, };
                {
                    { let _a203 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a203) };
                    { let _a204 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a204) };
                    { let _a205 = bin.op; let _a206 = (i).wrapping_add(1i64); let _a207 = (d).wrapping_sub(2i64); emit_binary_op(out, _a205, _a206, _a207, &mut throw_fixups) };
                    { let _a208 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a208) };
                    next_x0 = (d).wrapping_sub(2i64);
                }
            },
            crate::source_vm::Ins::Unary { op: un__op, } => {
                struct _Payload { op: u8, }
                let un = _Payload { op: un__op, };
                {
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a209 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a209) };
                    }
                    cmp_x(out, 0i64, 27i64);
                    let mut u_slow: i64 = emit_b_placeholder(out);
                    if (un.op == 35u8) {
                        fmov_d_x(out, 0i64, 0i64);
                        fneg_d(out, 0i64, 0i64);
                        fmov_x_d(out, 0i64, 0i64);
                        emit_canon_nan(out, 0i64, 14i64);
                    } else if ((un.op == 113u8) || (un.op == 114u8)) {
                        fmov_d_x(out, 0i64, 0i64);
                        imm64(out, 14i64, 4607182418800017408u64);
                        fmov_d_x(out, 1i64, 14i64);
                        if (un.op == 113u8) {
                            fadd_d(out, 0i64, 0i64, 1i64);
                        } else {
                            fsub_d(out, 0i64, 0i64, 1i64);
                        }
                        fmov_x_d(out, 0i64, 0i64);
                        emit_canon_nan(out, 0i64, 14i64);
                    } else if (un.op == 69u8) {
                        w32(out, 3547658249i64);
                        cmp_imm(out, 9i64, 1086i64);
                        let mut u_slow2: i64 = emit_b_placeholder(out);
                        fmov_d_x(out, 0i64, 0i64);
                        fcvtzs_x_d(out, 9i64, 0i64);
                        w32(out, 707331049i64);
                        scvtf_d_w(out, 0i64, 9i64);
                        fmov_x_d(out, 0i64, 0i64);
                        let mut u_done2: i64 = emit_b_placeholder(out);
                        let mut u_sl: i64 = ((out).len() as i64);
                        patch_b_cond(out, u_slow, 2i64, u_sl);
                        patch_b_cond(out, u_slow2, 2i64, u_sl);
                        { let _a210 = (i).wrapping_add(1i64); let _a211 = (d).wrapping_sub(1i64); emit_safepoint(out, _a210, _a211) };
                        { let _a212 = ((un.op) as i64); movz_w(out, 1i64, _a212, 0i64) };
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        emit_helper_yield(out, 15i64, &mut throw_fixups, true);
                        { let _a213 = ((out).len() as i64); patch_b(out, u_done2, _a213) };
                        { let _a214 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a214) };
                        x0_slot = (d).wrapping_sub(1i64);
                        i = (i).wrapping_add(1i64);
                        continue;
                    }
                    let mut u_done: i64 = emit_b_placeholder(out);
                    { let _a215 = ((out).len() as i64); patch_b_cond(out, u_slow, 2i64, _a215) };
                    { let _a216 = (i).wrapping_add(1i64); let _a217 = (d).wrapping_sub(1i64); emit_safepoint(out, _a216, _a217) };
                    { let _a218 = ((un.op) as i64); movz_w(out, 1i64, _a218, 0i64) };
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    emit_helper_yield(out, 15i64, &mut throw_fixups, true);
                    { let _a219 = ((out).len() as i64); patch_b(out, u_done, _a219) };
                    { let _a220 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a220) };
                    next_x0 = (d).wrapping_sub(1i64);
                }
            },
            crate::source_vm::Ins::Numeric2 => {
                { let _a221 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a221) };
                { let _a222 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a222) };
                cmp_x(out, 0i64, 27i64);
                let mut n2_s1: i64 = emit_b_placeholder(out);
                cmp_x(out, 1i64, 27i64);
                let mut n2_s2: i64 = emit_b_placeholder(out);
                let mut n2_done: i64 = emit_b_placeholder(out);
                let mut n2_sl: i64 = ((out).len() as i64);
                patch_b_cond(out, n2_s1, 2i64, n2_sl);
                patch_b_cond(out, n2_s2, 2i64, n2_sl);
                { let _a223 = (i).wrapping_add(1i64); let _a224 = (d).wrapping_sub(2i64); emit_safepoint(out, _a223, _a224) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                emit_helper_yield(out, 16i64, &mut throw_fixups, true);
                { let _a225 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a225) };
                ldr_x(out, 1i64, 19i64, 352i64);
                { let _a226 = (d).wrapping_sub(1i64); store_op(out, 1i64, _a226) };
                { let _a227 = ((out).len() as i64); patch_b(out, n2_done, _a227) };
            },
            crate::source_vm::Ins::Jump { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut target_rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if (target_rel <= i) {
                        { let _a228 = crate::gs_std_std::max__i64(1i64, ((i).wrapping_sub(target_rel)).wrapping_add(1i64)); emit_backedge_check(out, target_rel, d, _a228, &mut throw_fixups) };
                    }
                    { let _pv229 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv229) };
                }
            },
            crate::source_vm::Ins::JumpUnless { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut target_rel: i64 = (((j.to) as i64)).wrapping_sub(start);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a230 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a230) };
                    }
                    emit_truthy(out, 0i64);
                    if (target_rel <= i) {
                        let mut fall: i64 = emit_b_placeholder(out);
                        { let _a231 = (d).wrapping_sub(1i64); let _a232 = crate::gs_std_std::max__i64(1i64, ((i).wrapping_sub(target_rel)).wrapping_add(1i64)); emit_backedge_check(out, target_rel, _a231, _a232, &mut throw_fixups) };
                        { let _pv233 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv233) };
                        { let _a234 = ((out).len() as i64); patch_cbnz_x(out, fall, 0i64, _a234) };
                    } else {
                        { let _pv235 = BranchFix { at: emit_b_placeholder(out), target_rel: target_rel, kind: 2i64, cond_or_reg: 0i64, }; (fixups).push(_pv235) };
                    }
                }
            },
            crate::source_vm::Ins::Return => {
                if (x0_slot != (d).wrapping_sub(1i64)) {
                    { let _a236 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a236) };
                }
                if has_handlers {
                    ldr_x(out, 9i64, 29i64, 120i64);
                    let mut direct_ret: i64 = emit_b_placeholder(out);
                    let mut fin_loop: i64 = ((out).len() as i64);
                    let mut no_more: i64 = emit_b_placeholder(out);
                    sub_imm(out, 9i64, 9i64, 1i64);
                    str_x(out, 9i64, 29i64, 120i64);
                    ldr_x(out, 10i64, 29i64, 112i64);
                    add_x(out, 11i64, 10i64, 9i64, 5i64);
                    ldr_x(out, 12i64, 11i64, 0i64);
                    cmp_imm(out, 12i64, 1i64);
                    { let _a237 = b_cond((fin_loop).wrapping_sub(((out).len() as i64)), 1i64); w32(out, _a237) };
                    ldr_x(out, 13i64, 11i64, 8i64);
                    movz_x(out, 14i64, 3i64, 0i64);
                    str_x(out, 14i64, 11i64, 0i64);
                    str_x(out, 0i64, 11i64, 24i64);
                    add_imm(out, 9i64, 9i64, 1i64);
                    str_x(out, 9i64, 29i64, 120i64);
                    { let _pv238 = BranchFix { at: emit_b_placeholder(out), target_rel: -2i64, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv238) };
                    { let _a239 = ((out).len() as i64); patch_cbz_x(out, no_more, 9i64, _a239) };
                    { let _a240 = ((out).len() as i64); patch_cbz_x(out, direct_ret, 9i64, _a240) };
                }
                { let _pv241 = emit_b_placeholder(out); (ret_fixups).push(_pv241) };
            },
            crate::source_vm::Ins::NewObject { bare: no__bare, } => {
                struct _Payload { bare: bool, }
                let no = _Payload { bare: no__bare, };
                {
                    { let _a242 = (i).wrapping_add(1i64); emit_safepoint(out, _a242, d) };
                    movz_w(out, 0i64, 0i64, 0i64);
                    { let _a243 = if no.bare {
                        16i64
                    } else { 0i64 }; movz_w(out, 1i64, _a243, 0i64) };
                    movz_w(out, 2i64, 0i64, 0i64);
                    ldr_x(out, 16i64, 19i64, 424i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::NewArray => {
                { let _a244 = (i).wrapping_add(1i64); emit_safepoint(out, _a244, d) };
                movz_w(out, 0i64, 1i64, 0i64);
                movz_w(out, 1i64, 0i64, 0i64);
                movz_w(out, 2i64, 0i64, 0i64);
                ldr_x(out, 16i64, 19i64, 424i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                store_op(out, 0i64, d);
            },
            crate::source_vm::Ins::NewCell { immutable: nc__immutable, sealable: nc__sealable, } => {
                struct _Payload { immutable: bool, sealable: bool, }
                let nc = _Payload { immutable: nc__immutable, sealable: nc__sealable, };
                {
                    { let _a245 = (i).wrapping_add(1i64); emit_safepoint(out, _a245, d) };
                    movz_w(out, 0i64, 3i64, 0i64);
                    { let _a246 = if nc.immutable {
                        2i64
                    } else { 0i64 }; movz_w(out, 1i64, _a246, 0i64) };
                    { let _a247 = if nc.sealable {
                        1i64
                    } else { 0i64 }; movz_w(out, 2i64, _a247, 0i64) };
                    ldr_x(out, 16i64, 19i64, 424i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::Closure { child: cl__child, home: cl__home, } => {
                struct _Payload { child: u16, home: bool, }
                let cl = _Payload { child: cl__child, home: cl__home, };
                {
                    let mut cfid: i64 = ((code.children[((f.children).wrapping_add(((cl.child) as u32))) as usize]) as i64);
                    let mut ncaps: i64 = ((code.functions[(cfid) as usize].captures) as i64);
                    let mut base: i64 = (d).wrapping_sub(ncaps);
                    { let _a248 = (i).wrapping_add(1i64); emit_safepoint(out, _a248, base) };
                    imm32(out, 0i64, cfid);
                    imm32(out, 1i64, ncaps);
                    { let _a249 = (base).wrapping_mul(8i64); add_imm(out, 2i64, 25i64, _a249) };
                    if cl.home {
                        { let _a250 = (base).wrapping_sub(1i64); load_op(out, 3i64, _a250) };
                    } else {
                        { let _a251 = crate::value::js_undefined().word; imm64(out, 3i64, _a251) };
                    }
                    ldr_x(out, 16i64, 19i64, 432i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, base);
                }
            },
            crate::source_vm::Ins::Capture { slot: cp__slot, } => {
                struct _Payload { slot: u16, }
                let cp = _Payload { slot: cp__slot, };
                {
                    { let _a252 = ((cp.slot) as i64); imm32(out, 9i64, _a252) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::CaptureRead { slot: cp__slot, } => {
                struct _Payload { slot: u16, }
                let cp = _Payload { slot: cp__slot, };
                {
                    { let _a253 = ((cp.slot) as i64); imm32(out, 9i64, _a253) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::CaptureReadLoad { slot: cp__slot, local: cp__local, } => {
                struct _Payload { slot: u16, local: u16, }
                let cp = _Payload { slot: cp__slot, local: cp__local, };
                {
                    { let _a254 = ((cp.slot) as i64); imm32(out, 9i64, _a254) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::CaptureReadConst { slot: cp__slot, k: cp__k, } => {
                struct _Payload { slot: u16, k: u16, }
                let cp = _Payload { slot: cp__slot, k: cp__k, };
                {
                    { let _a255 = ((cp.slot) as i64); imm32(out, 9i64, _a255) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::CapturePair { a: cp__a, b: cp__b, } => {
                struct _Payload { a: u16, b: u16, }
                let cp = _Payload { a: cp__a, b: cp__b, };
                {
                    { let _a256 = ((cp.a) as i64); imm32(out, 9i64, _a256) };
                    add_x(out, 9i64, 26i64, 9i64, 0i64);
                    ldr_x_idx(out, 0i64, 21i64, 9i64);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::ReadCell => {
                { let _a257 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a257) };
                { let _a258 = (i).wrapping_add(1i64); let _a259 = (d).wrapping_sub(1i64); emit_read_cell(out, _a258, _a259, &mut throw_fixups) };
                { let _a260 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a260) };
            },
            crate::source_vm::Ins::InitCell => {
                { let _a261 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a261) };
                { let _a262 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a262) };
                { let _a263 = (i).wrapping_add(1i64); let _a264 = (d).wrapping_sub(2i64); emit_init_cell(out, _a263, _a264, &mut throw_fixups) };
            },
            crate::source_vm::Ins::WriteCell => {
                { let _a265 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a265) };
                { let _a266 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a266) };
                { let _a267 = (i).wrapping_add(1i64); let _a268 = (d).wrapping_sub(2i64); emit_write_cell(out, _a267, _a268, &mut throw_fixups) };
            },
            crate::source_vm::Ins::GetNamed { k: gn__k, } => {
                struct _Payload { k: u16, }
                let gn = _Payload { k: gn__k, };
                {
                    let mut ic_id: i64 = alloc_ic_pair(&mut b);
                    if (x0_slot != (d).wrapping_sub(1i64)) {
                        { let _a269 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a269) };
                    }
                    { let _a270 = (i).wrapping_add(1i64); let _a271 = (d).wrapping_sub(1i64); emit_safepoint(out, _a270, _a271) };
                    imm32(out, 2i64, site_pc);
                    { let _a272: FnBuild = *(&b); let _a273 = ((gn.k) as i64); emit_const(out, code, &_a272, 3i64, _a273) };
                    if (ic_id >= 0i64) {
                        imm32(out, 1i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 368i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 1i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        emit_helper_yield(out, 1i64, &mut throw_fixups, true);
                    }
                    { let _a274 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a274) };
                    next_x0 = (d).wrapping_sub(1i64);
                }
            },
            crate::source_vm::Ins::SetNamed { k: sn__k, strict: sn__strict, } => {
                struct _Payload { k: u16, strict: bool, }
                let sn = _Payload { k: sn__k, strict: sn__strict, };
                {
                    let mut ic_id: i64 = alloc_ic(&mut b);
                    { let _a275 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a275) };
                    { let _a276 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a276) };
                    { let _a277 = (i).wrapping_add(1i64); let _a278 = (d).wrapping_sub(2i64); emit_safepoint(out, _a277, _a278) };
                    imm32(out, 3i64, site_pc);
                    { let _a279: FnBuild = *(&b); let _a280 = ((sn.k) as i64); emit_const(out, code, &_a279, 4i64, _a280) };
                    { let _a281 = if sn.strict {
                        1i64
                    } else { 0i64 }; movz_w(out, 5i64, _a281, 0i64) };
                    if (ic_id >= 0i64) {
                        imm32(out, 2i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 376i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 2i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        stp_x(out, 4i64, 5i64, 19i64, 312i64);
                        emit_helper_yield(out, 2i64, &mut throw_fixups, true);
                    }
                    { let _a282 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a282) };
                }
            },
            crate::source_vm::Ins::DefineNamed { k: dn__k, half: dn__half, } => {
                struct _Payload { k: u16, half: u8, }
                let dn = _Payload { k: dn__k, half: dn__half, };
                {
                    { let _a283 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a283) };
                    { let _a284 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a284) };
                    { let _a285 = (i).wrapping_add(1i64); let _a286 = (d).wrapping_sub(2i64); emit_safepoint(out, _a285, _a286) };
                    imm32(out, 2i64, site_pc);
                    { let _a287: FnBuild = *(&b); let _a288 = ((dn.k) as i64); emit_const(out, code, &_a287, 3i64, _a288) };
                    { let _a289 = ((dn.half) as i64); movz_w(out, 4i64, _a289, 0i64) };
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    stp_x(out, 2i64, 3i64, 19i64, 296i64);
                    str_x(out, 4i64, 19i64, 312i64);
                    mov_x(out, 5i64, 4i64);
                    mov_x(out, 4i64, 3i64);
                    mov_x(out, 3i64, 2i64);
                    mov_x(out, 2i64, 1i64);
                    mov_x(out, 1i64, 0i64);
                    mov_x(out, 0i64, 19i64);
                    ldr_x(out, 16i64, 19i64, 704i64);
                    blr_x(out, 16i64);
                    ldp_x(out, 20i64, 21i64, 19i64, 32i64);
                    ldp_x(out, 22i64, 23i64, 19i64, 48i64);
                    lsr_x_imm(out, 9i64, 0i64, 32i64);
                    imm32(out, 10i64, 4293918722i64);
                    cmp_w(out, 9i64, 10i64);
                    let mut dn_ok: i64 = emit_b_placeholder(out);
                    emit_yield_call(out, 20i64);
                    { let _a_dn = ((out).len() as i64); patch_b_cond(out, dn_ok, 1i64, _a_dn) };
                    emit_status_check(out, &mut throw_fixups);
                    { let _a290 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a290) };
                }
            },
            crate::source_vm::Ins::GetIndexed => {
                { let _a291 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a291) };
                { let _a292 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a292) };
                { let _a293 = (i).wrapping_add(1i64); let _a294 = (d).wrapping_sub(2i64); emit_safepoint(out, _a293, _a294) };
                imm32(out, 2i64, site_pc);
                ldr_x(out, 16i64, 19i64, 392i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                { let _a295 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a295) };
            },
            crate::source_vm::Ins::SetIndexed { strict: si__strict, } => {
                struct _Payload { strict: bool, }
                let si = _Payload { strict: si__strict, };
                {
                    { let _a296 = (d).wrapping_sub(3i64); load_op(out, 0i64, _a296) };
                    { let _a297 = (d).wrapping_sub(2i64); load_op(out, 1i64, _a297) };
                    { let _a298 = (d).wrapping_sub(1i64); load_op(out, 2i64, _a298) };
                    { let _a299 = (i).wrapping_add(1i64); let _a300 = (d).wrapping_sub(3i64); emit_safepoint(out, _a299, _a300) };
                    { let _a301 = if si.strict {
                        1i64
                    } else { 0i64 }; movz_w(out, 3i64, _a301, 0i64) };
                    ldr_x(out, 16i64, 19i64, 400i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    { let _a302 = (d).wrapping_sub(3i64); store_op(out, 0i64, _a302) };
                }
            },
            crate::source_vm::Ins::DefineIndexed { half: di__half, } => {
                struct _Payload { half: u8, }
                let di = _Payload { half: di__half, };
                {
                    { let _a303 = (d).wrapping_sub(3i64); load_op(out, 0i64, _a303) };
                    { let _a304 = (d).wrapping_sub(2i64); load_op(out, 1i64, _a304) };
                    { let _a305 = (d).wrapping_sub(1i64); load_op(out, 2i64, _a305) };
                    { let _a306 = (i).wrapping_add(1i64); let _a307 = (d).wrapping_sub(3i64); emit_safepoint(out, _a306, _a307) };
                    { let _a308 = ((di.half) as i64); movz_w(out, 3i64, _a308, 0i64) };
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    stp_x(out, 2i64, 3i64, 19i64, 296i64);
                    emit_helper_yield(out, 21i64, &mut throw_fixups, true);
                    { let _a309 = (d).wrapping_sub(3i64); store_op(out, 0i64, _a309) };
                }
            },
            crate::source_vm::Ins::GetGlobal { k: gg__k, throws: gg__throws, } => {
                struct _Payload { k: u16, throws: bool, }
                let gg = _Payload { k: gg__k, throws: gg__throws, };
                {
                    let mut ic_id: i64 = alloc_ic(&mut b);
                    { let _a310 = (i).wrapping_add(1i64); emit_safepoint(out, _a310, d) };
                    imm32(out, 1i64, site_pc);
                    { let _a311: FnBuild = *(&b); let _a312 = ((gg.k) as i64); emit_const(out, code, &_a311, 2i64, _a312) };
                    { let _a313 = if gg.throws {
                        1i64
                    } else { 0i64 }; movz_w(out, 3i64, _a313, 0i64) };
                    if (ic_id >= 0i64) {
                        imm32(out, 0i64, ic_id);
                        ldr_x(out, 16i64, 19i64, 384i64);
                        blr_x(out, 16i64);
                        emit_status_check(out, &mut throw_fixups);
                    } else {
                        imm32(out, 0i64, -1i64);
                        stp_x(out, 0i64, 1i64, 19i64, 280i64);
                        stp_x(out, 2i64, 3i64, 19i64, 296i64);
                        emit_helper_yield(out, 3i64, &mut throw_fixups, true);
                    }
                    store_op(out, 0i64, d);
                    next_x0 = d;
                }
            },
            crate::source_vm::Ins::GlobalOp { op: go__op, k: go__k, } => {
                struct _Payload { op: u8, k: u16, }
                let go = _Payload { op: go__op, k: go__k, };
                {
                    let mut has_val: bool = (((((go.op == 108u8) || (go.op == 150u8)) || (go.op == 139u8)) || (go.op == 110u8)) || (go.op == 143u8));
                    let mut base: i64 = if has_val {
                        (d).wrapping_sub(1i64)
                    } else { d };
                    { let _a314 = (i).wrapping_add(1i64); emit_safepoint(out, _a314, base) };
                    { let _a315 = ((go.op) as i64); movz_w(out, 0i64, _a315, 0i64) };
                    { let _a316: FnBuild = *(&b); let _a317 = ((go.k) as i64); emit_const(out, code, &_a316, 1i64, _a317) };
                    if has_val {
                        { let _a318 = (d).wrapping_sub(1i64); load_op(out, 2i64, _a318) };
                    } else {
                        { let _a319 = crate::value::js_undefined().word; imm64(out, 2i64, _a319) };
                    }
                    { let _a320 = (if has_val {
                        1i64
                    } else { 0i64 } | if b.strict {
                        2i64
                    } else { 0i64 }); movz_w(out, 3i64, _a320, 0i64) };
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    stp_x(out, 2i64, 3i64, 19i64, 296i64);
                    emit_helper_yield(out, 30i64, &mut throw_fixups, true);
                    if (((go.op == 108u8) || (go.op == 150u8)) || (go.op == 142u8)) {
                        store_op(out, 0i64, base);
                    }
                }
            },
            crate::source_vm::Ins::Global => {
                { let _a321 = (i).wrapping_add(1i64); emit_safepoint(out, _a321, d) };
                emit_helper_yield(out, 47i64, &mut throw_fixups, true);
                store_op(out, 0i64, d);
            },
            crate::source_vm::Ins::Call { argc: cl__argc, } => {
                struct _Payload { argc: u16, }
                let cl = _Payload { argc: cl__argc, };
                {
                    let mut argc: i64 = ((cl.argc) as i64);
                    let mut base: i64 = ((d).wrapping_sub(argc)).wrapping_sub(1i64);
                    load_op(out, 0i64, base);
                    { let _a322 = crate::value::js_undefined().word; imm64(out, 1i64, _a322) };
                    imm32(out, 2i64, argc);
                    if (argc > 0i64) {
                        { let _a323 = (base).wrapping_add(1i64); load_op(out, 3i64, _a323) };
                    }
                    if (argc > 1i64) {
                        { let _a324 = (base).wrapping_add(2i64); load_op(out, 4i64, _a324) };
                    }
                    if (argc > 2i64) {
                        { let _a325 = (base).wrapping_add(3i64); load_op(out, 5i64, _a325) };
                    }
                    if (argc > 3i64) {
                        { let _a326 = (base).wrapping_add(4i64); load_op(out, 6i64, _a326) };
                    }
                    if (argc > 4i64) {
                        { let _a327 = ((base).wrapping_add(5i64)).wrapping_mul(8i64); add_imm(out, 7i64, 25i64, _a327) };
                    } else {
                        movz_x(out, 7i64, 0i64, 0i64);
                    }
                    { let _a328 = (i).wrapping_add(1i64); emit_safepoint(out, _a328, base) };
                    ldr_x(out, 16i64, 19i64, 408i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, base);
                    next_x0 = base;
                }
            },
            crate::source_vm::Ins::CallMethod { argc: cm__argc, } => {
                struct _Payload { argc: u16, }
                let cm = _Payload { argc: cm__argc, };
                {
                    let mut argc: i64 = ((cm.argc) as i64);
                    let mut base: i64 = ((d).wrapping_sub(argc)).wrapping_sub(2i64);
                    load_op(out, 1i64, base);
                    { let _a329 = (base).wrapping_add(1i64); load_op(out, 0i64, _a329) };
                    imm32(out, 2i64, argc);
                    if (argc > 0i64) {
                        { let _a330 = (base).wrapping_add(2i64); load_op(out, 3i64, _a330) };
                    }
                    if (argc > 1i64) {
                        { let _a331 = (base).wrapping_add(3i64); load_op(out, 4i64, _a331) };
                    }
                    if (argc > 2i64) {
                        { let _a332 = (base).wrapping_add(4i64); load_op(out, 5i64, _a332) };
                    }
                    if (argc > 3i64) {
                        { let _a333 = (base).wrapping_add(5i64); load_op(out, 6i64, _a333) };
                    }
                    if (argc > 4i64) {
                        { let _a334 = ((base).wrapping_add(6i64)).wrapping_mul(8i64); add_imm(out, 7i64, 25i64, _a334) };
                    } else {
                        movz_x(out, 7i64, 0i64, 0i64);
                    }
                    { let _a335 = (i).wrapping_add(1i64); emit_safepoint(out, _a335, base) };
                    ldr_x(out, 16i64, 19i64, 416i64);
                    blr_x(out, 16i64);
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, base);
                    next_x0 = base;
                }
            },
            crate::source_vm::Ins::CallIterNext { .. } => {
                let mut base: i64 = (d).wrapping_sub(2i64);
                load_op(out, 1i64, base);
                { let _a336 = (base).wrapping_add(1i64); load_op(out, 0i64, _a336) };
                movz_x(out, 2i64, 0i64, 0i64);
                movz_x(out, 7i64, 0i64, 0i64);
                { let _a337 = (i).wrapping_add(1i64); emit_safepoint(out, _a337, base) };
                ldr_x(out, 16i64, 19i64, 416i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                store_op(out, 0i64, base);
            },
            crate::source_vm::Ins::Construct { argc: cs__argc, } => {
                struct _Payload { argc: u16, }
                let cs = _Payload { argc: cs__argc, };
                {
                    let mut argc: i64 = ((cs.argc) as i64);
                    let mut base: i64 = ((d).wrapping_sub(argc)).wrapping_sub(1i64);
                    load_op(out, 0i64, base);
                    { let _a338 = crate::value::js_undefined().word; imm64(out, 1i64, _a338) };
                    imm32(out, 2i64, argc);
                    if (argc > 0i64) {
                        { let _a339 = (base).wrapping_add(1i64); load_op(out, 3i64, _a339) };
                    }
                    if (argc > 1i64) {
                        { let _a340 = (base).wrapping_add(2i64); load_op(out, 4i64, _a340) };
                    }
                    if (argc > 2i64) {
                        { let _a341 = (base).wrapping_add(3i64); load_op(out, 5i64, _a341) };
                    }
                    if (argc > 3i64) {
                        { let _a342 = (base).wrapping_add(4i64); load_op(out, 6i64, _a342) };
                    }
                    if (argc > 4i64) {
                        { let _a343 = ((base).wrapping_add(5i64)).wrapping_mul(8i64); add_imm(out, 7i64, 25i64, _a343) };
                    } else {
                        movz_x(out, 7i64, 0i64, 0i64);
                    }
                    { let _a344 = (i).wrapping_add(1i64); emit_safepoint(out, _a344, base) };
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    stp_x(out, 2i64, 3i64, 19i64, 296i64);
                    stp_x(out, 4i64, 5i64, 19i64, 312i64);
                    stp_x(out, 6i64, 7i64, 19i64, 328i64);
                    mov_x(out, 1i64, 0i64);
                    mov_x(out, 0i64, 19i64);
                    ldr_x(out, 16i64, 19i64, 712i64);
                    blr_x(out, 16i64);
                    ldp_x(out, 20i64, 21i64, 19i64, 32i64);
                    ldp_x(out, 22i64, 23i64, 19i64, 48i64);
                    lsr_x_imm(out, 9i64, 0i64, 32i64);
                    imm32(out, 10i64, 4293918722i64);
                    cmp_w(out, 9i64, 10i64);
                    let mut cs_ok: i64 = emit_b_placeholder(out);
                    emit_yield_call(out, 31i64);
                    { let _a_cs = ((out).len() as i64); patch_b_cond(out, cs_ok, 1i64, _a_cs) };
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, base);
                }
            },
            crate::source_vm::Ins::CallSpread { method: cs__method, } => {
                struct _Payload { method: bool, }
                let cs = _Payload { method: cs__method, };
                {
                    let mut base: i64 = if cs.method {
                        (d).wrapping_sub(3i64)
                    } else { (d).wrapping_sub(2i64) };
                    if cs.method {
                        load_op(out, 1i64, base);
                        { let _a345 = (base).wrapping_add(1i64); load_op(out, 0i64, _a345) };
                        { let _a346 = (base).wrapping_add(2i64); load_op(out, 2i64, _a346) };
                    } else {
                        load_op(out, 0i64, base);
                        { let _a347 = crate::value::js_undefined().word; imm64(out, 1i64, _a347) };
                        { let _a348 = (base).wrapping_add(1i64); load_op(out, 2i64, _a348) };
                    }
                    { let _a349 = if cs.method {
                        1i64
                    } else { 0i64 }; movz_w(out, 3i64, _a349, 0i64) };
                    { let _a350 = (i).wrapping_add(1i64); emit_safepoint(out, _a350, base) };
                    let mut sp_ne: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
                    let mut sp_hs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
                    let mut sp_hi: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
                    let mut sp_eq: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
                    lsr_x_imm(out, 9i64, 2i64, 32i64);
                    imm32(out, 10i64, 4293918728i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_ne).push(_p) };
                    mov_w(out, 9i64, 2i64);
                    ldr_x(out, 10i64, 19i64, 88i64);
                    ldr_w(out, 10i64, 10i64, 8i64);
                    cmp_x(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_hs).push(_p) };
                    emit_node_ptr(out, 11i64, 2i64, 10i64);
                    ldrsb_w(out, 10i64, 11i64, 0i64);
                    cmp_w_imm(out, 10i64, 1i64);
                    { let _p = emit_b_placeholder(out); (sp_ne).push(_p) };
                    ldrb(out, 10i64, 11i64, 1i64);
                    movz_w(out, 12i64, 1i64, 0i64);
                    tst_w(out, 10i64, 12i64);
                    { let _p = emit_b_placeholder(out); (sp_ne).push(_p) };
                    ldr_w(out, 10i64, 11i64, 16i64);
                    movz_w(out, 12i64, 16i64, 0i64);
                    tst_w(out, 10i64, 12i64);
                    { let _p = emit_b_placeholder(out); (sp_ne).push(_p) };
                    ldr_w(out, 12i64, 11i64, 20i64);
                    cmp_w_imm(out, 12i64, 4i64);
                    { let _p = emit_b_placeholder(out); (sp_hi).push(_p) };
                    ldr_w(out, 10i64, 11i64, 28i64);
                    cmp_w(out, 12i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_hi).push(_p) };
                    ldr_w(out, 10i64, 11i64, 24i64);
                    add_x(out, 11i64, 21i64, 10i64, 3i64);
                    let mut sp_len0: i64 = emit_b_placeholder(out);
                    ldr_x(out, 13i64, 11i64, 0i64);
                    lsr_x_imm(out, 9i64, 13i64, 32i64);
                    imm32(out, 10i64, 4293918721i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    imm32(out, 10i64, 4293918722i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    cmp_w_imm(out, 12i64, 1i64);
                    let mut sp_len1: i64 = emit_b_placeholder(out);
                    ldr_x(out, 14i64, 11i64, 8i64);
                    lsr_x_imm(out, 9i64, 14i64, 32i64);
                    imm32(out, 10i64, 4293918721i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    imm32(out, 10i64, 4293918722i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    cmp_w_imm(out, 12i64, 2i64);
                    let mut sp_len2: i64 = emit_b_placeholder(out);
                    ldr_x(out, 15i64, 11i64, 16i64);
                    lsr_x_imm(out, 9i64, 15i64, 32i64);
                    imm32(out, 10i64, 4293918721i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    imm32(out, 10i64, 4293918722i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    cmp_w_imm(out, 12i64, 3i64);
                    let mut sp_len3: i64 = emit_b_placeholder(out);
                    ldr_x(out, 16i64, 11i64, 24i64);
                    lsr_x_imm(out, 9i64, 16i64, 32i64);
                    imm32(out, 10i64, 4293918721i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    imm32(out, 10i64, 4293918722i64);
                    cmp_w(out, 9i64, 10i64);
                    { let _p = emit_b_placeholder(out); (sp_eq).push(_p) };
                    let mut sp_fast: i64 = ((out).len() as i64);
                    patch_cbz_w(out, sp_len0, 12i64, sp_fast);
                    patch_b_cond(out, sp_len1, 0i64, sp_fast);
                    patch_b_cond(out, sp_len2, 0i64, sp_fast);
                    patch_b_cond(out, sp_len3, 0i64, sp_fast);
                    mov_w(out, 2i64, 12i64);
                    mov_x(out, 3i64, 13i64);
                    mov_x(out, 4i64, 14i64);
                    mov_x(out, 5i64, 15i64);
                    mov_x(out, 6i64, 16i64);
                    movz_x(out, 7i64, 0i64, 0i64);
                    ldr_x(out, 16i64, 19i64, if cs.method { 416i64 } else { 408i64 });
                    blr_x(out, 16i64);
                    let mut sp_done: i64 = emit_b_placeholder(out);
                    let mut sp_slow: i64 = ((out).len() as i64);
                    for &p in (sp_ne)[..].iter() { patch_b_cond(out, p, 1i64, sp_slow); }
                    for &p in (sp_hs)[..].iter() { patch_b_cond(out, p, 2i64, sp_slow); }
                    for &p in (sp_hi)[..].iter() { patch_b_cond(out, p, 8i64, sp_slow); }
                    for &p in (sp_eq)[..].iter() { patch_b_cond(out, p, 0i64, sp_slow); }
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    stp_x(out, 2i64, 3i64, 19i64, 296i64);
                    emit_yield_call(out, 32i64);
                    { let _a_spd = ((out).len() as i64); patch_b(out, sp_done, _a_spd) };
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, base);
                }
            },
            crate::source_vm::Ins::ConstructSpread => {
                let mut base: i64 = (d).wrapping_sub(2i64);
                load_op(out, 0i64, base);
                { let _a351 = crate::value::js_undefined().word; imm64(out, 1i64, _a351) };
                { let _a352 = (base).wrapping_add(1i64); load_op(out, 2i64, _a352) };
                movz_w(out, 3i64, 2i64, 0i64);
                { let _a353 = (i).wrapping_add(1i64); emit_safepoint(out, _a353, base) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                stp_x(out, 2i64, 3i64, 19i64, 296i64);
                emit_helper_yield(out, 32i64, &mut throw_fixups, true);
                store_op(out, 0i64, base);
            },
            crate::source_vm::Ins::Append => {
                { let _a354 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a354) };
                { let _a355 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a355) };
                { let _a356 = (i).wrapping_add(1i64); let _a357 = (d).wrapping_sub(2i64); emit_safepoint(out, _a356, _a357) };
                ldr_x(out, 16i64, 19i64, 624i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                { let _a358 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a358) };
                next_x0 = (d).wrapping_sub(2i64);
            },
            crate::source_vm::Ins::AppendHole => {
                { let _a359 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a359) };
                { let _a360 = (i).wrapping_add(1i64); let _a361 = (d).wrapping_sub(1i64); emit_safepoint(out, _a360, _a361) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 23i64, &mut throw_fixups, true);
                { let _a362 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a362) };
            },
            crate::source_vm::Ins::SetProto => {
                { let _a363 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a363) };
                { let _a364 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a364) };
                { let _a365 = (i).wrapping_add(1i64); let _a366 = (d).wrapping_sub(2i64); emit_safepoint(out, _a365, _a366) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                emit_helper_yield(out, 24i64, &mut throw_fixups, true);
                { let _a367 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a367) };
            },
            crate::source_vm::Ins::Delete { strict: dl__strict, } => {
                struct _Payload { strict: bool, }
                let dl = _Payload { strict: dl__strict, };
                {
                    { let _a368 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a368) };
                    { let _a369 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a369) };
                    { let _a370 = if dl.strict {
                        1i64
                    } else { 0i64 }; movz_w(out, 2i64, _a370, 0i64) };
                    { let _a371 = (i).wrapping_add(1i64); let _a372 = (d).wrapping_sub(2i64); emit_safepoint(out, _a371, _a372) };
                    stp_x(out, 0i64, 1i64, 19i64, 280i64);
                    str_x(out, 2i64, 19i64, 296i64);
                    emit_helper_yield(out, 25i64, &mut throw_fixups, true);
                    { let _a373 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a373) };
                }
            },
            crate::source_vm::Ins::In => {
                { let _a374 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a374) };
                { let _a375 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a375) };
                { let _a376 = (i).wrapping_add(1i64); let _a377 = (d).wrapping_sub(2i64); emit_safepoint(out, _a376, _a377) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                mov_x(out, 2i64, 1i64);
                mov_x(out, 1i64, 0i64);
                mov_x(out, 0i64, 19i64);
                ldr_x(out, 16i64, 19i64, 728i64);
                blr_x(out, 16i64);
                ldp_x(out, 20i64, 21i64, 19i64, 32i64);
                ldp_x(out, 22i64, 23i64, 19i64, 48i64);
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918722i64);
                cmp_w(out, 9i64, 10i64);
                let mut in_ok: i64 = emit_b_placeholder(out);
                emit_yield_call(out, 26i64);
                { let _a_in = ((out).len() as i64); patch_b_cond(out, in_ok, 1i64, _a_in) };
                emit_status_check(out, &mut throw_fixups);
                { let _a378 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a378) };
            },
            crate::source_vm::Ins::Instanceof => {
                { let _a379 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a379) };
                { let _a380 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a380) };
                { let _a381 = (i).wrapping_add(1i64); let _a382 = (d).wrapping_sub(2i64); emit_safepoint(out, _a381, _a382) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                emit_helper_yield(out, 27i64, &mut throw_fixups, true);
                { let _a383 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a383) };
            },
            crate::source_vm::Ins::TypeOf => {
                { let _a384 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a384) };
                { let _a385 = (i).wrapping_add(1i64); let _a386 = (d).wrapping_sub(1i64); emit_safepoint(out, _a385, _a386) };
                ldr_x(out, 16i64, 19i64, 456i64);
                blr_x(out, 16i64);
                emit_status_check(out, &mut throw_fixups);
                { let _a387 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a387) };
            },
            crate::source_vm::Ins::ToString => {
                { let _a388 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a388) };
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918727i64);
                cmp_w(out, 9i64, 10i64);
                let mut ts_ok: i64 = emit_b_placeholder(out);
                { let _a389 = (i).wrapping_add(1i64); let _a390 = (d).wrapping_sub(1i64); emit_safepoint(out, _a389, _a390) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 28i64, &mut throw_fixups, true);
                { let _a391 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a391) };
                { let _a392 = ((out).len() as i64); patch_b_cond(out, ts_ok, 0i64, _a392) };
            },
            crate::source_vm::Ins::This { sloppy: th__sloppy, } => {
                struct _Payload { sloppy: bool, }
                let th = _Payload { sloppy: th__sloppy, };
                {
                    ldr_x(out, 0i64, 29i64, 56i64);
                    if (th.sloppy && !(b.strict)) {
                        lsr_x_imm(out, 9i64, 0i64, 32i64);
                        imm32(out, 10i64, 4293918728i64);
                        cmp_w(out, 9i64, 10i64);
                        let mut t_ok: i64 = emit_b_placeholder(out);
                        { let _a393 = (i).wrapping_add(1i64); emit_safepoint(out, _a393, d) };
                        str_x(out, 0i64, 19i64, 280i64);
                        emit_helper_yield(out, 34i64, &mut throw_fixups, true);
                        { let _a394 = ((out).len() as i64); patch_b_cond(out, t_ok, 0i64, _a394) };
                    }
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::Callee => {
                ldr_x(out, 0i64, 29i64, 48i64);
                store_op(out, 0i64, d);
            },
            crate::source_vm::Ins::NewTarget => {
                { let _a395 = crate::value::js_undefined().word; imm64(out, 0i64, _a395) };
                store_op(out, 0i64, d);
            },
            crate::source_vm::Ins::Arguments | crate::source_vm::Ins::ArgumentsStore { .. } => {
                { let _a396 = (i).wrapping_add(1i64); emit_safepoint(out, _a396, d) };
                mov_x(out, 0i64, 19i64);
                imm32(out, 1i64, fid);
                movz_x(out, 2i64, 0i64, 0i64);
                mov_x(out, 3i64, 29i64);
                ldr_x(out, 16i64, 19i64, 720i64);
                blr_x(out, 16i64);
                ldp_x(out, 20i64, 21i64, 19i64, 32i64);
                ldp_x(out, 22i64, 23i64, 19i64, 48i64);
                emit_status_check(out, &mut throw_fixups);
                store_op(out, 0i64, d);
            },
            crate::source_vm::Ins::Rest { skip: rs__skip, forward: rs__forward, } => {
                struct _Payload { skip: u16, forward: bool, }
                let rs = _Payload { skip: rs__skip, forward: rs__forward, };
                {
                    { let _a397 = (i).wrapping_add(1i64); emit_safepoint(out, _a397, d) };
                    mov_x(out, 0i64, 19i64);
                    imm32(out, 1i64, fid);
                    { let _a398 = (1u64 | (((rs.skip) as u64)).wrapping_shl((1i64) as u32)); imm64(out, 2i64, _a398) };
                    mov_x(out, 3i64, 29i64);
                    ldr_x(out, 16i64, 19i64, 720i64);
                    blr_x(out, 16i64);
                    ldp_x(out, 20i64, 21i64, 19i64, 32i64);
                    ldp_x(out, 22i64, 23i64, 19i64, 48i64);
                    emit_status_check(out, &mut throw_fixups);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::RegExpLiteral { k: rx__k, } => {
                struct _Payload { k: u16, }
                let rx = _Payload { k: rx__k, };
                {
                    { let _a399 = (i).wrapping_add(1i64); emit_safepoint(out, _a399, d) };
                    imm32(out, 9i64, fid);
                    imm32(out, 10i64, i);
                    { let _a400: FnBuild = *(&b); let _a401 = ((rx.k) as i64); emit_const(out, code, &_a400, 11i64, _a401) };
                    stp_x(out, 9i64, 10i64, 19i64, 280i64);
                    str_x(out, 11i64, 19i64, 296i64);
                    emit_helper_yield(out, 35i64, &mut throw_fixups, true);
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::GetIterator { .. } => {
                { let _a402 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a402) };
                { let _a403 = (i).wrapping_add(1i64); let _a404 = (d).wrapping_sub(1i64); emit_safepoint(out, _a403, _a404) };
                str_x(out, 0i64, 19i64, 280i64);
                mov_x(out, 1i64, 0i64);
                mov_x(out, 0i64, 19i64);
                ldr_x(out, 16i64, 19i64, 736i64);
                blr_x(out, 16i64);
                ldp_x(out, 20i64, 21i64, 19i64, 32i64);
                ldp_x(out, 22i64, 23i64, 19i64, 48i64);
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918722i64);
                cmp_w(out, 9i64, 10i64);
                let mut gi_ok: i64 = emit_b_placeholder(out);
                emit_yield_call(out, 36i64);
                { let _a_gi = ((out).len() as i64); patch_b_cond(out, gi_ok, 1i64, _a_gi) };
                emit_status_check(out, &mut throw_fixups);
                { let _a405 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a405) };
            },
            crate::source_vm::Ins::RequireObject => {
                { let _a406 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a406) };
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918728i64);
                cmp_w(out, 9i64, 10i64);
                let mut ro_ok: i64 = emit_b_placeholder(out);
                { let _a407 = (i).wrapping_add(1i64); let _a408 = (d).wrapping_sub(1i64); emit_safepoint(out, _a407, _a408) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 37i64, &mut throw_fixups, true);
                { let _a409 = ((out).len() as i64); patch_b_cond(out, ro_ok, 0i64, _a409) };
            },
            crate::source_vm::Ins::RequireCoercible => {
                { let _a410 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a410) };
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918723i64);
                cmp_w(out, 9i64, 10i64);
                let mut rc_bad1: i64 = emit_b_placeholder(out);
                imm32(out, 10i64, 4293918724i64);
                cmp_w(out, 9i64, 10i64);
                let mut rc_ok: i64 = emit_b_placeholder(out);
                { let _a411 = ((out).len() as i64); patch_b_cond(out, rc_bad1, 0i64, _a411) };
                { let _a412 = (i).wrapping_add(1i64); let _a413 = (d).wrapping_sub(1i64); emit_safepoint(out, _a412, _a413) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 38i64, &mut throw_fixups, true);
                { let _a414 = ((out).len() as i64); patch_b_cond(out, rc_ok, 1i64, _a414) };
            },
            crate::source_vm::Ins::CheckSpread => {
                { let _a415 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a415) };
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918728i64);
                cmp_w(out, 9i64, 10i64);
                let mut cs_slow1: i64 = emit_b_placeholder(out);
                mov_w(out, 9i64, 0i64);
                ldr_x(out, 10i64, 19i64, 88i64);
                ldr_w(out, 10i64, 10i64, 8i64);
                cmp_x(out, 9i64, 10i64);
                let mut cs_slow2: i64 = emit_b_placeholder(out);
                emit_node_ptr(out, 9i64, 0i64, 10i64);
                ldrsb_w(out, 10i64, 9i64, 0i64);
                cmp_w_imm(out, 10i64, 1i64);
                let mut cs_slow3: i64 = emit_b_placeholder(out);
                ldr_w(out, 10i64, 9i64, 20i64);
                imm32(out, 11i64, 65535i64);
                cmp_w(out, 10i64, 11i64);
                let mut cs_ok: i64 = emit_b_placeholder(out);
                let mut cs_slow: i64 = ((out).len() as i64);
                patch_b_cond(out, cs_slow1, 1i64, cs_slow);
                patch_b_cond(out, cs_slow2, 2i64, cs_slow);
                patch_b_cond(out, cs_slow3, 1i64, cs_slow);
                { let _a416 = (i).wrapping_add(1i64); let _a417 = (d).wrapping_sub(1i64); emit_safepoint(out, _a416, _a417) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 39i64, &mut throw_fixups, true);
                { let _a_csok = ((out).len() as i64); patch_b_cond(out, cs_ok, 9i64, _a_csok) };
            },
            crate::source_vm::Ins::ForInStart => {
                { let _a418 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a418) };
                { let _a419 = (i).wrapping_add(1i64); let _a420 = (d).wrapping_sub(1i64); emit_safepoint(out, _a419, _a420) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 40i64, &mut throw_fixups, true);
                { let _a421 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a421) };
            },
            crate::source_vm::Ins::ForInNext => {
                { let _a422 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a422) };
                { let _a423 = (i).wrapping_add(1i64); let _a424 = (d).wrapping_sub(1i64); emit_safepoint(out, _a423, _a424) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 41i64, &mut throw_fixups, true);
                { let _a425 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a425) };
                ldr_x(out, 1i64, 19i64, 352i64);
                store_op(out, 1i64, d);
            },
            crate::source_vm::Ins::OwnKeys => {
                { let _a426 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a426) };
                { let _a427 = (i).wrapping_add(1i64); let _a428 = (d).wrapping_sub(1i64); emit_safepoint(out, _a427, _a428) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 42i64, &mut throw_fixups, true);
                { let _a429 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a429) };
            },
            crate::source_vm::Ins::IsEnumerable => {
                { let _a430 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a430) };
                { let _a431 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a431) };
                { let _a432 = (i).wrapping_add(1i64); let _a433 = (d).wrapping_sub(2i64); emit_safepoint(out, _a432, _a433) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                emit_helper_yield(out, 43i64, &mut throw_fixups, true);
                { let _a434 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a434) };
            },
            crate::source_vm::Ins::CopyData => {
                { let _a435 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a435) };
                { let _a436 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a436) };
                { let _a437 = (i).wrapping_add(1i64); let _a438 = (d).wrapping_sub(2i64); emit_safepoint(out, _a437, _a438) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                emit_helper_yield(out, 44i64, &mut throw_fixups, true);
                { let _a439 = (d).wrapping_sub(2i64); store_op(out, 0i64, _a439) };
            },
            crate::source_vm::Ins::ToPropertyKey => {
                { let _a440 = (d).wrapping_sub(2i64); load_op(out, 0i64, _a440) };
                { let _a441 = (d).wrapping_sub(1i64); load_op(out, 1i64, _a441) };
                { let _a442 = (i).wrapping_add(1i64); let _a443 = (d).wrapping_sub(2i64); emit_safepoint(out, _a442, _a443) };
                stp_x(out, 0i64, 1i64, 19i64, 280i64);
                emit_helper_yield(out, 29i64, &mut throw_fixups, true);
                { let _a444 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a444) };
            },
            crate::source_vm::Ins::IsCell => {
                { let _a445 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a445) };
                { let _a446 = (i).wrapping_add(1i64); let _a447 = (d).wrapping_sub(1i64); emit_safepoint(out, _a446, _a447) };
                str_x(out, 0i64, 19i64, 280i64);
                emit_helper_yield(out, 49i64, &mut throw_fixups, true);
                { let _a448 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a448) };
            },
            crate::source_vm::Ins::IsObject => {
                { let _a449 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a449) };
                lsr_x_imm(out, 9i64, 0i64, 32i64);
                imm32(out, 10i64, 4293918728i64);
                cmp_w(out, 9i64, 10i64);
                cset_x(out, 15i64, 0i64);
                emit_boolean(out, 0i64, 15i64);
                { let _a450 = (d).wrapping_sub(1i64); store_op(out, 0i64, _a450) };
            },
            crate::source_vm::Ins::Form { op: fm__op, } => {
                struct _Payload { op: u16, }
                let fm = _Payload { op: fm__op, };
                {
                    let mut pop: i64 = crate::export_schema::export_form_arity(((fm.op) as i64));
                    let mut base: i64 = (d).wrapping_sub(pop);
                    { let _a451 = (i).wrapping_add(1i64); emit_safepoint(out, _a451, base) };
                    { let _a452 = ((fm.op) as i64); imm32(out, 9i64, _a452) };
                    imm32(out, 10i64, pop);
                    { let _a453 = (base).wrapping_mul(8i64); add_imm(out, 11i64, 25i64, _a453) };
                    stp_x(out, 9i64, 10i64, 19i64, 280i64);
                    str_x(out, 11i64, 19i64, 296i64);
                    emit_helper_yield(out, 50i64, &mut throw_fixups, true);
                    store_op(out, 0i64, base);
                }
            },
            crate::source_vm::Ins::Literal { kind: lit__kind, count: lit__count, } => {
                struct _Payload { kind: u8, count: u16, }
                let lit = _Payload { kind: lit__kind, count: lit__count, };
                {
                    let mut n: i64 = if (lit.kind == 7u8) {
                        (((lit.count) as i64)).wrapping_mul(2i64)
                    } else { ((lit.count) as i64) };
                    let mut base: i64 = (d).wrapping_sub(n);
                    { let _a454 = (i).wrapping_add(1i64); emit_safepoint(out, _a454, base) };
                    { let _a455 = ((lit.kind) as i64); movz_w(out, 9i64, _a455, 0i64) };
                    { let _a456 = ((lit.count) as i64); imm32(out, 10i64, _a456) };
                    { let _a457 = (base).wrapping_mul(8i64); add_imm(out, 11i64, 25i64, _a457) };
                    stp_x(out, 9i64, 10i64, 19i64, 280i64);
                    str_x(out, 11i64, 19i64, 296i64);
                    emit_helper_yield(out, 51i64, &mut throw_fixups, true);
                    store_op(out, 0i64, base);
                }
            },
            crate::source_vm::Ins::Throw => {
                { let _a458 = (d).wrapping_sub(1i64); load_op(out, 0i64, _a458) };
                movz_x(out, 9i64, 1i64, 0i64);
                stp_x(out, 9i64, 0i64, 19i64, 256i64);
                { let _pv459 = emit_b_placeholder(out); (throw_fixups).push(_pv459) };
                { let _rn460 = ((((out).len() as i64)).wrapping_sub(4i64)) as usize; (out).truncate_checked(_rn460) };
                movz_x(out, 15i64, 1i64, 0i64);
                { let _pv461 = emit_b_placeholder(out); (throw_fixups).push(_pv461) };
            },
            crate::source_vm::Ins::ThrowError { kind: te__kind, } => {
                struct _Payload { kind: u8, }
                let te = _Payload { kind: te__kind, };
                {
                    { let _a462 = (i).wrapping_add(1i64); emit_safepoint(out, _a462, d) };
                    { let _a463 = ((te.kind) as i64); movz_w(out, 9i64, _a463, 0i64) };
                    imm32(out, 10i64, fid);
                    stp_x(out, 9i64, 10i64, 19i64, 280i64);
                    emit_helper_yield(out, 45i64, &mut throw_fixups, true);
                }
            },
            crate::source_vm::Ins::Try { to: t__to, } => {
                struct _Payload { to: u32, }
                let t = _Payload { to: t__to, };
                {
                    let mut target_rel: i64 = (((t.to) as i64)).wrapping_sub(start);
                    ldr_x(out, 9i64, 29i64, 120i64);
                    ldr_x(out, 10i64, 29i64, 112i64);
                    add_x(out, 11i64, 10i64, 9i64, 5i64);
                    movz_x(out, 12i64, 0i64, 0i64);
                    imm32(out, 13i64, target_rel);
                    stp_x(out, 12i64, 13i64, 11i64, 0i64);
                    imm32(out, 12i64, d);
                    { let _a464 = crate::value::js_undefined().word; imm64(out, 13i64, _a464) };
                    stp_x(out, 12i64, 13i64, 11i64, 16i64);
                    add_imm(out, 9i64, 9i64, 1i64);
                    str_x(out, 9i64, 29i64, 120i64);
                }
            },
            crate::source_vm::Ins::EndTry => {
                ldr_x(out, 9i64, 29i64, 120i64);
                let mut skip_et: i64 = emit_b_placeholder(out);
                sub_imm(out, 9i64, 9i64, 1i64);
                str_x(out, 9i64, 29i64, 120i64);
                { let _a465 = ((out).len() as i64); patch_cbz_x(out, skip_et, 9i64, _a465) };
            },
            crate::source_vm::Ins::PushFinally { to: pf__to, } => {
                struct _Payload { to: u32, }
                let pf = _Payload { to: pf__to, };
                {
                    let mut target_rel: i64 = (((pf.to) as i64)).wrapping_sub(start);
                    ldr_x(out, 9i64, 29i64, 120i64);
                    ldr_x(out, 10i64, 29i64, 112i64);
                    add_x(out, 11i64, 10i64, 9i64, 5i64);
                    movz_x(out, 12i64, 1i64, 0i64);
                    imm32(out, 13i64, target_rel);
                    stp_x(out, 12i64, 13i64, 11i64, 0i64);
                    imm32(out, 12i64, d);
                    { let _a466 = crate::value::js_undefined().word; imm64(out, 13i64, _a466) };
                    stp_x(out, 12i64, 13i64, 11i64, 16i64);
                    add_imm(out, 9i64, 9i64, 1i64);
                    str_x(out, 9i64, 29i64, 120i64);
                }
            },
            crate::source_vm::Ins::PopFinally => {
                ldr_x(out, 9i64, 29i64, 120i64);
                let mut skip_pf: i64 = emit_b_placeholder(out);
                sub_imm(out, 9i64, 9i64, 1i64);
                ldr_x(out, 10i64, 29i64, 112i64);
                add_x(out, 11i64, 10i64, 9i64, 5i64);
                movz_x(out, 12i64, 5i64, 0i64);
                str_x(out, 12i64, 11i64, 0i64);
                { let _a467 = ((out).len() as i64); patch_cbz_x(out, skip_pf, 9i64, _a467) };
            },
            crate::source_vm::Ins::CallFinally => {
                ldr_x(out, 9i64, 29i64, 120i64);
                sub_imm(out, 9i64, 9i64, 1i64);
                ldr_x(out, 10i64, 29i64, 112i64);
                add_x(out, 11i64, 10i64, 9i64, 5i64);
                ldr_x(out, 13i64, 11i64, 8i64);
                movz_x(out, 12i64, 2i64, 0i64);
                { let _a468 = (i).wrapping_add(1i64); imm32(out, 14i64, _a468) };
                stp_x(out, 12i64, 14i64, 11i64, 0i64);
                { let _pv469 = BranchFix { at: emit_b_placeholder(out), target_rel: -2i64, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv469) };
            },
            crate::source_vm::Ins::DropCompletion => {
                ldr_x(out, 9i64, 29i64, 120i64);
                let mut skip_dc: i64 = emit_b_placeholder(out);
                sub_imm(out, 9i64, 9i64, 1i64);
                str_x(out, 9i64, 29i64, 120i64);
                { let _a470 = ((out).len() as i64); patch_cbz_x(out, skip_dc, 9i64, _a470) };
            },
            crate::source_vm::Ins::Pending { what: pn__what, } => {
                struct _Payload { what: u8, }
                let pn = _Payload { what: pn__what, };
                if (pn.what == 118u8) {
                    ldr_x(out, 9i64, 29i64, 120i64);
                    let mut not_th: i64 = emit_b_placeholder(out);
                    sub_imm(out, 9i64, 9i64, 1i64);
                    ldr_x(out, 10i64, 29i64, 112i64);
                    add_x(out, 11i64, 10i64, 9i64, 5i64);
                    ldr_x(out, 12i64, 11i64, 0i64);
                    cmp_imm(out, 12i64, 4i64);
                    cset_x(out, 15i64, 0i64);
                    let mut done_pt: i64 = emit_b_placeholder(out);
                    { let _a471 = ((out).len() as i64); patch_cbz_x(out, not_th, 9i64, _a471) };
                    movz_x(out, 15i64, 0i64, 0i64);
                    { let _a472 = ((out).len() as i64); patch_b(out, done_pt, _a472) };
                    emit_boolean(out, 0i64, 15i64);
                    store_op(out, 0i64, d);
                } else if (pn.what == 172u8) {
                    { let _a473 = crate::value::boolean(false).word; imm64(out, 0i64, _a473) };
                    store_op(out, 0i64, d);
                } else {
                    ldr_x(out, 9i64, 29i64, 120i64);
                    let mut no_pe: i64 = emit_b_placeholder(out);
                    sub_imm(out, 9i64, 9i64, 1i64);
                    ldr_x(out, 10i64, 29i64, 112i64);
                    add_x(out, 11i64, 10i64, 9i64, 5i64);
                    ldr_x(out, 12i64, 11i64, 0i64);
                    cmp_imm(out, 12i64, 4i64);
                    let mut not_pe_throw: i64 = emit_b_placeholder(out);
                    ldr_x(out, 0i64, 11i64, 24i64);
                    let mut done_pe: i64 = emit_b_placeholder(out);
                    { let _a474 = ((out).len() as i64); patch_cbz_x(out, no_pe, 9i64, _a474) };
                    { let _a475 = ((out).len() as i64); patch_b_cond(out, not_pe_throw, 1i64, _a475) };
                    { let _a476 = crate::value::js_undefined().word; imm64(out, 0i64, _a476) };
                    { let _a477 = ((out).len() as i64); patch_b(out, done_pe, _a477) };
                    store_op(out, 0i64, d);
                }
            },
            crate::source_vm::Ins::EndFinally => {
                ldr_x(out, 9i64, 29i64, 120i64);
                let mut ef_none: i64 = emit_b_placeholder(out);
                sub_imm(out, 9i64, 9i64, 1i64);
                str_x(out, 9i64, 29i64, 120i64);
                ldr_x(out, 10i64, 29i64, 112i64);
                add_x(out, 11i64, 10i64, 9i64, 5i64);
                ldr_x(out, 12i64, 11i64, 0i64);
                ldr_x(out, 13i64, 11i64, 8i64);
                ldr_x(out, 0i64, 11i64, 24i64);
                cmp_imm(out, 12i64, 2i64);
                let mut ef_not_jmp: i64 = emit_b_placeholder(out);
                { let _pv478 = BranchFix { at: emit_b_placeholder(out), target_rel: -2i64, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv478) };
                { let _a479 = ((out).len() as i64); patch_b_cond(out, ef_not_jmp, 1i64, _a479) };
                cmp_imm(out, 12i64, 4i64);
                let mut ef_not_thr: i64 = emit_b_placeholder(out);
                movz_x(out, 15i64, 1i64, 0i64);
                stp_x(out, 15i64, 0i64, 19i64, 256i64);
                { let _pv480 = emit_b_placeholder(out); (throw_fixups).push(_pv480) };
                { let _a481 = ((out).len() as i64); patch_b_cond(out, ef_not_thr, 1i64, _a481) };
                cmp_imm(out, 12i64, 3i64);
                let mut ef_not_ret: i64 = emit_b_placeholder(out);
                let mut ef_ret_loop: i64 = ((out).len() as i64);
                let mut ef_ret_done: i64 = emit_b_placeholder(out);
                sub_imm(out, 9i64, 9i64, 1i64);
                str_x(out, 9i64, 29i64, 120i64);
                add_x(out, 11i64, 10i64, 9i64, 5i64);
                ldr_x(out, 12i64, 11i64, 0i64);
                cmp_imm(out, 12i64, 1i64);
                { let _a482 = b_cond((ef_ret_loop).wrapping_sub(((out).len() as i64)), 1i64); w32(out, _a482) };
                ldr_x(out, 13i64, 11i64, 8i64);
                movz_x(out, 14i64, 3i64, 0i64);
                str_x(out, 14i64, 11i64, 0i64);
                str_x(out, 0i64, 11i64, 24i64);
                add_imm(out, 9i64, 9i64, 1i64);
                str_x(out, 9i64, 29i64, 120i64);
                { let _pv483 = BranchFix { at: emit_b_placeholder(out), target_rel: -2i64, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv483) };
                { let _a484 = ((out).len() as i64); patch_cbz_x(out, ef_ret_done, 9i64, _a484) };
                { let _pv485 = emit_b_placeholder(out); (ret_fixups).push(_pv485) };
                { let _a486 = ((out).len() as i64); patch_b_cond(out, ef_not_ret, 1i64, _a486) };
                { let _a487 = ((out).len() as i64); patch_cbz_x(out, ef_none, 9i64, _a487) };
            },
            _ => {
                return (false, next_ic, 0i64);
            },
        }
        x0_slot = next_x0;
        i = (i).wrapping_add(1i64);
    }
    { let _ix488 = (count) as usize; let _rhs489 = ((out).len() as i64); pc_offsets[_ix488] = _rhs489; }
    let mut l_throw: i64 = ((out).len() as i64);
    for &p in (throw_fixups)[..].iter() {
        patch_cbnz_x(out, p, 15i64, l_throw);
    }
    if has_handlers {
        ldr_x(out, 15i64, 19i64, 256i64);
        cmp_imm(out, 15i64, 1i64);
        let mut not_throw: i64 = emit_b_placeholder(out);
        ldr_x(out, 9i64, 29i64, 120i64);
        let mut th_loop: i64 = ((out).len() as i64);
        let mut no_handler: i64 = emit_b_placeholder(out);
        sub_imm(out, 9i64, 9i64, 1i64);
        str_x(out, 9i64, 29i64, 120i64);
        ldr_x(out, 10i64, 29i64, 112i64);
        add_x(out, 11i64, 10i64, 9i64, 5i64);
        ldr_x(out, 12i64, 11i64, 0i64);
        cmp_imm(out, 12i64, 0i64);
        let mut not_catch: i64 = emit_b_placeholder(out);
        ldr_x(out, 0i64, 19i64, 264i64);
        str_x(out, 31i64, 19i64, 256i64);
        ldr_x(out, 14i64, 11i64, 16i64);
        str_x_idx(out, 0i64, 25i64, 14i64);
        ldr_x(out, 13i64, 11i64, 8i64);
        { let _pv490 = BranchFix { at: emit_b_placeholder(out), target_rel: -2i64, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv490) };
        { let _a491 = ((out).len() as i64); patch_b_cond(out, not_catch, 1i64, _a491) };
        cmp_imm(out, 12i64, 1i64);
        { let _a492 = b_cond((th_loop).wrapping_sub(((out).len() as i64)), 1i64); w32(out, _a492) };
        ldr_x(out, 0i64, 19i64, 264i64);
        str_x(out, 31i64, 19i64, 256i64);
        ldr_x(out, 13i64, 11i64, 8i64);
        movz_x(out, 14i64, 4i64, 0i64);
        str_x(out, 14i64, 11i64, 0i64);
        str_x(out, 0i64, 11i64, 24i64);
        add_imm(out, 9i64, 9i64, 1i64);
        str_x(out, 9i64, 29i64, 120i64);
        { let _pv493 = BranchFix { at: emit_b_placeholder(out), target_rel: -2i64, kind: 0i64, cond_or_reg: 0i64, }; (fixups).push(_pv493) };
        { let _a494 = ((out).len() as i64); patch_cbz_x(out, no_handler, 9i64, _a494) };
        { let _a495 = ((out).len() as i64); patch_b_cond(out, not_throw, 1i64, _a495) };
    }
    { let _a496 = crate::value::js_undefined().word; imm64(out, 0i64, _a496) };
    let mut l_return: i64 = ((out).len() as i64);
    for &p in (ret_fixups)[..].iter() {
        patch_b(out, p, l_return);
    }
    ldr_x(out, 9i64, 19i64, 240i64);
    sub_imm(out, 9i64, 9i64, 1i64);
    str_x(out, 9i64, 19i64, 240i64);
    ldr_x(out, 26i64, 29i64, 32i64);
    ldp_x(out, 24i64, 25i64, 29i64, 16i64);
    ldp_x(out, 29i64, 30i64, 29i64, 0i64);
    add_imm(out, 31i64, 31i64, frame_size);
    ret_ins(out);
    let mut l_pc_switch: i64 = ((out).len() as i64);
    if has_handlers {
        for pc_i in 0i64..(count) {
            if (bbp_rt::idx_nobc(&(is_target)[..], (pc_i) as usize) && (bbp_rt::idx_nobc(&(pc_offsets)[..], (pc_i) as usize) >= 0i64)) {
                imm32(out, 14i64, pc_i);
                cmp_w(out, 13i64, 14i64);
                { let _a497 = b_cond((bbp_rt::idx_nobc(&(pc_offsets)[..], (pc_i) as usize)).wrapping_sub(((out).len() as i64)), 0i64); w32(out, _a497) };
            }
        }
        for pc_i in 0i64..(count) {
            match code.ins[((start).wrapping_add(pc_i)) as usize] {
                crate::source_vm::Ins::CallFinally => if ((((pc_i).wrapping_add(1i64) < count) && !(bbp_rt::idx_nobc(&(is_target)[..], ((pc_i).wrapping_add(1i64)) as usize))) && (bbp_rt::idx_nobc(&(pc_offsets)[..], ((pc_i).wrapping_add(1i64)) as usize) >= 0i64)) {
                    { let _a498 = (pc_i).wrapping_add(1i64); imm32(out, 14i64, _a498) };
                    cmp_w(out, 13i64, 14i64);
                    { let _a499 = b_cond((bbp_rt::idx_nobc(&(pc_offsets)[..], ((pc_i).wrapping_add(1i64)) as usize)).wrapping_sub(((out).len() as i64)), 0i64); w32(out, _a499) };
                },
                _ => {
                },
            }
        }
        { let _a500 = b_uncond((l_return).wrapping_sub(((out).len() as i64))); w32(out, _a500) };
    }
    let mut osr_offset: i64 = 0i64;
    if has_osr {
        align16(out);
        osr_offset = ((out).len() as i64);
        sub_imm(out, 31i64, 31i64, frame_size);
        stp_x(out, 29i64, 30i64, 31i64, 0i64);
        mov_from_sp(out, 29i64);
        stp_x(out, 24i64, 25i64, 29i64, 16i64);
        str_x(out, 26i64, 29i64, 32i64);
        imm32(out, 9i64, fid);
        orr_x(out, 9i64, 9i64, 2i64, 32i64);
        str_x(out, 9i64, 29i64, 40i64);
        stp_x(out, 0i64, 1i64, 29i64, 48i64);
        stp_x(out, 7i64, 31i64, 29i64, 64i64);
        if has_handlers {
            let mut h_off: i64 = (128i64).wrapping_add(((locals).wrapping_add(max_depth)).wrapping_mul(8i64));
            add_imm(out, 9i64, 29i64, h_off);
            stp_x(out, 9i64, 31i64, 29i64, 112i64);
        } else {
            stp_x(out, 31i64, 31i64, 29i64, 112i64);
        }
        add_imm(out, 24i64, 29i64, 128i64);
        { let _a501 = (locals).wrapping_mul(8i64); add_imm(out, 25i64, 24i64, _a501) };
        if (f.captures > 0u32) {
            emit_node_ptr(out, 9i64, 0i64, 10i64);
            ldr_w(out, 26i64, 9i64, 24i64);
        } else {
            movz_x(out, 26i64, 0i64, 0i64);
        }
        { let _a502 = crate::value::js_undefined().word; imm64(out, 15i64, _a502) };
        for j in 0i64..(4i64) {
            cmp_imm(out, 2i64, j);
            let mut a_und: i64 = emit_b_placeholder(out);
            { let _a503 = ((locals).wrapping_add(j)).wrapping_mul(8i64); ldr_x(out, 9i64, 3i64, _a503) };
            let mut a_st: i64 = emit_b_placeholder(out);
            { let _a504 = ((out).len() as i64); patch_b_cond(out, a_und, 9i64, _a504) };
            mov_x(out, 9i64, 15i64);
            { let _a505 = ((out).len() as i64); patch_b(out, a_st, _a505) };
            { let _a506 = (80i64).wrapping_add((j).wrapping_mul(8i64)); str_x(out, 9i64, 29i64, _a506) };
        }
        for l in 0i64..(locals) {
            { let _a507 = (l).wrapping_mul(8i64); ldr_x(out, 9i64, 3i64, _a507) };
            store_loc(out, 9i64, l);
        }
        ldr_x(out, 9i64, 19i64, 240i64);
        add_imm(out, 9i64, 9i64, 1i64);
        str_x(out, 9i64, 19i64, 240i64);
        subs_imm(out, 28i64, 28i64, 1i64);
        for pc_i in 0i64..(count) {
            if (bbp_rt::idx_nobc(&(osr_targets)[..], (pc_i) as usize) && (bbp_rt::idx_nobc(&(pc_offsets)[..], (pc_i) as usize) >= 0i64)) {
                imm32(out, 14i64, pc_i);
                cmp_w(out, 4i64, 14i64);
                let mut delta: i64 = (bbp_rt::idx_nobc(&(pc_offsets)[..], (pc_i) as usize)).wrapping_sub(((out).len() as i64));
                if ((delta >= -1048576i64) && (delta < 1048576i64)) {
                    { let _a508 = b_cond(delta, 0i64); w32(out, _a508) };
                } else {
                    let mut skip_far: i64 = emit_b_placeholder(out);
                    { let _a509 = b_uncond((bbp_rt::idx_nobc(&(pc_offsets)[..], (pc_i) as usize)).wrapping_sub(((out).len() as i64))); w32(out, _a509) };
                    { let _a510 = ((out).len() as i64); patch_b_cond(out, skip_far, 1i64, _a510) };
                }
            }
        }
        imm64(out, 9i64, 18446744073709551615u64);
        str_x(out, 9i64, 19i64, 256i64);
        { let _a511 = crate::value::js_undefined().word; imm64(out, 0i64, _a511) };
        { let _a512 = b_uncond((l_return).wrapping_sub(((out).len() as i64))); w32(out, _a512) };
    }
    for &fx in (fixups)[..].iter() {
        let mut target_off: i64 = if (fx.target_rel == -2i64) {
            l_pc_switch
        } else if ((fx.target_rel >= 0i64) && (fx.target_rel <= count)) {
            pc_offsets[(fx.target_rel) as usize]
        } else { -1i64 };
        if (target_off < 0i64) {
            return (false, next_ic, 0i64);
        }
        let mut delta: i64 = (target_off).wrapping_sub(fx.at);
        if (fx.kind == 0i64) {
            { let _a513 = fx.at; patch_b(out, _a513, target_off) };
        } else if (fx.kind == 1i64) {
            if ((delta < -1048576i64) || (delta >= 1048576i64)) {
                return (false, next_ic, 0i64);
            }
            { let _a514 = fx.at; let _a515 = fx.cond_or_reg; patch_b_cond(out, _a514, _a515, target_off) };
        } else if (fx.kind == 2i64) {
            if ((delta < -1048576i64) || (delta >= 1048576i64)) {
                return (false, next_ic, 0i64);
            }
            { let _a516 = fx.at; let _a517 = fx.cond_or_reg; patch_cbz_x(out, _a516, _a517, target_off) };
        } else {
            if ((delta < -1048576i64) || (delta >= 1048576i64)) {
                return (false, next_ic, 0i64);
            }
            { let _a518 = fx.at; let _a519 = fx.cond_or_reg; patch_cbnz_x(out, _a518, _a519, target_off) };
        }
    }
    return (true, b.next_ic, osr_offset);
}

pub fn eligible(code: &crate::source_vm::Code, fid: i64) -> bool {
    if (((fid < 0i64) || (fid >= ((code.functions).len() as i64))) || (fid >= ((code.heights).len() as i64))) {
        return false;
    }
    if ((fid < ((code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(code.cold)[..], (fid) as usize) != 0u32)) {
        return false;
    }
    let f: crate::source_vm::Function = *(&code.functions[(fid) as usize]);
    if (((((((f.generator || f.asynchronous) || f.eval) || (f.kind >= 2i64)) || (f.count == 0u32)) || (f.count > 8192u32)) || (f.locals > 256u32)) || (bbp_rt::idx_nobc(&(code.heights)[..], (fid) as usize) > 96u32)) {
        return false;
    }
    let mut start: i64 = ((f.start) as i64);
    let mut end: i64 = (start).wrapping_add(((f.count) as i64));
    for pc in (start)..(end) {
        let mut ok: bool = match code.ins[(pc) as usize] {
            crate::source_vm::Ins::Const { .. } | crate::source_vm::Ins::ConstTest { .. } | crate::source_vm::Ins::Undefined | crate::source_vm::Ins::Load { .. } | crate::source_vm::Ins::LoadGetNamed { .. } | crate::source_vm::Ins::LoadGetNamedStore { .. } | crate::source_vm::Ins::LoadJumpUnless { .. } | crate::source_vm::Ins::LoadLoad { .. } | crate::source_vm::Ins::LoadConst { .. } | crate::source_vm::Ins::Store { .. } | crate::source_vm::Ins::Pop | crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } | crate::source_vm::Ins::Dup2 | crate::source_vm::Ins::Dup3 | crate::source_vm::Ins::Binary { .. } | crate::source_vm::Ins::StrictEq | crate::source_vm::Ins::StrictEqJumpUnless { .. } | crate::source_vm::Ins::StrictEqNot | crate::source_vm::Ins::StrictEqNotBranch { .. } | crate::source_vm::Ins::Not | crate::source_vm::Ins::NotBranch { .. } | crate::source_vm::Ins::Jump { .. } | crate::source_vm::Ins::JumpUnless { .. } | crate::source_vm::Ins::Return | crate::source_vm::Ins::NewObject { .. } | crate::source_vm::Ins::NewArray | crate::source_vm::Ins::Try { .. } | crate::source_vm::Ins::Throw | crate::source_vm::Ins::EndTry | crate::source_vm::Ins::Unary { .. } | crate::source_vm::Ins::Numeric2 | crate::source_vm::Ins::Closure { .. } | crate::source_vm::Ins::Call { .. } | crate::source_vm::Ins::CallMethod { .. } | crate::source_vm::Ins::CallIterNext { .. } | crate::source_vm::Ins::Arguments | crate::source_vm::Ins::ArgumentsStore { .. } | crate::source_vm::Ins::Rest { .. } | crate::source_vm::Ins::Callee | crate::source_vm::Ins::Capture { .. } | crate::source_vm::Ins::CaptureRead { .. } | crate::source_vm::Ins::CaptureReadLoad { .. } | crate::source_vm::Ins::CaptureReadConst { .. } | crate::source_vm::Ins::CapturePair { .. } | crate::source_vm::Ins::NewCell { .. } | crate::source_vm::Ins::InitCell | crate::source_vm::Ins::ReadCell | crate::source_vm::Ins::WriteCell | crate::source_vm::Ins::GetNamed { .. } | crate::source_vm::Ins::GetIndexed | crate::source_vm::Ins::SetNamed { .. } | crate::source_vm::Ins::DefineNamed { .. } | crate::source_vm::Ins::SetIndexed { .. } | crate::source_vm::Ins::DefineIndexed { .. } | crate::source_vm::Ins::SetProto | crate::source_vm::Ins::Delete { .. } | crate::source_vm::Ins::In | crate::source_vm::Ins::Append | crate::source_vm::Ins::AppendHole | crate::source_vm::Ins::This { .. } | crate::source_vm::Ins::Global | crate::source_vm::Ins::GetGlobal { .. } | crate::source_vm::Ins::GlobalOp { .. } | crate::source_vm::Ins::ToString | crate::source_vm::Ins::Construct { .. } | crate::source_vm::Ins::NewTarget | crate::source_vm::Ins::PushFinally { .. } | crate::source_vm::Ins::PopFinally | crate::source_vm::Ins::EndFinally | crate::source_vm::Ins::CallFinally | crate::source_vm::Ins::DropCompletion | crate::source_vm::Ins::Pending { .. } | crate::source_vm::Ins::ForInStart | crate::source_vm::Ins::ForInNext | crate::source_vm::Ins::OwnKeys | crate::source_vm::Ins::IsEnumerable | crate::source_vm::Ins::CopyData | crate::source_vm::Ins::ToPropertyKey | crate::source_vm::Ins::RequireCoercible | crate::source_vm::Ins::TypeOf | crate::source_vm::Ins::Instanceof | crate::source_vm::Ins::GetIterator { .. } | crate::source_vm::Ins::RequireObject | crate::source_vm::Ins::CheckSpread | crate::source_vm::Ins::CallSpread { .. } | crate::source_vm::Ins::ConstructSpread | crate::source_vm::Ins::ThrowError { .. } | crate::source_vm::Ins::RegExpLiteral { .. } | crate::source_vm::Ins::IsCell | crate::source_vm::Ins::IsObject | crate::source_vm::Ins::Form { .. } | crate::source_vm::Ins::Literal { .. } => true,
            _ => false,
        };
        if !(ok) {
            return false;
        }
        match bbp_rt::idx_nobc(&(code.ins)[..], (pc) as usize) {
            crate::source_vm::Ins::Closure { child: cl__child, home: cl__home, } => {
                struct _Payload { child: u16, home: bool, }
                let cl = _Payload { child: cl__child, home: cl__home, };
                {
                    let mut cfid: i64 = ((code.children[((f.children).wrapping_add(((cl.child) as u32))) as usize]) as i64);
                    if (((cfid < 0i64) || (cfid >= ((code.functions).len() as i64))) || (code.functions[(cfid) as usize].kind >= 2i64)) {
                        return false;
                    }
                }
            },
            crate::source_vm::Ins::GetIterator { asynchronous: gi__asynchronous, } => {
                struct _Payload { asynchronous: bool, }
                let gi = _Payload { asynchronous: gi__asynchronous, };
                if gi.asynchronous {
                    return false;
                }
            },
            _ => {
            },
        }
    }
    return true;
}

pub fn csel_x(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, rn: i64, rm: i64, c: i64) {
    { let _a0 = ((((2592079872i64 | (rm).wrapping_shl((16i64) as u32)) | (c).wrapping_shl((12i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rd); w32(out, _a0) };
}

#[inline(always)]
pub fn store_loc(out: &mut bbp_rt::ArenaVec<u8>, reg: i64, s: i64) {
    { let _a0 = (s).wrapping_mul(8i64); str_x(out, reg, 24i64, _a0) };
}

pub fn const_is_ascii(code: &crate::source_vm::Code, idx: i64, text: &[u8]) -> bool {
    if ((idx < 0i64) || (idx >= ((code.constants).len() as i64))) {
        return false;
    }
    let mut v: crate::value::Value = bbp_rt::idx_nobc(&(code.constants)[..], (idx) as usize);
    if !(crate::value::is_string(v)) {
        return false;
    }
    let mut s: crate::source_vm::Str = code.strings[(crate::value::sid(v)) as usize];
    if (((s.len) as i64) != ((text).len() as i64)) {
        return false;
    }
    for j in 0i64..(((text).len() as i64)) {
        if (code.units[((((s.start) as i64)).wrapping_add(j)) as usize] != ((bbp_rt::idx_nobc(&(text)[..], (j) as usize)) as u16)) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub fn load_loc(out: &mut bbp_rt::ArenaVec<u8>, reg: i64, s: i64) {
    { let _a0 = (s).wrapping_mul(8i64); ldr_x(out, reg, 24i64, _a0) };
}

pub fn alloc_ic_pair(b: &mut FnBuild) -> i64 {
    if ((b.next_ic).wrapping_add(1i64) >= b.ic_limit) {
        return -1i64;
    }
    let mut id: i64 = b.next_ic;
    b.next_ic = (b.next_ic).wrapping_add(2i64);
    return id;
}

pub fn emit_safepoint(out: &mut bbp_rt::ArenaVec<u8>, rel_pc: i64, op_depth: i64) {
    let mut packed: u64 = ((((rel_pc) as u64) & 4294967295u64) | ((((op_depth) as u64) & 65535u64)).wrapping_shl((32i64) as u32));
    imm64(out, 15i64, packed);
    str_x(out, 15i64, 29i64, 72i64);
}

pub fn emit_const(out: &mut bbp_rt::ArenaVec<u8>, code: &crate::source_vm::Code, b: &FnBuild, reg: i64, k: i64) {
    let mut c: crate::value::Value = code.constants[((b.const_base).wrapping_add(k)) as usize];
    if (((crate::value::is_number(c) || crate::value::is_undefined(c)) || crate::value::is_null(c)) || crate::value::is_bool(c)) {
        { let _a0 = c.word; imm64(out, reg, _a0) };
    } else {
        let mut idx: i64 = (b.const_base).wrapping_add(k);
        if (idx < 4096i64) {
            { let _a1 = (idx).wrapping_mul(8i64); ldr_x(out, reg, 22i64, _a1) };
        } else {
            imm32(out, 14i64, idx);
            ldr_x_idx(out, reg, 22i64, 14i64);
        }
    }
}

pub fn blr_x(out: &mut bbp_rt::ArenaVec<u8>, rn: i64) {
    { let _a0 = (3594452992i64 | (rn).wrapping_shl((5i64) as u32)); w32(out, _a0) };
}

pub fn emit_status_check(out: &mut bbp_rt::ArenaVec<u8>, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    ldr_x(out, 15i64, 19i64, 256i64);
    { let _pv0 = emit_b_placeholder(out); (throw_fixups).push(_pv0) };
}

pub fn emit_helper_yield(out: &mut bbp_rt::ArenaVec<u8>, op: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>, check_status: bool) {
    emit_yield_call(out, op);
    if check_status {
        emit_status_check(out, throw_fixups);
    }
}

#[inline(always)]
pub fn store_op(out: &mut bbp_rt::ArenaVec<u8>, reg: i64, d: i64) {
    { let _a0 = (d).wrapping_mul(8i64); str_x(out, reg, 25i64, _a0) };
}

pub fn emit_materialize_args_if_hole(out: &mut bbp_rt::ArenaVec<u8>, b: &FnBuild, slot: i64, rel_pc: i64, live_ops: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    load_loc(out, 0i64, slot);
    { let _a0 = crate::value::js_hole().word; imm64(out, 14i64, _a0) };
    cmp_x(out, 0i64, 14i64);
    let mut ok: i64 = emit_b_placeholder(out);
    emit_safepoint(out, rel_pc, live_ops);
    mov_x(out, 0i64, 19i64);
    { let _a1 = b.fid; imm32(out, 1i64, _a1) };
    movz_x(out, 2i64, 0i64, 0i64);
    mov_x(out, 3i64, 29i64);
    ldr_x(out, 16i64, 19i64, 720i64);
    blr_x(out, 16i64);
    ldp_x(out, 20i64, 21i64, 19i64, 32i64);
    ldp_x(out, 22i64, 23i64, 19i64, 48i64);
    emit_status_check(out, throw_fixups);
    store_loc(out, 0i64, slot);
    { let _a2 = ((out).len() as i64); patch_b_cond(out, ok, 1i64, _a2) };
}

#[inline(always)]
pub fn load_op(out: &mut bbp_rt::ArenaVec<u8>, reg: i64, d: i64) {
    { let _a0 = (d).wrapping_mul(8i64); ldr_x(out, reg, 25i64, _a0) };
}

pub fn emit_backedge_check(out: &mut bbp_rt::ArenaVec<u8>, target_rel: i64, live_ops: i64, steps: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    let mut s: i64 = crate::gs_std_std::max__i64(1i64, crate::gs_std_std::min__i64(steps, 4095i64));
    subs_imm(out, 28i64, 28i64, s);
    let mut ok: i64 = emit_b_placeholder(out);
    emit_safepoint(out, target_rel, live_ops);
    emit_helper_yield(out, 46i64, throw_fixups, true);
    { let _a0 = ((out).len() as i64); patch_b_cond(out, ok, 12i64, _a0) };
}

pub fn emit_read_cell(out: &mut bbp_rt::ArenaVec<u8>, rel_pc: i64, live_ops: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    lsr_x_imm(out, 9i64, 0i64, 32i64);
    imm32(out, 10i64, 4293918728i64);
    cmp_w(out, 9i64, 10i64);
    let mut s1: i64 = emit_b_placeholder(out);
    mov_w(out, 9i64, 0i64);
    ldr_x(out, 10i64, 19i64, 88i64);
    ldr_w(out, 10i64, 10i64, 8i64);
    cmp_x(out, 9i64, 10i64);
    let mut s2: i64 = emit_b_placeholder(out);
    emit_node_ptr(out, 9i64, 0i64, 10i64);
    ldrsb_w(out, 10i64, 9i64, 0i64);
    cmp_w_imm(out, 10i64, 3i64);
    let mut s3: i64 = emit_b_placeholder(out);
    ldrb(out, 10i64, 9i64, 1i64);
    movz_w(out, 11i64, 1i64, 0i64);
    tst_w(out, 10i64, 11i64);
    let mut s4: i64 = emit_b_placeholder(out);
    ldr_x(out, 0i64, 9i64, 32i64);
    let mut done: i64 = emit_b_placeholder(out);
    let mut slow: i64 = ((out).len() as i64);
    patch_b_cond(out, s1, 1i64, slow);
    patch_b_cond(out, s2, 2i64, slow);
    patch_b_cond(out, s3, 1i64, slow);
    patch_b_cond(out, s4, 0i64, slow);
    emit_safepoint(out, rel_pc, live_ops);
    str_x(out, 0i64, 19i64, 280i64);
    emit_helper_yield(out, 17i64, throw_fixups, true);
    { let _a0 = ((out).len() as i64); patch_b(out, done, _a0) };
}

pub fn emit_truthy(out: &mut bbp_rt::ArenaVec<u8>, src_reg: i64) {
    if (src_reg != 0i64) {
        mov_x(out, 0i64, src_reg);
    }
    ldr_x(out, 16i64, 19i64, 448i64);
    blr_x(out, 16i64);
}

pub fn emit_binary_op(out: &mut bbp_rt::ArenaVec<u8>, op: u8, rel_pc: i64, live_ops: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    let mut is_arith: bool = (((((op == 7u8) || (op == 73u8)) || (op == 8u8)) || (op == 9u8)) || (op == 33u8));
    let mut is_cmp: bool = ((((((((op == 10u8) || (op == 74u8)) || (op == 39u8)) || (op == 76u8)) || (op == 38u8)) || (op == 75u8)) || (op == 40u8)) || (op == 77u8));
    let mut is_bit: bool = ((((((op == 63u8) || (op == 64u8)) || (op == 65u8)) || (op == 66u8)) || (op == 67u8)) || (op == 68u8));
    if ((is_arith || is_cmp) || is_bit) {
        cmp_x(out, 0i64, 27i64);
        let mut slow1: i64 = emit_b_placeholder(out);
        cmp_x(out, 1i64, 27i64);
        let mut slow2: i64 = emit_b_placeholder(out);
        if is_arith {
            fmov_d_x(out, 0i64, 0i64);
            fmov_d_x(out, 1i64, 1i64);
            if ((op == 7u8) || (op == 73u8)) {
                fadd_d(out, 0i64, 0i64, 1i64);
            } else if (op == 8u8) {
                fsub_d(out, 0i64, 0i64, 1i64);
            } else if (op == 9u8) {
                fmul_d(out, 0i64, 0i64, 1i64);
            } else {
                fdiv_d(out, 0i64, 0i64, 1i64);
            }
            fmov_x_d(out, 0i64, 0i64);
            emit_canon_nan(out, 0i64, 14i64);
        } else if is_cmp {
            fmov_d_x(out, 0i64, 0i64);
            fmov_d_x(out, 1i64, 1i64);
            fcmp_d(out, 0i64, 1i64);
            let mut c: i64 = if ((op == 10u8) || (op == 74u8)) {
                4i64
            } else if ((op == 39u8) || (op == 76u8)) {
                9i64
            } else if ((op == 38u8) || (op == 75u8)) {
                12i64
            } else { 10i64 };
            cset_x(out, 15i64, c);
            emit_boolean(out, 0i64, 15i64);
        } else {
            w32(out, 3547658249i64);
            cmp_imm(out, 9i64, 1086i64);
            let mut slow3: i64 = emit_b_placeholder(out);
            w32(out, 3547658281i64);
            cmp_imm(out, 9i64, 1086i64);
            let mut slow4: i64 = emit_b_placeholder(out);
            fmov_d_x(out, 0i64, 0i64);
            fmov_d_x(out, 1i64, 1i64);
            fcvtzs_x_d(out, 9i64, 0i64);
            fcvtzs_x_d(out, 10i64, 1i64);
            let mut word: i64 = match op {
                63u8 => 167772160i64,
                64u8 => 704643072i64,
                65u8 => 1241513984i64,
                66u8 => 448798720i64,
                67u8 => 448800768i64,
                _ => 448799744i64,
            };
            { let _a0 = (((word | 655360i64) | 288i64) | 9i64); w32(out, _a0) };
            if (op == 68u8) {
                ucvtf_d_w(out, 0i64, 9i64);
            } else {
                scvtf_d_w(out, 0i64, 9i64);
            }
            fmov_x_d(out, 0i64, 0i64);
            let mut done_b: i64 = emit_b_placeholder(out);
            let mut slow_b: i64 = ((out).len() as i64);
            patch_b_cond(out, slow1, 2i64, slow_b);
            patch_b_cond(out, slow2, 2i64, slow_b);
            patch_b_cond(out, slow3, 2i64, slow_b);
            patch_b_cond(out, slow4, 2i64, slow_b);
            emit_safepoint(out, rel_pc, live_ops);
            movz_w(out, 2i64, ((op) as i64), 0i64);
            ldr_x(out, 16i64, 19i64, 464i64);
            blr_x(out, 16i64);
            emit_status_check(out, throw_fixups);
            { let _a1 = ((out).len() as i64); patch_b(out, done_b, _a1) };
            return;
        }
        let mut done: i64 = emit_b_placeholder(out);
        let mut slow: i64 = ((out).len() as i64);
        patch_b_cond(out, slow1, 2i64, slow);
        patch_b_cond(out, slow2, 2i64, slow);
        emit_safepoint(out, rel_pc, live_ops);
        movz_w(out, 2i64, ((op) as i64), 0i64);
        ldr_x(out, 16i64, 19i64, 464i64);
        blr_x(out, 16i64);
        emit_status_check(out, throw_fixups);
        { let _a2 = ((out).len() as i64); patch_b(out, done, _a2) };
        return;
    }
    if (op == 41u8) {
        cmp_x(out, 0i64, 27i64);
        let mut a_not_num: i64 = emit_b_placeholder(out);
        cmp_x(out, 1i64, 27i64);
        let mut b_not_num: i64 = emit_b_placeholder(out);
        fmov_d_x(out, 0i64, 0i64);
        fmov_d_x(out, 1i64, 1i64);
        fcmp_d(out, 0i64, 1i64);
        cset_x(out, 15i64, 0i64);
        emit_boolean(out, 0i64, 15i64);
        let mut done_num: i64 = emit_b_placeholder(out);
        { let _a3 = ((out).len() as i64); patch_b_cond(out, a_not_num, 2i64, _a3) };
        cmp_x(out, 0i64, 1i64);
        let mut not_same_w: i64 = emit_b_placeholder(out);
        { let _a4 = crate::value::boolean(true).word; imm64(out, 0i64, _a4) };
        let mut done_same: i64 = emit_b_placeholder(out);
        { let _a5 = ((out).len() as i64); patch_b_cond(out, b_not_num, 2i64, _a5) };
        { let _a6 = ((out).len() as i64); patch_b_cond(out, not_same_w, 1i64, _a6) };
        lsr_x_imm(out, 9i64, 0i64, 32i64);
        lsr_x_imm(out, 10i64, 1i64, 32i64);
        imm32(out, 11i64, 4293918723i64);
        imm32(out, 12i64, 4293918724i64);
        cmp_w(out, 9i64, 11i64);
        cset_x(out, 13i64, 0i64);
        cmp_w(out, 9i64, 12i64);
        cset_x(out, 14i64, 0i64);
        orr_x(out, 13i64, 13i64, 14i64, 0i64);
        cmp_w(out, 10i64, 11i64);
        cset_x(out, 14i64, 0i64);
        cmp_w(out, 10i64, 12i64);
        cset_x(out, 15i64, 0i64);
        orr_x(out, 14i64, 14i64, 15i64, 0i64);
        orr_x(out, 15i64, 13i64, 14i64, 0i64);
        let mut not_nullish: i64 = emit_b_placeholder(out);
        imm32(out, 11i64, 4293918730i64);
        cmp_w(out, 9i64, 11i64);
        let mut is_bi1: i64 = emit_b_placeholder(out);
        cmp_w(out, 10i64, 11i64);
        let mut is_bi2: i64 = emit_b_placeholder(out);
        and_w(out, 15i64, 13i64, 14i64);
        emit_boolean(out, 0i64, 15i64);
        let mut done_l: i64 = emit_b_placeholder(out);
        let mut slow_l: i64 = ((out).len() as i64);
        patch_cbz_x(out, not_nullish, 15i64, slow_l);
        patch_b_cond(out, is_bi1, 0i64, slow_l);
        patch_b_cond(out, is_bi2, 0i64, slow_l);
        emit_safepoint(out, rel_pc, live_ops);
        movz_w(out, 2i64, ((op) as i64), 0i64);
        ldr_x(out, 16i64, 19i64, 464i64);
        blr_x(out, 16i64);
        emit_status_check(out, throw_fixups);
        { let _a7 = ((out).len() as i64); patch_b(out, done_num, _a7) };
        { let _a8 = ((out).len() as i64); patch_b(out, done_same, _a8) };
        { let _a9 = ((out).len() as i64); patch_b(out, done_l, _a9) };
        return;
    }
    emit_safepoint(out, rel_pc, live_ops);
    movz_w(out, 2i64, ((op) as i64), 0i64);
    ldr_x(out, 16i64, 19i64, 464i64);
    blr_x(out, 16i64);
    emit_status_check(out, throw_fixups);
}

pub fn fadd_d(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, dn: i64, dm: i64) {
    { let _a0 = (((509618176i64 | (dm).wrapping_shl((16i64) as u32)) | (dn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn fsub_d(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, dn: i64, dm: i64) {
    { let _a0 = (((509622272i64 | (dm).wrapping_shl((16i64) as u32)) | (dn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn fmul_d(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, dn: i64, dm: i64) {
    { let _a0 = (((509609984i64 | (dm).wrapping_shl((16i64) as u32)) | (dn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn fdiv_d(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, dn: i64, dm: i64) {
    { let _a0 = (((509614080i64 | (dm).wrapping_shl((16i64) as u32)) | (dn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn emit_canon_nan(out: &mut bbp_rt::ArenaVec<u8>, rd: i64, tmp: i64) {
    cmp_x(out, rd, 27i64);
    let mut ok: i64 = emit_b_placeholder(out);
    imm64(out, tmp, 9221120237041090560u64);
    mov_x(out, rd, tmp);
    { let _a0 = ((out).len() as i64); patch_b_cond(out, ok, 3i64, _a0) };
}

pub fn fcvtzs_x_d(out: &mut bbp_rt::ArenaVec<u8>, xd: i64, dn: i64) {
    { let _a0 = ((2658664448i64 | (dn).wrapping_shl((5i64) as u32)) | xd); w32(out, _a0) };
}

pub fn scvtf_d_w(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, wn: i64) {
    { let _a0 = ((509739008i64 | (wn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn fneg_d(out: &mut bbp_rt::ArenaVec<u8>, dd: i64, dn: i64) {
    { let _a0 = ((509689856i64 | (dn).wrapping_shl((5i64) as u32)) | dd); w32(out, _a0) };
}

pub fn emit_init_cell(out: &mut bbp_rt::ArenaVec<u8>, rel_pc: i64, live_ops: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    lsr_x_imm(out, 9i64, 0i64, 32i64);
    imm32(out, 10i64, 4293918728i64);
    cmp_w(out, 9i64, 10i64);
    let mut s1: i64 = emit_b_placeholder(out);
    mov_w(out, 9i64, 0i64);
    ldr_x(out, 10i64, 19i64, 744i64);
    cmp_x(out, 9i64, 10i64);
    let mut s2: i64 = emit_b_placeholder(out);
    ldr_x(out, 10i64, 19i64, 88i64);
    ldr_w(out, 10i64, 10i64, 8i64);
    cmp_x(out, 9i64, 10i64);
    let mut s3: i64 = emit_b_placeholder(out);
    emit_node_ptr(out, 9i64, 0i64, 10i64);
    ldrsb_w(out, 10i64, 9i64, 0i64);
    cmp_w_imm(out, 10i64, 3i64);
    let mut s4: i64 = emit_b_placeholder(out);
    ldrb(out, 10i64, 9i64, 1i64);
    movz_w(out, 11i64, 1i64, 0i64);
    tst_w(out, 10i64, 11i64);
    let mut s5: i64 = emit_b_placeholder(out);
    orr_w(out, 10i64, 10i64, 11i64, 0i64);
    strb(out, 10i64, 9i64, 1i64);
    str_x(out, 1i64, 9i64, 32i64);
    let mut done: i64 = emit_b_placeholder(out);
    let mut slow: i64 = ((out).len() as i64);
    patch_b_cond(out, s1, 1i64, slow);
    patch_b_cond(out, s2, 11i64, slow);
    patch_b_cond(out, s3, 2i64, slow);
    patch_b_cond(out, s4, 1i64, slow);
    patch_b_cond(out, s5, 1i64, slow);
    emit_safepoint(out, rel_pc, live_ops);
    stp_x(out, 0i64, 1i64, 19i64, 280i64);
    emit_helper_yield(out, 18i64, throw_fixups, true);
    { let _a0 = ((out).len() as i64); patch_b(out, done, _a0) };
}

pub fn strb(out: &mut bbp_rt::ArenaVec<u8>, rt: i64, rn: i64, off: i64) {
    bbp_rt::goose_assert(((off >= 0i64) && (off < 4096i64)), 491);
    { let _a0 = (((956301312i64 | (off).wrapping_shl((10i64) as u32)) | (rn).wrapping_shl((5i64) as u32)) | rt); w32(out, _a0) };
}

pub fn emit_write_cell(out: &mut bbp_rt::ArenaVec<u8>, rel_pc: i64, live_ops: i64, throw_fixups: &mut bbp_rt::ArenaVec<i64>) {
    lsr_x_imm(out, 9i64, 0i64, 32i64);
    imm32(out, 10i64, 4293918728i64);
    cmp_w(out, 9i64, 10i64);
    let mut s1: i64 = emit_b_placeholder(out);
    mov_w(out, 9i64, 0i64);
    ldr_x(out, 10i64, 19i64, 744i64);
    cmp_x(out, 9i64, 10i64);
    let mut s2: i64 = emit_b_placeholder(out);
    ldr_x(out, 10i64, 19i64, 88i64);
    ldr_w(out, 10i64, 10i64, 8i64);
    cmp_x(out, 9i64, 10i64);
    let mut s3: i64 = emit_b_placeholder(out);
    emit_node_ptr(out, 9i64, 0i64, 10i64);
    ldrsb_w(out, 10i64, 9i64, 0i64);
    cmp_w_imm(out, 10i64, 3i64);
    let mut s4: i64 = emit_b_placeholder(out);
    ldrb(out, 10i64, 9i64, 1i64);
    movz_w(out, 11i64, 3i64, 0i64);
    and_w(out, 10i64, 10i64, 11i64);
    cmp_w_imm(out, 10i64, 1i64);
    let mut s5: i64 = emit_b_placeholder(out);
    str_x(out, 1i64, 9i64, 32i64);
    let mut done: i64 = emit_b_placeholder(out);
    let mut slow: i64 = ((out).len() as i64);
    patch_b_cond(out, s1, 1i64, slow);
    patch_b_cond(out, s2, 11i64, slow);
    patch_b_cond(out, s3, 2i64, slow);
    patch_b_cond(out, s4, 1i64, slow);
    patch_b_cond(out, s5, 1i64, slow);
    emit_safepoint(out, rel_pc, live_ops);
    stp_x(out, 0i64, 1i64, 19i64, 280i64);
    emit_helper_yield(out, 19i64, throw_fixups, true);
    { let _a0 = ((out).len() as i64); patch_b(out, done, _a0) };
}

pub fn alloc_ic(b: &mut FnBuild) -> i64 {
    if (b.next_ic >= b.ic_limit) {
        return -1i64;
    }
    let mut id: i64 = b.next_ic;
    b.next_ic = (b.next_ic).wrapping_add(1i64);
    return id;
}

