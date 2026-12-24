  // These helpers belong to evaluated units only. A direct reduction is
  // the sole owner of its lazy pipeline. Elide the intermediate seq cells
  // only while all code which could observe them is known to be unchanged.
  const chunkClass = ArrayChunkCell.prototype, consClass = ChunkedConsCell.prototype;
  const foldApply = Reflect.apply, foldKeys = Reflect.ownKeys;
  const foldDesc = Object.getOwnPropertyDescriptor, foldProto = Object.getPrototypeOf;
  const foldOwn = Object.hasOwn, foldMin = Math.min, foldSafe = Number.isSafeInteger;
  const foldRange = IntegerRangeCell.prototype, foldFunction = Function.prototype;
  const foldObject = Object.prototype, foldGlobal = globalThis;
  const foldOps = {inc, dec, identity, add, subtract, multiply, divide, mod,
    less, lessEqual, greater, greaterEqual, assoc,
    isNumber, isInteger, isZero, isNegative, isPositive, isEven, isOdd};
  const foldBuiltins = [
    [foldGlobal, "Math", Math], [foldGlobal, "Number", Number],
    [foldGlobal, "Object", Object], [foldGlobal, "Array", Array],
    [Object, "getPrototypeOf", foldProto], [Object, "hasOwn", foldOwn],
    [Array, "isArray", Array.isArray], [Number, "isFinite", Number.isFinite],
    [Math, "floor", Math.floor], [IntegerRangeCell, "prototype", foldRange],
    [LazySeqCell, "prototype", LazySeqCell.prototype], [ArrayChunkCell, "prototype", chunkClass],
    [ChunkedConsCell, "prototype", consClass],
    [foldGlobal, "parseInt", parseInt], [foldGlobal, "parseFloat", parseFloat],
    [foldGlobal, "isNaN", isNaN], [Math, "min", foldMin], [Math, "ceil", Math.ceil],
    [Number, "isSafeInteger", foldSafe],
  ];
  // A descriptor check must not call a replacement getter, even when a
  // different guard would subsequently reject the pipeline.
  function foldData(obj, key, value) {
    const d = foldDesc(obj, key);
    return d !== undefined && foldOwn(d, "value") && d.value === value;
  }
  const foldClasses = [];
  for (const proto of [foldObject, foldFunction, Array.prototype, Map.prototype,
    WeakMap.prototype, WeakSet.prototype, sequencePrototype, foldRange,
    LazySeqCell.prototype, chunkClass, consClass, Object.getPrototypeOf(emptyList),
    Number.prototype, mapPrototype, ArrayMapCell.prototype, HashMapCell.prototype]) {
    const keys = foldKeys(proto), fields = [];
    for (const k of keys) {
      // Only these methods of host collections participate in lazy seq
      // construction. Don't reflect on unrelated or optional host APIs.
      const host = proto === Array.prototype || proto === Map.prototype ||
        proto === WeakMap.prototype || proto === WeakSet.prototype || proto === Number.prototype;
      fields.push(!host || k === "constructor" || k === "push" || k === "slice" ||
        k === "find" || k === "has" || k === "get" ||
        k === "set" || k === "add" || k === "size" ? foldDesc(proto, k) : null);
    }
    foldClasses.push([proto, foldProto(proto), keys, fields]);
  }
  function foldReady() {
    if (!slotFirst.on || !fieldComparisons.on) return false;
    for (let i = 0; i < foldBuiltins.length; ++i) {
      const e = foldBuiltins[i];
      if (!foldData(e[0], e[1], e[2])) return false;
    }
    for (let i = 0; i < foldClasses.length; ++i) {
      const entry = foldClasses[i], proto = entry[0], keys = entry[2];
      const now = foldKeys(proto);
      if (foldProto(proto) !== entry[1] || now.length !== keys.length) return false;
      for (let j = 0; j < keys.length; ++j) {
        if (now[j] !== keys[j]) return false;
        const a = entry[3][j];
        if (a === null) continue;
        const b = foldDesc(proto, keys[j]);
        if (b === undefined || a.writable !== b.writable || a.value !== b.value ||
            a.get !== b.get || a.set !== b.set) return false;
        if (typeof a.value === "function" && foldOwn(a.value, "call")) return false;
      }
    }
    return nativeMethods.size === 0;
  }

  const foldFns = new WeakMap(), foldSet = WeakMap.prototype.set, foldGet = WeakMap.prototype.get;
  const foldArity = "cljs$core$IFn$_invoke$arity$2";
  // Record the exact function object, never an attribute inherited by a
  // wrapper or copied by with-meta. The compiler only registers closed,
  // synchronous functions of numeric parameters and literal numbers.
  function compiledNumeric(fn, arity, deps) {
    foldApply(foldSet, foldFns, [fn, [arity, deps, null]]);
    return fn;
  }
  for (const f of [inc, dec, identity]) compiledNumeric(f, 1, []);
  for (const f of [isNumber, isInteger, isZero, isNegative, isPositive, isEven, isOdd]) {
    // Predicates produce booleans. They can only be used by filter.
    compiledNumeric(f, 0, []);
  }
  for (const f of [add, subtract, multiply, divide]) {
    foldApply(foldSet, foldFns, [f, [2, [], fixedFn2(f)]]);
  }
  function foldCallable(f) {
    return foldProto(f) === foldFunction && !foldOwn(f, "call");
  }
  function foldPure(f, arity, predicate) {
    if (typeof f !== "function") return false;
    const proof = foldApply(foldGet, foldFns, [f]);
    if (!proof || !foldCallable(f)) return false;
    if (proof[0] !== arity && !(proof[0] === 0 && predicate)) return false;
    if (arity === 2 && (proof[2] ? !foldData(f, foldArity, proof[2]) : foldOwn(f, foldArity))) return false;
    return foldDefinitions(proof[1]);
  }
  function foldDefinitions(deps) {
    for (let i = 0; i < deps.length; ++i) {
      const name = deps[i], op = foldOps[name];
      if (!foldData(core, name, op) || !foldCallable(op)) return false;
    }
    return true;
  }

  // Snapshot the receiver and its .call in the original left-to-right
  // evaluation order, then invoke each call once from the inside out.
  function compiledCall(f) { return {f, call: f.call}; }
  function foldGeneric(target, stages, source) {
    for (let i = stages.length - 1; i >= 0; --i) {
      const op = stages[i][0];
      source = foldApply(op.call, op.f, [null, stages[i][1], source]);
    }
    const op = target[0];
    return foldApply(op.call, op.f, target.length === 2
      ? [null, target[1], source] : [null, target[1], target[2], source]);
  }
  function compiledRange(span) {
    const make = span[0];
    const value = foldApply(make.call, make.f, span.length === 2 ? [null, span[1]]
      : span.length === 3 ? [null, span[1], span[2]] : [null, span[1], span[2], span[3]]);
    let plain = make.f === range && make.call === fnCall;
    for (let i = 1; i < span.length; i++) if (!foldSafe(span[i])) plain = false;
    return {value, plain};
  }
  function foldInterval(source) {
    return foldProto(source) === foldRange && foldSafe(source.count$LKEY) &&
      foldSafe(source.first$LKEY) && foldSafe(source.end$LKEY) && foldSafe(source.step$LKEY) &&
      foldSafe(source.end$LKEY - source.first$LKEY);
  }
  function compiledFold(target, stages, span) {
    const input = compiledRange(span), source = input.value;
    const rf = target[1];
    if (!input.plain || target[0].f !== reduce ||
        target[0].call !== fnCall || (target.length === 3 && typeof target[2] !== "number") ||
        !foldReady() || !foldPure(rf, 2, false) || !foldInterval(source)) {
      return foldGeneric(target, stages, source);
    }
    for (let i = 0; i < stages.length; ++i) {
      const op = stages[i][0];
      if (op.call !== fnCall || (op.f !== mapSeq && op.f !== filter) ||
          !foldPure(stages[i][1], 1, op.f === filter)) return foldGeneric(target, stages, source);
    }
    return foldRangeSteps(rf, stages, target[2], target.length === 3,
      source.count$LKEY, source.first$LKEY, source.step$LKEY);
  }
  // Keep the loop separate from its guards. A host can implement these
  // steps directly for the original numeric operations, after all the
  // argument expressions and the observable range call have run.
  function foldRangeSteps(rf, stages, init, have, n, value, stride) {
    let step;
    // Complete each 32-element chunk of a stage before starting the next
    // stage. Empty filtered chunks never reach the reducing function.
    while (n > 0) {
      const size = foldMin(n, 32);
      let items = null;
      for (let j = stages.length - 1; j >= 0; --j) {
        const stage = stages[j], mapped = stage[0].f === mapSeq, fn = stage[1];
        const buf = [];
        if (items === null) {
          if (mapped) {
            for (let i = 0; i < size; ++i) buf.push(fn.call(null, value + i * stride));
          } else {
            for (let i = 0; i < size; ++i) {
              const x = value + i * stride;
              if (truth(fn.call(null, x))) buf.push(x);
            }
          }
        } else if (mapped) {
          for (let i = 0; i < items.length; ++i) buf.push(fn.call(null, items[i]));
        } else {
          for (let i = 0; i < items.length; ++i) {
            const x = items[i];
            if (truth(fn.call(null, x))) buf.push(x);
          }
        }
        items = buf;
        if (items.length === 0) break;
      }
      let at = 0;
      if (!have && items.length !== 0) { init = items[0]; have = true; at = 1; }
      if (at < items.length) {
        if (step === undefined) step = fixedFn2(rf);
        if (step) {
          for (let i = at; i < items.length; ++i) init = step(init, items[i]);
        } else {
          for (let i = at; i < items.length; ++i) init = rf.call(null, init, items[i]);
        }
      }
      value += size * stride;
      n -= size;
    }
    return have ? init : call0(rf);
  }
