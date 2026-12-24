  // An edit is private to one loop, starting at a fresh empty array map.
  // The emitter proves that no prior version can be observed. Every key
  // and value is numeric, and no user code runs between the checks below
  // and the last update. The first nine keys go through normal promotion.
  // Array.prototype.slice consults the species accessor when copying
  // trie nodes. An edited map must not bypass a custom array constructor.
  const editArray = Array, editSpecies = Symbol.species;
  const editSpeciesDescriptor = foldDesc(editArray, editSpecies);
  function defaultArraySpecies() {
    const d = foldDesc(editArray, editSpecies);
    return editSpeciesDescriptor === undefined ? d === undefined :
      d !== undefined && foldOwn(d, "get") && d.get === editSpeciesDescriptor.get &&
      d.set === editSpeciesDescriptor.set;
  }
  const editArrayMap = ArrayMapCell.prototype;
  const editHashMap = HashMapCell.prototype;
  function canEditMap() {
    return foldReady() && defaultArraySpecies() && ArrayMapCell.prototype === editArrayMap &&
      HashMapCell.prototype === editHashMap && plainArrayMap(editArrayMap) && hashMapPlainCell();
  }
  // In this interval the ordinary primitive hash is exactly the signed
  // 32-bit key. No two unequal keys can need a collision node.
  function directHashKey(k) { return k === (k | 0) && k > -2147483647 && k < 2147483647; }

  function editIntegerMap(m, key, value) {
    if (m.cnt$LKEY < 9) return assoc(m, key, value);
    // Keep the normal persistent layout, including bitmap capacities,
    // sparse holes, the original representative of -0 and expansion to
    // an array node on the seventeenth distinct branch. A tenth assoc
    // invalidates the promoted map's literal index just as hashMapAssoc does.
    if (m.lit$LKEY !== null) m.lit$LKEY = null;
    const h = key | 0, entry = {key, value, hash: h};
    let node = m.root$LKEY, shift = 0;
    for (;;) {
      const index = (h >>> shift) & 31, slots = node.slots, old = slots[index];
      node.edit = null;
      if (old === undefined) {
        if (node.kind === "array") {
          slots[index] = editLeaf(entry, shift + 5);
        } else if (node.count < 16) {
          slots[index] = entry;
          node.capacity = node.count + 1;
        } else {
          slots[index] = entry;
          for (let i = 0; i < slots.length; ++i) {
            const item = slots[i];
            if (item && !item.kind) slots[i] = editLeaf(item, shift + 5);
          }
          node.kind = "array";
          node.capacity = 0;
        }
        node.count++;
        m.cnt$LKEY++;
        return m;
      }
      shift += 5;
      if (old.kind) {
        node = old;
      } else if (old.key === key) {
        old.value = value;
        return m;
      } else {
        node = slots[index] = editLeaf(old, shift);
      }
    }
  }
  function editLeaf(entry, shift) {
    const a = [];
    a[(entry.hash >>> shift) & 31] = entry;
    return bitmapNode(a, null, 1, 1);
  }
  function compiledMapStep(initial, inputs, deps) {
    if (!canEditMap() || !foldDefinitions(deps) || foldProto(initial) !== editArrayMap ||
        !foldData(initial, "cnt$LKEY", 0)) return null;
    for (let i = 0; i < inputs.length; ++i) if (typeof inputs[i] !== "number") return null;
    // Once an update needs the full hash/equality path, all subsequent
    // updates use it too. Never edit a path shared with a persistent copy.
    let owned = true;
    return function (m, key, item) {
      if (owned && directHashKey(key)) return editIntegerMap(m, key, item);
      owned = false;
      return assoc(m, key, item);
    };
  }

  // As for compiledFold, both range calls have already happened, in order.
  // A custom producer or dispatcher receives its actual argument objects.
  function compiledZipmap(op, keys, values) {
    const a = keys.value, b = values.value;
    if (op.f !== zipmap || op.call !== fnCall || !keys.plain || !values.plain ||
        !canEditMap() || !foldInterval(a) || !foldInterval(b)) {
      return foldApply(op.call, op.f, [null, a, b]);
    }
    const n = foldMin(a.count$LKEY, b.count$LKEY);
    let key = a.first$LKEY, item = b.first$LKEY;
    const dx = a.step$LKEY, dy = b.step$LKEY;
    if (!directHashKey(key) || !directHashKey(key + (n - 1) * dx)) return zipmap(a, b);
    // With an odd key step, the low five bits cycle through all 32
    // branches. Each child sees the same progression at its next five
    // bits. Build the trie by branches without repeatedly walking the
    // path from the root. Smaller maps retain the exact promotion layout.
    if (n > 16 && (dx & 1)) {
      return new HashMapCell(n, intervalNode(key, item, dx, dy, n, 0), null, null);
    }
    let m = new ArrayMapCell(0, []);
    for (let i = 0; i < n; i++) {
      m = editIntegerMap(m, key, item);
      key += dx;
      item += dy;
    }
    return m;
  }
  function intervalNode(key, value, dx, dy, n, shift) {
    const slots = [];
    if (n <= 16) {
      for (let i = 0; i < n; i++) {
        slots[(key >>> shift) & 31] = {key, value, hash: key | 0};
        key += dx;
        value += dy;
      }
      return bitmapNode(slots, null, n, n);
    }
    const count = foldMin(n, 32), width = Math.floor(n / 32), extra = n % 32;
    for (let i = 0; i < count; i++) {
      slots[(key >>> shift) & 31] =
        intervalNode(key, value, dx * 32, dy * 32, width + (i < extra ? 1 : 0), shift + 5);
      key += dx;
      value += dy;
    }
    return {kind: "array", slots, edit: null, capacity: 0, count};
  }
