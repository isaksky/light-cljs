import std;
import .source_vm;
import .jit;
import .aot_runtime;
import .compiler_intrinsics;

namespace source;

// Checked-in stub for builds without build.rs-generated AOT service functions.
// build.rs replaces this file in OUT_DIR/goose-src/aot_services.goose with
// native Goose functions lowered from validated bbp-services.gsp bytecode.

inline fn aot_has(fid: i64) -> bool { return false; }
inline fn aot_image_hash() -> u64 { return 0; }
inline fn aot_prop_ic_count() -> i64 { return 0; }

recursive fn aot_dispatch_fn(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    fid:   i64, callee: Value, receiver: Value, argc: i64,
    a0:    Value, a1: Value, a2: Value, a3: Value, extra_base: i64,
) -> Value {
    return js_undefined();
}

// Fast-path AOT entry from source::dispatch when entering an AOT service frame.
recursive fn aot_try_enter(
    cache: jit::Cache&, owner: Job&, loops: LoopCache&,
    top:   i64, fid: i64, allowance: i64, used: i64,
) -> bool, i64 {
    return false, used;
}

// Fast-path AOT call from source::dispatch Call / CallMethod without pushing a Frame.
recursive fn aot_try_call(
    cache:     jit::Cache&, owner: Job&, loops: LoopCache&,
    top:       i64, pc: i64, target: Value, receiver: Value, first: i64, base: i64,
    allowance: i64, ran: i64, used: i64, left: i64,
) -> bool, i64, i64, i64 {
    return false, ran, used, left;
}
