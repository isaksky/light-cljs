// From repo root:
// goose build --debug crates/big-boy-pants-js/src/jit_method_tests.goose -o /tmp/jit-method-tests && /tmp/jit-method-tests
import std;
import .vm;
import .source_vm;
import .js_lower;
import .jit;
import .jit_method;
import .property_cache;

fn run_script(script: const u8[:], use_method_jit: bool, force_gc_every: i64 = 0, pack_arrays: bool = false) -> source::Value, i64, i64 {
    var tree = js::Tree { inherited_strict: true };
    var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff, nodes: 200000, values: 1048576 } };
    assert(source::initialize(h));
    h.field_cache.resize(source::field_sites, source::FieldSite {});
    h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    h.dictionary_sites.resize(source::shape_sites, 0);

    var job = source::Job { heap: h, writable_code: code, inline_calls: true, pack_arrays: pack_arrays };
    var loops = source::LoopCache {};
    var cache = jit::Cache {};
    jit::open(cache);
    cache.calls_enabled = false;
    cache.fragments_enabled = false;
    cache.method_enabled = use_method_jit && cache.arm;
    cache.method_report = false;
    cache.call_spare = 4194304;
    defer { jit::close(cache); }

    assert(source::start(job, source::closure(h, 0, []), []));
    let slice = if force_gc_every > 0 { force_gc_every } else { 65536 };
    loop {
        let out = source::run_unlimited_application(job, slice, loops, cache);
        if out == tiny::Outcome.Complete { break; }
        assert(out == tiny::Outcome.Yielded);
        if force_gc_every > 0 {
            h.reclaim = true;
            source::reclaim(job);
        }
    }
    let res = job.result;
    let compiled = cache.method_compiled;
    let deopts = cache.method_deopts;
    assert(source::retire(job));
    return res, compiled, deopts;
}

fn check_case(name: const u8[:], script: const u8[:], force_gc: i64 = 0) {
    let interp, _, _ = run_script(script, false, force_gc);
    let native, compiled, deopts = run_script(script, true, force_gc);
    assert(interp.is_number() && native.is_number());
    if interp.num() != native.num() {
        write_stderr(str("FAIL ", name, ": interp=", interp.num(), " native=", native.num(), " (compiled=", compiled, " deopts=", deopts, ")\n"));
        abort("method_jit mismatch");
    }
    assert(compiled > 0);
    write_stderr(str("PASS ", name, " = ", native.num(), " (compiled=", compiled, " deopts=", deopts, ")\n"));
}

