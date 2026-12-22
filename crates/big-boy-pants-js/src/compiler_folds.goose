import std;
import .source_vm;
import .compiler_intrinsics;
import .numeric_loop;
import .realm;

namespace source;

struct FoldKeys {
    mapper:      Value = Value.Empty, filter: Value = Value.Empty, inc: Value = Value.Empty,
    dec:         Value = Value.Empty, identity: Value = Value.Empty, odd: Value = Value.Empty,
    even:        Value = Value.Empty, zero: Value = Value.Empty, positive: Value = Value.Empty,
    negative:    Value = Value.Empty, integer: Value = Value.Empty, numeric: Value = Value.Empty,
    fn_name:     Value = Value.Empty, nan: Value = Value.Empty, parse_int: Value = Value.Empty,
    parse_float: Value = Value.Empty,
}
fn fold_keys(h: Heap&, t: Value) -> FoldKeys {
    return FoldKeys {
        mapper:    binding(h, t, "mapSeq"), filter: binding(h, t, "filter"),
        inc:       binding(h, t, "inc"), dec: binding(h, t, "dec"),
        identity:  binding(h, t, "identity"), odd: binding(h, t, "isOdd"),
        even:      binding(h, t, "isEven"), zero: binding(h, t, "isZero"),
        positive:  binding(h, t, "isPositive"), negative: binding(h, t, "isNegative"),
        integer:   binding(h, t, "isInteger"), numeric: binding(h, t, "isNumber"),
        fn_name:   key_named(h, "f"), nan: key_named(h, "isNaN"),
        parse_int: key_named(h, "parseInt"), parse_float: key_named(h, "parseFloat"),
    };
}

enum FoldStep { Unknown, Keep, Inc, Dec, Odd, Even, Positive, Negative, Zero }

// Only the private loop after compiledFold's definition, prototype, purity
// and range checks has this intrinsic. Resolve the original functions by
// identity. Registered user closures still use the JavaScript chunk loop.
fn fold_step(h: Heap&, stage: Value) -> FoldStep {
    let f .= h.intrinsic_keys.folds;
    let op = data_slot(h, dense_slot(h, stage, 0), f.fn_name);
    let fn_value = dense_slot(h, stage, 1);
    if !op.is_object() || !fn_value.is_object() ||
        !builtin_slot(h, data_slot(h, fn_value, h.intrinsic_keys.call_key), Builtin.FunctionPrototypeCall) { return FoldStep.Unknown; }
    if op == f.mapper {
        if fn_value == f.inc { return FoldStep.Inc; }
        if fn_value == f.dec { return FoldStep.Dec; }
        if fn_value == f.identity { return FoldStep.Keep; }
    } else if op == f.filter {
        if fn_value == f.odd { return FoldStep.Odd; }
        if fn_value == f.even { return FoldStep.Even; }
        if fn_value == f.zero { return FoldStep.Zero; }
        if fn_value == f.positive { return FoldStep.Positive; }
        if fn_value == f.negative { return FoldStep.Negative; }
        if fn_value == f.numeric || fn_value == f.integer { return FoldStep.Keep; }
    }
    return FoldStep.Unknown;
}

// On safe integers even? and odd? cannot throw, and none of these stages
// have side effects, so a chunk needs no temporary JS arrays. Preserve
// the JS range calculation (including -0), first item and reduction order.
// A late guard miss has no observable effects. Unbounded loops, empty
// reductions and calls to the reducer's zero arity stay in the VM.
fn fold_range(job: Job&, args: const Value[:]) -> Value {
    if args.len != 7 || !args[1].is_object() || !args[5].is_number() || !args[6].is_number() { return Value.Empty; }
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.chunks; let f .= k.folds;
    let stages = args[1]; let a .= node(h, stages.id()); let depth: i64 = a.length;
    var count = number_index(args[4]);
    if a.kind != node_kind::Array || a.initialized || depth < 1 || depth > 32 || count < 1 || count * depth > 4194304 ||
        !builtin_slot(h, data_slot(h, args[0], k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    let rf = data_slot(h, args[0], k.vectors.arity_two);
    if !rf.is_object() || (rf != c.sum && rf != c.difference && rf != c.product && rf != c.quotient) ||
        lexical_entry(job, f.nan).found || lexical_entry(job, f.parse_int).found || lexical_entry(job, f.parse_float).found { return Value.Empty; }
    var steps: FoldStep[32] = [FoldStep.Unknown; 32];
    for i in depth {
        let op = fold_step(h, dense_slot(h, stages, depth - 1 - i));
        if op == FoldStep.Unknown { return Value.Empty; }
        steps[i] = op;
    }
    var have = args[3] == boolean(true);
    if have && !args[2].is_number() { return Value.Empty; }
    var result = if have { args[2].num() } else { 0.0 };
    var start = args[5].num(); let stride = args[6].num();
    while count > 0 {
        let size = min(count, 32);
        for i in size {
            var x = start + i * stride;
            var keep = true;
            for step in steps[0..depth] {
                if !safe_integer(x) { return Value.Empty; }
                match step {
                    Keep => {},
                    Inc => { x += 1.0; },
                    Dec => { x -= 1.0; },
                    Odd => { keep = ((x as i64) & 1) != 0; },
                    Even => { keep = ((x as i64) & 1) == 0; },
                    Positive => { keep = x > 0; },
                    Negative => { keep = x < 0; },
                    Zero => { keep = x == 0; },
                    Unknown => { return Value.Empty; },
                }
                if !keep { break; }
            }
            if !keep { continue; }
            if !have { have = true; result = x; }
            else if rf == c.sum { result += x; }
            else if rf == c.difference { result -= x; }
            else if rf == c.product { result *= x; }
            else { result /= x; }
        }
        start += size * stride; count -= size;
    }
    return if have { number(result) } else { Value.Empty };
}
