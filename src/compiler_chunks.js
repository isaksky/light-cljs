  // BBP can fold the interior of a numeric chunk when it recognizes the
  // exact two-argument reducer and both protocol implementations. A miss
  // resumes the regular seqReduceFrom walk with its original current cell.
  function bbpReduceChunk() { return undefined; }
  function seqReduceFrom(current, rf, init) {
    const step = fixedFn2(rf);
    for (; current != null; current = next(current)) {
      init = step ? step(init, first(current)) : rf.call(null, init, first(current));
      if (isReduced(init)) return reducedValue(init);
      if (step && typeof init === "number" && slotFirst.on && fieldComparisons.on) {
        const result = bbpReduceChunk(current, step, init);
        if (result !== undefined) {
          init = result;
          // Advance from the final cell through the actual next function,
          // including any user-defined behavior on the remainder.
          const chunk = current.chunk$LKEY, end = chunk.end$LKEY;
          current = new ChunkedConsCell(new ArrayChunkCell(chunk.arr$LKEY,
            end - 1, end, chunk.first$LKEY, null), current.more$LKEY, null);
        }
      }
    }
    return init;
  }