fn main() {
    assert(method_jit::layout_ok());

    check_case("arith_and_recursion",
        "function fib(n){return n<=1?n:fib(n-1)+fib(n-2);} function mix(a,b){let s=0;for(let i=0;i<40;i++){s=(s+((a^i)+(b&7)-(i>>1)+((i<<2)>>>1)))|0;}return s;} let acc=0;for(let i=0;i<30;i++)acc+=mix(i*3,i+5); fib(16)+acc;");

    check_case("calls_and_fp_call",
        "function sum6(a,b,c,d,e,f){return a+b*2+c*3+d*4+e*5+f*6;} const box={base:10,add(x,y){return this.base+x+y;}}; function driver(n){let t=0;for(let i=0;i<n;i++){t+=sum6(i,1,2,3,4,5);t+=sum6.call(null,i,2,3,4,5,6);t+=box.add(i,3);t+=box.add.call({base:20},i,4);}return t;} let r=0;for(let k=0;k<25;k++)r=driver(40); r;");

    check_case("property_and_array_ics",
        "function makeObj(v){return {a:v,b:v+1,c:v+2,d:v+3,e:v+4,f:v+5};} function step(o,arr,i){o.a=o.a+1;o.e=o.e+2;arr[i&7]=arr[i&7]+o.f;return o.a+o.b+o.c+o.d+o.e+o.f+arr.length+arr[i&7];} const proto1={p:100},proto2={p:200},child=Object.create(proto1); function readP(x){return x.p;} const arr=[1,2,3,4,5,6,7,8],o=makeObj(1); let total=0;for(let i=0;i<60;i++){if(i===30)Object.setPrototypeOf(child,proto2);if(i===45)proto2.p=300;total+=step(o,arr,i)+readP(child);} total;");

    check_case("closures_and_allocs",
        "function makeCounter(start){let c=start;return function(step){c=c+step;return c;};} function run(n){let sum=0;for(let i=0;i<n;i++){const fn=makeCounter(i);const pair={x:fn(1),y:[fn(2),fn(3)]};sum+=pair.x+pair.y[0]+pair.y[1];}return sum;} let ans=0;for(let k=0;k<25;k++)ans=run(50); ans;");

    check_case("exceptions_and_finally",
        "let log=0; function leaf(x){if(x===0)throw 10;if(x===1)return null.boom;return x*2;} function mid(x){try{if(x===2)return 77;return leaf(x);}finally{log+=1;}} function outer(x){try{return mid(x);}catch(e){return typeof e==='number'?e+5:99;}finally{log+=10;}} let total=0;for(let i=0;i<40;i++){total+=outer(i%4);} total+log;");

    // Nested for-of with array destructuring (nested PushFinally/PopFinally/EndFinally, Penpot cuerdas.core regression!)
    check_case("nested_forof_destructure_finally",
        "function sumMap(m){let acc=0; for(const [k,v] of m){acc+=k*10+v;} return acc;} function nestedTry(x){let t=0; try{try{t+=x;}finally{t+=1;} t+=10;}finally{t+=100;} return t;} const m=new Map([[1,2],[3,4],[5,6]]); let res=0; for(let i=0;i<40;i++){res+=sumMap(m)+nestedTry(i);} res;");

    // Lazy closure ICs, primitive/string ICs, dictionary global & object ICs, dense array Empty-slot writes, narrow/wide string === & truthy, short-circuit superinstructions
    check_case("hot_ics_strings_empty_elems_super",
        "globalThis.GVAL=5; let lexShadow=100; const dict={a:1,b:2,del:3}; delete dict.del; Number.prototype.myTag=3; function inc(x){return x+1;} function run(arr,s1,s2,w1,w2,k){let acc=0; const f=inc; acc+=f.call(null,k)+(f.noSuch??2)+(f.length)+dict.a+dict.b+GVAL+lexShadow; acc+=(k.myTag??0)+(s1.length)+(s1===s2?10:0)+(s1==='hello'?20:0)+(w1===w2?30:0)+(s1?1:0)+(''?100:2); const x=k>0&&dict.a; const y=k<0||dict.b; arr[k&31]=k+1; return acc+(x?1:0)+(y?2:0)+arr[k&31];} const buf=new Array(32); let total=0; for(let i=0;i<60;i++){total+=run(buf,'hel'+'lo','hello','caf\\u00e9\\u2603','caf\\u00e9\\u2603',i);} delete Number.prototype.myTag; total;");

    check_case("args_rest_forof_construct",
        "function Point(x,y){this.x=x;this.y=y;} function varargs(){let s=arguments.length;for(let i=0;i<arguments.length;i++)s+=arguments[i];const sl=Array.prototype.slice.call(arguments,1);for(const x of sl)s+=x;return s;} function restFn(a,...xs){let s=a;for(const v of xs)s+=v;return s;} function driver(i){const p=new Point(i,i+1);const t=typeof p==='object'&&typeof varargs==='function'&&typeof i==='number'?1:0;return p.x+p.y+varargs(1,2,3,4,5)+restFn(10,1,2,3)+t;} let acc=0;for(let i=0;i<40;i++)acc+=driver(i); acc;");

    // Mid-call-stack GC / Deopt stress: deep recursion + loop + try/finally + >4 args, force reclaim every 25 steps!
    let interp_d, _, _ = run_script(
        "let fcount=0; function deep(n,a,b,c,d,e){try{const obj={v:n,extra:[a,b,c,d,e]};let s=0;for(let k=0;k<4;k++)s+=k;if(n<=0)return obj.extra[0]+obj.extra[4]+s;return obj.v+s+deep(n-1,a+1,b,c,d,e+1);}finally{fcount+=1;}} let total=0;for(let i=0;i<24;i++)total+=deep(12,i,2,3,4,5); total+fcount;",
        false, 25);
    let native_d, comp_d, deopts_d = run_script(
        "let fcount=0; function deep(n,a,b,c,d,e){try{const obj={v:n,extra:[a,b,c,d,e]};let s=0;for(let k=0;k<4;k++)s+=k;if(n<=0)return obj.extra[0]+obj.extra[4]+s;return obj.v+s+deep(n-1,a+1,b,c,d,e+1);}finally{fcount+=1;}} let total=0;for(let i=0;i<24;i++)total+=deep(12,i,2,3,4,5); total+fcount;",
        true, 25);
    assert(interp_d.is_number() && native_d.is_number() && interp_d.num() == native_d.num());
    assert(comp_d > 0 && deopts_d > 0);
    write_stderr(str("PASS gc_deopt_midstack = ", native_d.num(), " (compiled=", comp_d, " deopts=", deopts_d, ")\n"));

    // Nested JIT -> Builtin (Array.prototype.map) -> JIT callback + dictionary + getter/setter + sparse array
    check_case("reentrant_builtin_dict_getter",
        "let gcalls=0; const o={a:1,b:2,drop:3}; delete o.drop; Object.defineProperty(o,'g',{get(){gcalls++;return 7;}}); const xs=[1,2,3,4,5]; delete xs[2]; function mapper(v,idx){return (v===undefined?10:v)+o.a+o.g+idx;} function run(arr){const ys=arr.map(mapper); let s=0; for(let i=0;i<ys.length;i++) s+=(ys[i]===undefined?0:ys[i]); return s;} let t=0; for(let k=0;k<30;k++) t+=run(xs); t+gcalls;");

    // Batch 1 optimizations: lexical globals, 2-way polymorphic ICs, deferred arguments[i], inline Append/push/pop/isArray/charCodeAt, ArrayIterStep, InitCell, OOB/hole GetIndexed
    check_case("batch1_lexical_poly_args_builtins_iter",
        "let lexCounter=10; const lexBase=5; globalThis.GBASE=7; function poly(o){return o.x+o.y;} function varIdx(){const n=arguments.length; let s=n+arguments[0]+arguments[4]; for(let i=0;i<n;i++) s+=arguments[i]; return s+(arguments[99]===undefined?1:0);} function work(k){lexCounter+=1; const a={x:k,y:1}; const b={y:2,x:k+1}; const arr=[k,k+1,k+2,k+3]; arr.push(k+4); const popped=arr.pop(); const fresh=[]; fresh.push(popped); fresh.push(k); const holeArr=[1,,3]; let s=poly(a)+poly(b)+lexCounter+lexBase+GBASE+varIdx(1,2,3,4,5,6); s+=(Array.isArray(arr)?1:0)+(Array.isArray(a)?100:0)+(Array.isArray(42)?200:0); s+='hello'.charCodeAt(k%5)+('caf\\u00e9'.charCodeAt(3)); s+=(arr[99]===undefined?3:0)+(holeArr[1]===undefined?4:0); for(const v of arr) s+=v; for(const v of fresh) s+=v; return s;} let acc=0; for(let i=0;i<50;i++) acc+=work(i); acc;");

    // Verify pop clears underlying slot (if length extended back, popped index is undefined hole) & Array.prototype index invalidates clean_indices
    check_case("pop_hole_and_proto_index",
        "function f(a){a.push(10); a.push(20); const p=a.pop(); a.length=2; return p+(a[1]===undefined?100:a[1]);} function r(a){return a[5]===undefined?7:a[5];} let t=0; for(let i=0;i<50;i++){t+=f([]); const x=[1,2]; if(i===30) Array.prototype[5]=99; t+=r(x);} delete Array.prototype[5]; t;");

    // OSR into hot loop inside a function called ONLY ONCE (like rangeReduce in large-transduce!)
    {
        let script = "function makeStep(k){return function(acc,x){acc.push(x+k); return acc.length+(x&7);};} function runOnce(n,fn,a,b,c,d){const acc=[]; let s=a+b+c+d; for(let i=0;i<n;i++){s+=fn(acc,i); if(acc.length>8) acc.pop();} return s+acc.length+arguments.length+arguments[4];} runOnce(2500,makeStep(3),1,2,3,4);";
        let interp, _, _ = run_script(script, false, 0);
        let native, compiled, deopts = run_script(script, true, 0);
        assert(interp.is_number() && native.is_number() && interp.num() == native.num());
        assert(compiled >= 2); // Both `fn` (call) AND `runOnce` (OSR!) must compile!
        write_stderr(str("PASS osr_single_call_hot_loop = ", native.num(), " (compiled=", compiled, " deopts=", deopts, ")\n"));
    }

    // Bitmap-packed sparse arrays (pack_arrays=true during GC reclaim): both GetIndexed and for-of CallIterNext must respect array_flag::Bitmap!
    {
        let script = "const a = new Array(16); a[2] = 10; a[5] = 20; a[11] = 30; a[15] = 40; function readAll(arr){let s=0; for(let i=0;i<arr.length;i++){const v=arr[i]; s+=(v===undefined?1:v);} for(const v of arr){s+=(v===undefined?2:v*3);} return s;} let total=0; for(let k=0;k<40;k++){total+=readAll(a);} total;";
        let interp, _, _ = run_script(script, false, 60, true);
        let native, compiled, deopts = run_script(script, true, 60, true);
        assert(interp.is_number() && native.is_number() && interp.num() == native.num());
        assert(compiled > 0);
        write_stderr(str("PASS bitmap_packed_array_get_and_iter = ", native.num(), " (compiled=", compiled, " deopts=", deopts, ")\n"));
    }

    // MemoryLimit enforcement under inline bump-pointer allocation
    {
        var tree = js::Tree { inherited_strict: true };
        var data: u8[>..] = [];
        var code = source::Code {};
        assert(js::compile(tree, "function alloc(n){let a=[];for(let i=0;i<n;i++)a.push({x:i});return a.length;} let s=0;for(let k=0;k<30;k++)s+=alloc(1000);s;", data) && source::load_bytes(code, data));
        var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff, nodes: 800, values: 8000 } };
        assert(source::initialize(h));
        h.field_cache.resize(source::field_sites, source::FieldSite {});
        var job = source::Job { heap: h, writable_code: code, inline_calls: true };
        var loops = source::LoopCache {};
        var cache = jit::Cache {};
        jit::open(cache);
        cache.calls_enabled = false; cache.fragments_enabled = false; cache.method_enabled = cache.arm;
        cache.call_spare = 4194304;
        defer { jit::close(cache); }
        assert(source::start(job, source::closure(h, 0, []), []));
        var out = tiny::Outcome.Yielded;
        while out == tiny::Outcome.Yielded { out = source::run_unlimited_application(job, 65536, loops, cache); }
        assert(out == tiny::Outcome.Failed && job.fault == source::Fault.MemoryLimit);
        assert(source::retire(job));
        write_stderr("PASS memory_limit_enforcement\n");
    }

    // Regression: ToPropertyKey must push `obj` onto job.operands (otherwise reads caller stack / null) and keep `obj` rooted in safepoint (d - 1)
    check_case("to_property_key_and_null_base",
        "function bump(o, k){o[k] = (o[k] || 0) + 1; return o[k];} function compound(o, k){o[k] += 2; return o[k];} const obj = {a: 1, 0: 10}; const keyObj = {toString(){return 'a';}}; let total = 0; for(let i = 0; i < 40; i++){const pair = [null, compound(obj, i & 1 ? 'a' : 0)]; total += pair[1] + compound(obj, keyObj);} let errs = 0; for(let i = 0; i < 40; i++){try{compound(null, 'a');}catch(e){if(e instanceof TypeError) errs++;}} total + errs;",
        20);

    // Regression: interpreter frame catching a throw from a JIT-compiled callee in the same frame must reload pc instead of falling through
    check_case("same_frame_try_catch_after_jit_throw",
        "function mayThrow(x){if(x > 25) throw new TypeError('boom'); return x + 1;} let s = 0; for(let i = 0; i < 40; i++){try{s += mayThrow(i);}catch(e){s += 100;}} s;");

    // Regression: lazy method_ics starts at 256 slots and grows on demand past 256
    check_case("lazy_method_ic_growth",
        "function makeBig(k){return function(o){return o.a+o.b+o.c+o.d+o.e+o.f+o.g+o.h+o.i+o.j+o.k+o.l+o.m+o.n+o.p+o.q+k;};} const fns=[]; for(let i=0;i<24;i++) fns.push(makeBig(i)); const o={a:1,b:2,c:3,d:4,e:5,f:6,g:7,h:8,i:9,j:10,k:11,l:12,m:13,n:14,p:15,q:16}; let sum=0; for(let r=0;r<25;r++){for(let i=0;i<fns.length;i++) sum+=fns[i](o);} sum;");

    // Regression: aot_settle_op deopt (suspended getter/apply/slow-call) must resume at rel_pc, not rel_pc - 1
    check_case("settle_op_deopt_no_reexec",
        "function inner(a,b,c){let s=a+b+c; for(let i=0;i<10;i++) s+=i; return s;} const box={get val(){let s=0; for(let i=0;i<10;i++) s+=i; return s;}}; function driver(x){return inner.apply(null,[x,x+1,x+2]) + box.val;} let t=0; for(let i=0;i<40;i++) t+=driver(i); t;",
        15);

    // Regression: Function.prototype.call on Builtins (Object.keys.call, Array.prototype.slice.call) under GC deopts
    check_case("fp_call_on_builtin_with_deopts",
        "function work(o){const ks=Object.keys.call(null,o); const sl=Array.prototype.slice.call([1,2,3,4],1); return ks.length+sl.length+o.a;} const obj={a:5,b:6,c:7}; let acc=0; for(let i=0;i<40;i++) acc+=work(obj); acc;",
        20);

    // Regression: method_ensure_init must drop compiled functions when realm changes even if Code has >= function count
    {
        var cache = jit::Cache {};
        jit::open(cache);
        cache.calls_enabled = false; cache.fragments_enabled = false; cache.method_enabled = cache.arm;
        cache.call_spare = 4194304;
        defer { jit::close(cache); }
        var r1: f64 = 0; var r2: f64 = 0;
        {
            var tree = js::Tree { inherited_strict: true };
            var data: u8[>..] = []; var code = source::Code {};
            assert(js::compile(tree, "function f(x){return x+10;} let s=0; for(let i=0;i<30;i++) s+=f(i); s;", data) && source::load_bytes(code, data));
            var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff, nodes: 200000, values: 1048576 } };
            assert(source::initialize(h));
            h.field_cache.resize(source::field_sites, source::FieldSite {});
            var job = source::Job { heap: h, writable_code: code, inline_calls: true };
            var loops = source::LoopCache {};
            assert(source::start(job, source::closure(h, 0, []), []));
            while source::run_unlimited_application(job, 65536, loops, cache) == tiny::Outcome.Yielded {}
            r1 = job.result.num();
            assert(source::retire(job));
        }
        {
            var tree = js::Tree { inherited_strict: true };
            var data: u8[>..] = []; var code = source::Code {};
            assert(js::compile(tree, "function f(x){return x*3+7;} function g(y){return y+1;} let s=0; for(let i=0;i<30;i++) s+=f(i)+g(i); s;", data) && source::load_bytes(code, data));
            var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff, nodes: 200000, values: 1048576 } };
            assert(source::initialize(h));
            h.field_cache.resize(source::field_sites, source::FieldSite {});
            var job = source::Job { heap: h, writable_code: code, inline_calls: true };
            var loops = source::LoopCache {};
            assert(source::start(job, source::closure(h, 0, []), []));
            while source::run_unlimited_application(job, 65536, loops, cache) == tiny::Outcome.Yielded {}
            r2 = job.result.num();
            assert(source::retire(job));
        }
        assert(r1 == 735.0 && r2 == 1980.0);
        write_stderr("PASS realm_change_drops_stale_method_code\n");
    }

    // Regression: Method JIT field_cache site PCs (0x20000000 + abs_pc) must not collide with
    // build-time AOT site PCs (0x40000000 + static GSP offset) after cold functions thaw.
    {
        var tree = js::Tree { inherited_strict: true };
        var data: u8[>..] = []; var code = source::Code {};
        assert(js::compile(tree, "globalThis.GA=11; globalThis.GB=99; globalThis.f=function(o){return o.a + GA;}; globalThis.run=function(o){let s=0; for(let i=0;i<30;i++) s+=f(o); return s;}; ({a:3,b:77});", data) && source::load_bytes(code, data));
        var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff, nodes: 200000, values: 1048576 } };
        assert(source::initialize(h));
        h.field_cache.resize(source::field_sites, source::FieldSite {});
        var job = source::Job { heap: h, writable_code: code, inline_calls: true };
        var loops = source::LoopCache {};
        var cache = jit::Cache {};
        jit::open(cache);
        cache.calls_enabled = false; cache.fragments_enabled = false; cache.method_enabled = cache.arm;
        cache.call_spare = 4194304;
        defer { jit::close(cache); }
        // Phase 1: create globals and target object so we know their exact runtime shapes.
        assert(source::start(job, source::closure(h, 0, []), []));
        while source::run_unlimited_application(job, 65536, loops, cache) == tiny::Outcome.Yielded {}
        let obj = job.result;
        assert(obj.is_object());
        let o_shape = source::node(h, obj.id()).shape_id();
        let g_shape = source::node(h, h.global.id()).shape_id();
        let run_k = source::text(h, "run");
        let run_fn, found_run = source::own_property(h, h.global, run_k);
        assert(found_run && run_fn.is_object());
        assert(source::retire(job));
        assert(source::reset(job));
        // Phase 2: poison every 0x40000000 + abs_pc site for both o_shape (pointing at slot 1 = b = 77)
        // and g_shape (pointing at slot 0, not GA). If Method JIT used 0x40000000 + abs_pc it would hit
        // these poisoned AOT entries and return the wrong value instead of 30 * (3 + 11) = 420.
        for pc in code.ins.len {
            let aot_pc: i64 = 0x40000000 + pc;
            let o_idx = source::field_index(aot_pc, o_shape);
            h.field_cache[o_idx] = source::FieldSite { site: aot_pc as u32, shape: o_shape, aux: 1, mode: field_mode::OwnShape, kind: node_kind::Object };
            let g_idx = source::field_index(aot_pc, g_shape);
            h.field_cache[g_idx] = source::FieldSite { site: aot_pc as u32, shape: g_shape, aux: 0, mode: field_mode::OwnShape, kind: node_kind::Object };
        }
        assert(source::start(job, run_fn, [obj]));
        while source::run_unlimited_application(job, 65536, loops, cache) == tiny::Outcome.Yielded {}
        assert(job.result.is_number() && job.result.num() == 420.0 && cache.method_compiled > 0);
        // Verify Method JIT populated 0x20000000+ entries.
        var saw_mj: i64 = 0;
        for fs in h.field_cache {
            if fs.mode != field_mode::None && fs.site >= 0x20000000 && fs.site < 0x40000000 { saw_mj += 1; }
        }
        assert(saw_mj > 0);
        assert(source::retire(job));
        write_stderr("PASS method_jit_field_cache_disjoint_from_aot\n");
    }

    write_stderr("ALL METHOD JIT TESTS PASSED!\n");
}
