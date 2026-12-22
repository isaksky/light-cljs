// goose build --debug src/prototype_cache_tests.goose -o /tmp/prototype-tests
import std;
import .source_vm;
import .js_lower;
import .vm;
import .realm;
import .property_cache;
import .application;

fn invoke(h: source::Heap&, code: source::Code&, loops: source::LoopCache&, fn_value: source::Value, args: const source::Value[:]) -> source::Value {
    var job = source::Job { heap: h, writable_code: code, inline_calls: true };
    var backend = source::Portable {};
    assert(source::start(job, fn_value, args));
    defer { assert(source::retire(job)); }
    assert(source::run_application(job, -1, loops, backend) == tiny::Outcome.Complete);
    assert(job.fault == source::Fault.None);
    return job.result;
}

// Retain the same realm and bytecode sites across requests. Skip only the
// intervening counter increments, then let a real JS mutation do the wrap.
fn exercise(script: const u8[:], before: source::Value, after: source::Value, wrap: bool) {
    var tree = js::Tree { inherited_strict: true }; var bytes: u8[>..] = [];
    assert(js::compile(tree, script, bytes));
    var code = source::Code {}; assert(source::load_bytes(code, bytes));
    var h = source::Heap { code: code, limits: application::limits(67108864, 1048576) }; assert(source::initialize(h));
    application::enable_caches(h, 1048576);
    assert(h.field_cache.len == source::field_sites);
    var loops = source::LoopCache {};
    let entry = source::closure(h, 0, []);
    let f = invoke(h, code, loops, entry, []);
    assert(invoke(h, code, loops, f, [source::number(0)]) == before);
    let epoch = h.resolution.proto_epoch;
    if wrap {
        assert(epoch == 1);
        h.resolution.spread_epoch_both = epoch; h.resolution.spread_epoch_iter = epoch;
        h.resolution.proto_epoch = 4294967295;
    }
    assert(invoke(h, code, loops, f, [source::number(1)]) == after);
    if wrap {
        assert(h.resolution.proto_epoch == 1 && h.resolution.spread_epoch_both == 0 && h.resolution.spread_epoch_iter == 0);
    } else {
        assert(h.resolution.proto_epoch != epoch);
    }
}

fn main() {
    let one = source::number(1); let two = source::number(2); let missing = source::js_undefined();
    exercise("(()=>{const p={x:1},o=Object.create(p);return i=>{if(i)p.x=2;return o.x}})()", one, two, true);
    exercise("(()=>{const p={},o=Object.create(p);return i=>{if(i)p.x=2;return o.x}})()", missing, two, true);
    exercise("(()=>{Number.prototype.x=1;return i=>{if(i)Number.prototype.x=2;return (5).x}})()", one, two, true);
    exercise("(()=>{String.prototype.x=1;return i=>{if(i)String.prototype.x=2;return 'a'.x}})()", one, two, true);
    exercise("(()=>{const p={};return i=>{if(i)Object.defineProperty(p,'x',{set(v){this.y=v}});const o=Object.create(p);o.x=2;return o.y}})()", missing, two, true);

    // Watch an empty prototype via an inherited property before filling it.
    // Dense in-place changes cannot rely on element-run growth to invalidate.
    let array = "(()=>{const a=[];a.x=1;void Object.create(a).x;a.push(1,2);return i=>{if(i)";
    let obj = "(()=>{const a={x:1};void Object.create(a).x;a[0]=1;a[2]=3;return i=>{if(i)";
    let tail = ";return a[0]}})()";
    exercise(str(array, "delete a[0]", tail), one, missing, false);
    exercise(str(array, "a.reverse()", tail), one, two, false);
    exercise(str(array, "a.copyWithin(0,1)", tail), one, two, false);
    exercise(str(array, "Object.preventExtensions(a)", tail), one, one, false);
    exercise(str(array, "Object.defineProperty(a,'length',{writable:false})", tail), one, one, false);
    exercise(str(obj, "a[0]=2", tail), one, two, false);
    exercise(str(obj, "a['0']=2", tail), one, two, false);
    exercise(str(obj, "delete a[0]", tail), one, missing, false);
}
