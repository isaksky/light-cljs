  // Compiler sessions load the complete protocol table, including its
  // extension hooks. Read an ordinary array chunk directly only while its
  // indexed, count and drop methods are still the installed defaults.
  const chunkClass = ArrayChunkCell.prototype;
  const consClass = ChunkedConsCell.prototype;
  const initialFirst = consClass.cljs$core$ISeq$_first$arity$1$LKEY;
  const initialNext = consClass.cljs$core$INext$_next$arity$1$LKEY;
  const initialRest = consClass.cljs$core$ISeq$_rest$arity$1$LKEY;
  const ordinaryStore = chunkStore;
  const ordinaryItem = chunkItem;
  function unextendedChunk(c) {
    return slotFirst.on && fieldComparisons.on && stamped(c)
      && Object.getPrototypeOf(c) === chunkClass && c.cljs$lang$kind$$LKEY === 18
      && c.cljs$core$IIndexed$_nth$arity$2$LKEY === arrayChunkNth2Slot
      && c.cljs$core$ICounted$_count$arity$1$LKEY === arrayChunkCountSlot
      && c.cljs$core$IChunk$_drop_first$arity$1$LKEY === arrayChunkDropFirstSlot;
  }
  chunkStore = function (chunk) {
    return unextendedChunk(chunk) ? chunk : ordinaryStore(chunk);
  };
  chunkItem = function (chunk, store, i) {
    // The callback for item i-1 could have replaced -nth.
    if (store !== undefined && (!slotFirst.on || !fieldComparisons.on ||
      store.cljs$core$IIndexed$_nth$arity$2$LKEY !== arrayChunkNth2Slot)) store = undefined;
    return ordinaryItem(chunk, store, i);
  };

  function unextendedCons() {
    return slotFirst.on && fieldComparisons.on
      && consClass.cljs$core$ISeq$_first$arity$1$LKEY === initialFirst
      && consClass.cljs$core$INext$_next$arity$1$LKEY === initialNext
      && consClass.cljs$core$ISeq$_rest$arity$1$LKEY === initialRest
      && consClass.cljs$core$ISeqable$_seq$arity$1$LKEY === selfSeqSlot
      && chunkClass.cljs$core$IIndexed$_nth$arity$2$LKEY === arrayChunkNth2Slot
      && chunkClass.cljs$core$ICounted$_count$arity$1$LKEY === arrayChunkCountSlot
      && chunkClass.cljs$core$IChunk$_drop_first$arity$1$LKEY === arrayChunkDropFirstSlot;
  }
  // The first step always runs first(current) before inspecting the tail.
  // Once the reducer returns, subsequent cells and chunks are fresh,
  // otherwise unobservable views of the same array. Recheck dispatch after
  // each call. If a callback extended a protocol, recreate the exact cell
  // at its offset so the very next call to next sees the new method.
  seqReduceFrom = function (current, rf, init) {
    const step = fixedFn2(rf);
    while (current != null) {
      init = step ? step(init, first(current)) : rf.call(null, init, first(current));
      if (isReduced(init)) return reducedValue(init);
      if (slotFirst.on && fieldComparisons.on && stamped(current)
        && Object.getPrototypeOf(current) === consClass && current.cljs$lang$kind$$LKEY === 17
        && current.cljs$core$INext$_next$arity$1$LKEY === initialNext
        && current.cljs$core$ISeq$_rest$arity$1$LKEY === initialRest && unextendedCons()) {
        const chunk = current.chunk$LKEY;
        if (unextendedChunk(chunk) && chunk.step$LKEY === null && Array.isArray(chunk.arr$LKEY)
          && Number.isSafeInteger(chunk.off$LKEY) && Number.isSafeInteger(chunk.end$LKEY)
          && chunk.off$LKEY >= 0 && chunk.end$LKEY > chunk.off$LKEY + 1) {
          const items = chunk.arr$LKEY, end = chunk.end$LKEY, more = current.more$LKEY;
          const value = chunk.first$LKEY;
          let i = chunk.off$LKEY + 1;
          for (; i < end; i++) {
            init = step ? step(init, items[i]) : rf.call(null, init, items[i]);
            if (isReduced(init)) return reducedValue(init);
            if (!unextendedCons()) break;
          }
          if (i < end) current = next(new ChunkedConsCell(new ArrayChunkCell(items, i, end, value, null), more, null));
          else current = seq(more ?? emptyList);
          continue;
        }
      }
      current = next(current);
    }
    return init;
  };

  // A branded chunked sequence without a keyed method uses its native
  // protocol implementation. Preserve user-supplied methods and demand.
  const plainChunkFirst = chunkFirst, plainChunkRest = chunkRest;
  chunkFirst = function (value) {
    if (slotFirst.on && fieldComparisons.on && stamped(value)
      && !("cljs$core$IChunkedSeq$_chunked_first$arity$1$LKEY" in value)
      && !nativeMethods.size && !("object" in chunkedFirstProtocol) && !("_" in chunkedFirstProtocol)
      && chunkedSeqValue(value)) return ownedChunkFirst(value);
    return plainChunkFirst(value);
  };
  chunkRest = function (value) {
    if (slotFirst.on && fieldComparisons.on && stamped(value)
      && !("cljs$core$IChunkedSeq$_chunked_rest$arity$1$LKEY" in value)
      && !nativeMethods.size && !("object" in chunkedRestProtocol) && !("_" in chunkedRestProtocol)
      && chunkedSeqValue(value)) return ownedChunkRest(value);
    return plainChunkRest(value);
  };
