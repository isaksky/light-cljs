// Persistent B+ tree experiment. A branch stores the maximum of each child.
// Only leaves hold entries. Set leaves omit the values array.
export const WIDTH = 32;
const minimum = WIDTH / 2;

function leaf(keys, values) {
  return {keys, values, children: null};
}

function branch(children) {
  return {keys: children.map(highKey), values: null, children};
}

function highKey(node) {
  return node.keys[node.keys.length - 1];
}

function lowerBound(keys, key, compare) {
  let lo = 0, hi = keys.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (compare(key, keys[mid]) > 0) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

function part(node, from, to) {
  if (node.children) return branch(node.children.slice(from, to));
  return leaf(node.keys.slice(from, to), node.values && node.values.slice(from, to));
}

// Replace one child on the copied path. A split also inserts its right half.
function replace(node, i, child) {
  const children = node.children.slice(), keys = node.keys.slice();
  if (child.keys.length > WIDTH) {
    const right = part(child, minimum);
    child = part(child, 0, minimum);
    children.splice(i + 1, 0, right);
    keys.splice(i + 1, 0, highKey(right));
  }
  children[i] = child;
  keys[i] = highKey(child);
  return {keys, values: null, children};
}

function insert(node, key, value, compare, change) {
  const i = lowerBound(node.keys, key, compare);
  if (node.children) {
    const j = Math.min(i, node.keys.length - 1);
    const old = node.children[j], child = insert(old, key, value, compare, change);
    return child === old ? node : replace(node, j, child);
  }
  if (i < node.keys.length && compare(key, node.keys[i]) === 0) {
    if (!node.values || node.values[i] === value) return node;
    const values = node.values.slice();
    values[i] = value;
    return leaf(node.keys, values);
  }
  change.added = true;
  const keys = node.keys.slice(), values = node.values && node.values.slice();
  keys.splice(i, 0, key);
  if (values) values.splice(i, 0, value);
  return leaf(keys, values);
}

function remove(node, key, compare) {
  const i = lowerBound(node.keys, key, compare);
  if (i === node.keys.length) return node;
  if (!node.children) {
    if (compare(key, node.keys[i]) !== 0) return node;
    const keys = node.keys.slice(), values = node.values && node.values.slice();
    keys.splice(i, 1);
    if (values) values.splice(i, 1);
    return leaf(keys, values);
  }
  const old = node.children[i], child = remove(old, key, compare);
  if (child === old) return node;
  if (child.keys.length >= minimum) return replace(node, i, child);

  // Merge with a sibling, or redistribute if they cannot fit in one node.
  const children = node.children.slice(), j = Math.max(0, i - 1);
  children[i] = child;
  const left = children[j], right = children[j + 1];
  const both = left.children
    ? branch(left.children.concat(right.children))
    : leaf(left.keys.concat(right.keys), left.values && left.values.concat(right.values));
  if (both.keys.length <= WIDTH) children.splice(j, 2, both);
  else {
    const mid = both.keys.length >>> 1;
    children[j] = part(both, 0, mid);
    children[j + 1] = part(both, mid);
  }
  return branch(children);
}

// Group evenly so the last non-root page is also at least half full.
function groups(n, make) {
  const count = Math.ceil(n / WIDTH), nodes = [];
  for (let i = 0; i < count; i++) {
    nodes.push(make(Math.floor(i * n / count), Math.floor((i + 1) * n / count)));
  }
  return nodes;
}

export class Tree {
  constructor(compare, set = false, root = leaf([], set ? null : []), size = 0) {
    this.compare = compare;
    this.set = set;
    this.root = root;
    this.size = size;
  }

  // Flat, sorted, unique key/value pairs (nil values for sets).
  static pack(compare, set, pairs) {
    const size = pairs.length / 2;
    if (!size) return new Tree(compare, set);
    let level = groups(size, (lo, hi) => {
      const keys = [], values = set ? null : [];
      for (let i = lo; i < hi; i++) {
        keys.push(pairs[2 * i]);
        if (values) values.push(pairs[2 * i + 1]);
      }
      return leaf(keys, values);
    });
    while (level.length > 1) level = groups(level.length, (lo, hi) => branch(level.slice(lo, hi)));
    return new Tree(compare, set, level[0], size);
  }

  // Same input as the runtime constructors. Stable sort keeps the first
  // representative of each comparator class and its last associated value.
  static build(compare, set, input) {
    const order = [], pairs = [];
    for (let i = 0; i < input.length; i += set ? 1 : 2) order.push(i);
    order.sort((a, b) => compare(input[a], input[b]));
    for (const i of order) {
      const value = set ? null : input[i + 1];
      if (pairs.length && compare(input[i], pairs[pairs.length - 2]) === 0) {
        pairs[pairs.length - 1] = value;
      } else pairs.push(input[i], value);
    }
    return Tree.pack(compare, set, pairs);
  }

  get(key, missing) {
    let node = this.root;
    for (;;) {
      const i = lowerBound(node.keys, key, this.compare);
      if (i === node.keys.length) return missing;
      if (!node.children) {
        if (this.compare(key, node.keys[i]) !== 0) return missing;
        return node.values ? node.values[i] : node.keys[i];
      }
      node = node.children[i];
    }
  }

  put(key, value) {
    const change = {added: false};
    let root = insert(this.root, key, value, this.compare, change);
    if (root === this.root) return this;
    if (root.keys.length > WIDTH) root = branch([part(root, 0, minimum), part(root, minimum)]);
    return new Tree(this.compare, this.set, root, this.size + Number(change.added));
  }

  delete(key) {
    let root = remove(this.root, key, this.compare);
    if (root === this.root) return this;
    if (root.children?.length === 1) root = root.children[0];
    return new Tree(this.compare, this.set, root, this.size - 1);
  }

  // Persistent forward cursor. A path frame records the next sibling to visit.
  seek(key) {
    let node = this.root, path = null;
    for (;;) {
      const i = lowerBound(node.keys, key, this.compare);
      if (i === node.keys.length) return null;
      if (!node.children) return new Cursor(node, i, path);
      path = {node, next: i + 1, path};
      node = node.children[i];
    }
  }
}

class Cursor {
  constructor(node, index, path) {
    this.node = node;
    this.index = index;
    this.path = path;
  }

  next() {
    if (this.index + 1 < this.node.keys.length) return new Cursor(this.node, this.index + 1, this.path);
    let path = this.path;
    while (path && path.next === path.node.children.length) path = path.path;
    if (!path) return null;
    let node = path.node.children[path.next];
    path = {node: path.node, next: path.next + 1, path: path.path};
    while (node.children) {
      path = {node, next: 1, path};
      node = node.children[0];
    }
    return new Cursor(node, 0, path);
  }
}
