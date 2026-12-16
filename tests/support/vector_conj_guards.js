"use strict";

// Run the same seven-item calls against the IMeta-off Node runtime and the
// compiler's readable :advanced slice. Count cells because some invalid public
// counts give identical final storage even if a guard is accidentally removed.
module.exports = function checkVectorConjGuards(make, view, batch, step, probe, direct) {
  const assert = require('node:assert/strict');
  const proto = Object.getPrototypeOf(make(2, [1, 2]));
  const key = 'cljs$core$ICollection$_conj$arity$2$LKEY';
  const desc = Object.getOwnPropertyDescriptor(proto, key);
  const method = desc.value;
  const repeat = append => v => {
    for (let x = 3; x <= 9; x++) v = append(v, x);
    return v;
  };
  const steps = repeat(step);
  const directSteps = direct && repeat(direct);

  // Compare storage directly. Traversing a synthetic two-billion-item vector
  // would require building an entire trie just to check a tail append.
  function check(label, setup, cells = 7, entries = 1, directLog) {
    function run(append) {
      const log = [];
      const v = setup(log);
      probe.cells = probe.many = probe.batch = 0;
      const r = append(v);
      assert.equal(probe.many, append === batch ? 1 : 0, label + ' conjMany');
      assert.equal(probe.batch, append === batch ? entries : 0, label + ' vecConjBatch');
      assert.equal(probe.cells, append === batch ? cells : 7, label + ' VectorCells');
      return {count: r.cnt$LKEY, shift: r.shift$LKEY, tail: Array.from(r.tail$LKEY), log: log.slice()};
    }
    const expected = run(steps);
    assert.deepEqual(run(batch), expected, label);
    if (directSteps) {
      assert.deepEqual(run(directSteps), {...expected, log: directLog ?? expected.log}, label);
    }
    return expected;
  }

  const pair = () => make(2, [1, 2]);
  check('ordinary', pair, 1);
  check('vector view', () => {
    const v = view();
    step(v, 0); // Materialize the view's cached trie before counting appends.
    return v;
  }, 1);
  check('custom dispatch before storage', log => {
    const v = pair();
    Object.defineProperty(v, key, {value(self, x) {
      log.push(x);
      return make(2, [99, x]);
    }});
    return Object.defineProperty(v, 'tail$LKEY', {get() { throw Error('tail read'); }});
  }, 7, 0);
  check('tail length differs from offset', () => make(2, [1]));
  // At 0x7fffffe0 the tail is full, so use the next count to isolate the limit.
  check('large matching count', () => make(0x7fffffe1, [1]));
  check('fractional count', () => make(1.5, [1]));
  check('coercible count', log => make({valueOf() { log.push('count'); return 2; }}, [1, 2]));
  for (const n of [26, 32]) {
    check('overflow at ' + n, () => make(n, Array.from({length: n}, (_, i) => i)));
  }
  check('caller tail', log => {
    const tail = [1, 2];
    Object.defineProperty(tail, 0, {get() { log.push('read'); return 1; }});
    return make(2, tail);
  }, 1);
  check('metadata replaces tail', log => {
    const v = pair();
    return Object.defineProperty(v, 'meta$LKEY', {get() {
      log.push('meta');
      v.tail$LKEY = [10, 20];
      return null;
    }});
  }, 1);

  const parent = Object.getPrototypeOf(proto);
  try {
    // Searching this new parent for fields would itself be observable.
    Object.setPrototypeOf(proto, new Proxy(parent, {
      has() { throw Error('unexpected prototype search'); }
    }));
    check('changed vector prototype parent', pair);
  } finally {
    Object.setPrototypeOf(proto, parent);
  }

  const fnParent = Object.getPrototypeOf(method);
  try {
    const inherited = check('inherited method.call', log => {
      Object.setPrototypeOf(method, Object.create(fnParent, {
        call: {get() { log.push('call'); return fnParent.call; }}
      }));
      return pair();
    });
    assert.deepEqual(inherited.log, Array(7).fill('call'));
  } finally {
    Object.setPrototypeOf(method, fnParent);
  }

  try {
    check('own method.call getter', log => {
      Object.defineProperty(method, 'call', {configurable: true,
        get() { log.push('call'); return fnParent.call; }});
      return pair();
    });
    const custom = check('custom method.call', log => {
      Object.defineProperty(method, 'call', {configurable: true, value(receiver, self, x) {
        assert.equal(this, method);
        assert.equal(receiver, self);
        log.push(x);
        return Reflect.apply(method, receiver, [self, -x]);
      }});
      return pair();
    });
    assert.deepEqual(custom.tail, [1, 2, -3, -4, -5, -6, -7, -8, -9]);
    assert.deepEqual(custom.log, [3, 4, 5, 6, 7, 8, 9]);

    const failure = Error('third call');
    for (const append of [steps, batch, directSteps].filter(Boolean)) {
      const seen = [];
      Object.defineProperty(method, 'call', {configurable: true, get() {
        seen.push('get');
        if (seen.length === 5) throw failure;
        return function(receiver, self, x) {
          seen.push(x);
          return Reflect.apply(method, receiver, [self, x]);
        };
      }});
      assert.throws(() => append(pair()), e => e === failure);
      assert.deepEqual(seen, ['get', 3, 'get', 4, 'get']);
    }
  } finally {
    delete method.call;
  }

  // Each constructor write can expose an intermediate result.
  for (const field of ['meta$LKEY', 'cnt$LKEY', 'shift$LKEY', 'root$LKEY', 'tail$LKEY', 'hash$LKEY']) {
    try {
      check('prototype setter ' + field, log => {
        const v = pair();
        Object.defineProperty(proto, field, {configurable: true, set(value) {
          log.push('set');
          Object.defineProperty(this, field, {value, writable: true, configurable: true});
        }});
        return v;
      });
    } finally {
      delete proto[field];
    }
  }

  const kind = 'cljs$lang$kind$$LKEY';
  const kindDesc = Object.getOwnPropertyDescriptor(proto, kind);
  try {
    // The advanced site checks the slot directly and skips the keyed kind.
    const kinds = check('prototype kind getter', log => {
      Object.defineProperty(proto, kind, {configurable: true,
        get() { log.push(this.cnt$LKEY); return kindDesc.value; }});
      return pair();
    }, 7, 1, []);
    assert.deepEqual(kinds.log, [2, 3, 4, 5, 6, 7, 8]);
  } finally {
    Object.defineProperty(proto, kind, kindDesc);
  }

  try {
    check('prototype sub getter', log => {
      Object.defineProperty(proto, 'sub$LKEY', {configurable: true,
        get() { log.push(this.cnt$LKEY); return undefined; }});
      return pair();
    });
  } finally {
    delete proto.sub$LKEY;
  }

  try {
    check('metadata installs method getter', log => {
      Object.defineProperty(proto, key, desc);
      return Object.defineProperty(pair(), 'meta$LKEY', {get() {
        Object.defineProperty(proto, key, {configurable: true,
          get() { log.push(this.cnt$LKEY); return method; }});
        return null;
      }});
    });
  } finally {
    Object.defineProperty(proto, key, desc);
  }

  // An own builtin on the input reaches the descriptor guard. Without it the
  // setter-only method is already absent on the first dispatch.
  try {
    Object.defineProperty(proto, key, {configurable: true, set() {}});
    for (const own of [false, true]) {
      const v = pair();
      if (own) Object.defineProperty(v, key, desc);
      // A sliced build may omit the protocol fallback of the full runtime.
      const observe = append => {
        probe.cells = 0;
        let r;
        try { r = append(v); }
        catch (e) { return [probe.cells, e.name, e.message]; }
        return [probe.cells, r.cnt$LKEY, Array.from(r.tail$LKEY)];
      };
      probe.many = probe.batch = 0;
      assert.deepEqual(observe(batch), observe(steps), 'setter-only method');
      assert.equal(probe.many, 1);
      assert.equal(probe.batch, own ? 1 : 0);
    }
  } finally {
    Object.defineProperty(proto, key, desc);
  }

  const {proxy, revoke} = Proxy.revocable(pair(), {});
  revoke();
  probe.many = probe.batch = 0;
  assert.throws(() => batch(proxy), {name: 'TypeError'});
  assert.throws(() => steps(proxy), {name: 'TypeError'});
  assert.equal(probe.many, 1);
  assert.equal(probe.batch, 0);
};
