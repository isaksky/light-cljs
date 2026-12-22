  // Private boot data for BBP. These are the actual lexical functions and
  // tables used by this instance of the compiler runtime. An evaluated unit
  // with a homonymous function or replacement method gets no special treatment.
  // Remember the two record lookup templates. The three-argument closure
  // captures its own record type, the two-argument one the delegate slot.
  const exampleType = function () {};
  const recordSlots = recordMethods(exampleType, false).filter(row => row[0] === "ILookup/-lookup");
  const witness = {};
  stamp(witness);
  // A miss leaves the canonical bridge in charge, including the complete
  // conversion-limit, metadata, getter and cycle checks.
  function bbpNamedLeaf(value) { return undefined; }
  function bbpEncode() { return undefined; }
  const bbpIntrinsics = {
    bbpNamedLeaf, bbpEncode, entryPrototype: ArrayMapEntry.prototype, ifnValues, equivKey: methodKeys[18],
    stamp, stamped, witness, stampBrand, add: stampBrand.add, has: stampBrand.has,
    parent: Object.getPrototypeOf(stampBrand), instancePrototype: stampBrand.prototype,
    get, noBranch, slotFirst, operationPaths, getPath, methodNames: null,
    seq, first, rest, next, emptyList, protocolHooks,
    seqKey: methodKeys[52], firstKey: methodKeys[48], restKey: methodKeys[50], nextKey: methodKeys[40],
    selfSeqSlot, cellSeqSlot, emptySeqSlot, viewSeqSlot,
    cellFirstSlot, emptyFirstSlot, viewFirstSlot,
    listRestSlot, cellRestSlot, emptyRestSlot, listNextSlot, emptyNextSlot,
    lookupKey: methodKeys[30], exampleType, record2: recordSlots[0][2], record3: recordSlots[1][2],
    arrayMap2: PersistentArrayMapValue.prototype.cljs$core$ILookup$_lookup$arity$2$LKEY,
    arrayMap3: PersistentArrayMapValue.prototype.cljs$core$ILookup$_lookup$arity$3$LKEY,
    keyword, internedKeywords, keywordOf, symbolOf, vectorStore, holdsVector,
    mapOf, cellOf, isCell, runtimeKind, ownedKind, kindIn, slotWrites,
    extendedMethod, builtin, keyMethod, keywordEquiv, arrayIndex,
    extended: demandGate,
    owned: Array.from({length: 128}, (_, kind) => ownedKind(kind))
  };
  globalThis.__lightSessionHost.intrinsics = bbpIntrinsics;
