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
  function bbpSameItems() { return false; }
  function bbpNotStructural() { return false; }
  function bbpDecode() { return false; }
  function bbpEnvironmentSnapshots() { return undefined; }
  function bbpVisitTrie() { return false; }
  function bbpBuildTrie() { return undefined; }
  function bbpEncode() { return undefined; }
  function bbpEncodePairs() { return undefined; }
  function bbpReadyRoot() { return undefined; }
  function bbpDemanded() { return false; }
  // Only compiler-supplied reader rows reach this closure. Near the
  // interpreter stack limit it must still create fresh own array entries
  // without consulting user-installed methods or inherited setters.
  const defineReaderPart = Object.defineProperty;
  function bbpReaderCopy(x) {
    if (typeof x === "string") return x;
    const copy = [];
    for (let i = 0; i < x.length; ++i) {
      defineReaderPart(copy, i, {__proto__: null, value: bbpReaderCopy(x[i]), writable: true, enumerable: true, configurable: true});
    }
    return copy;
  }
  const bbpIntrinsics = {
    bbpReaderCopy, bbpReadyRoot, bbpDemanded, typeNames, registry: null, demandHost: null, rootProxy: null,
    vectorReduce, vectorPushTail, editIntegerMap, hash, foldRangeSteps,
    mapSeq, filter, inc, dec, identity, isOdd, isEven, isZero, isPositive, isNegative,
    isInteger, isNumber,
    trieEntry: {key: 0, value: 0, hash: 0},
    bbpReduceChunk, chunkItem, chunkClass, consClass, fieldComparisons,
    ArrayChunkCell, ChunkedConsCell, arrayChunkCountSlot, arrayChunkNth2Slot, arrayChunkDropFirstSlot,
    chunkFirstMethod: consClass.cljs$core$ISeq$_first$arity$1$LKEY,
    chunkRestMethod: consClass.cljs$core$ISeq$_rest$arity$1$LKEY,
    chunkNextMethod: consClass.cljs$core$INext$_next$arity$1$LKEY,
    sumStep: fixedFn2(add), differenceStep: fixedFn2(subtract),
    productStep: fixedFn2(multiply), quotientStep: fixedFn2(divide),
    ListCell, EmptyListCell, SymbolCell, VectorCell, vectorConj, conj, conj2, vectorAppend: kindHooks.vecConj, generatedNames,
    bbpEncode, bbpEncodePairs, bbpDecode, bbpEnvironmentSnapshots, bbpVisitTrie, bbpBuildTrie,
    putHashEntry: kindHooks.putHashEntry, entryPrototype: ArrayMapEntry.prototype, ifnValues, equivKey: methodKeys[18],
    stamp, stamped, witness, stampBrand, add: stampBrand.add, has: stampBrand.has,
    parent: Object.getPrototypeOf(stampBrand), instancePrototype: stampBrand.prototype,
    get, noBranch, slotFirst, operationPaths, getPath, methodNames: null,
    vectorCall: vectorPrototype.call, mapCall: mapPrototype.call,
    vectorFromArray, lookup, maps, sets, mapsHas: maps.has, setsGet: sets.get,
    arrayMapLookup, hashMapLookup,
    seq, first, rest, next, emptyList, protocolHooks,
    LazySeqCell, lazySequence, ConsCell, cons, list, str, seqProtocol: methodKeys[49],
    seqKey: methodKeys[52], firstKey: methodKeys[48], restKey: methodKeys[50], nextKey: methodKeys[40],
    selfSeqSlot, cellSeqSlot, emptySeqSlot, viewSeqSlot,
    cellFirstSlot, emptyFirstSlot, viewFirstSlot,
    listRestSlot, cellRestSlot, emptyRestSlot, listNextSlot, emptyNextSlot,
    lookupKey: methodKeys[30], exampleType, record2: recordSlots[0][2], record3: recordSlots[1][2],
    arrayMap2: PersistentArrayMapValue.prototype.cljs$core$ILookup$_lookup$arity$2$LKEY,
    arrayMap3: PersistentArrayMapValue.prototype.cljs$core$ILookup$_lookup$arity$3$LKEY,
    Atom, atom, deref, derefProtocol, swap, Loadable, kindHooks, isLoadable: kindHooks.isLoadable,
    // Enter only after validating the atom, .call and spread in Goose.
    // The callback may change validation or watches before resetAtom.
    swap0: (v, fn) => resetAtom(v, fn.call(null, v.state), false),
    swap1: (v, fn, x) => resetAtom(v, fn.call(null, v.state, x), false),
    swap2: (v, fn, x, y) => resetAtom(v, fn.call(null, v.state, x, y), false),
    equalPair, equalPairPath,
    HashMapCell, hashMapBrand,
    hashBrandParent: Object.getPrototypeOf(hashMapBrand), hashBrandProto: hashMapBrand.prototype,
    hashBrandExample: new hashMapBrand({}), hashMapExample: new HashMapCell(0, null, null, null),
    atomClass: Atom.prototype, ArrayMapCell, arrayMapClass: ArrayMapCell.prototype,
    emptyArrayMap: new ArrayMapCell(0, []), derefKey: methodKeys[12],
    atomDeref: Atom.prototype.cljs$core$IDeref$_deref$arity$1$LKEY,
    bbpNotStructural, vars, varHas: vars.has, uuids, uuidHas: uuids.has, queues, setsHas: sets.has,
    comparedSeq: kindHooks.comparedSeq, equivNamed: kindHooks.equivNamed,
    bbpSameItems, count, classEquiv, equivSequential: kindHooks.equivSequential,
    sequentialTest: methodKeys[53], countedTest: methodKeys[11],
    vectorCountMethod: PersistentVectorValue.prototype.cljs$core$ICounted$_count$arity$1$LKEY,
    arrayCountMethod: PersistentArrayMapValue.prototype.cljs$core$ICounted$_count$arity$1$LKEY,
    mapCountMethod: PersistentHashMapValue.prototype.cljs$core$ICounted$_count$arity$1$LKEY,
    hashSequential: kindHooks.hashSequential, hashOrderedColl, hashPath, hashableValue, hashKey: methodKeys[22], hashTest: methodKeys[23],
    mapHash, namedHash, vectorHash, setHash, IndexedSeqValue,
    vectorSeq: PersistentVectorValue.prototype.cljs$core$ISeqable$_seq$arity$1$LKEY,
    viewNext: IndexedSeqValue.prototype.cljs$core$INext$_next$arity$1$LKEY,
    viewRest: IndexedSeqValue.prototype.cljs$core$ISeq$_rest$arity$1$LKEY,
    hashChars, hashNamed, hashInt, mixCollectionHash, hashNodeFind,
    hashNodeAssoc, bitmapExample: bitmapNode([], null, 0, 0),
    resetAtom, vectorNth, metaSlot, metaOf, preservedMeta, metaKey: methodKeys[35],
    metaExtension: hostExt.imeta, meta, lazyRealized, lazyStep,
    implementsHook: protocolHooks.implements, satisfiesHook: protocolHooks.satisfies, protocolSentinel,
    IndexedSeqCell, indexedClass: IndexedSeqCell.prototype,
    isEntryCell, keyProtocol, valProtocol,
    equal, isCounted, isSequential, isSeq, isMap, isSet, isVector, isList, isColl, isMapEntry, isChunkedSeq,
    mapTest: methodKeys[33], setTest: methodKeys[55], vectorTest: methodKeys[61], listTest: methodKeys[29],
    collTest: methodKeys[8], entryTest: methodKeys[32], chunkedTest: methodKeys[5],
    dropValue, countedValue, mapEntryValue, namedValue, multiFns, multiHas: multiFns.has,
    write, nth, nthPath, countPath, conjPath, nthKey: methodKeys[25],
    entryNthSlot, entryNth3: MapEntryType.prototype.cljs$core$IIndexed$_nth$arity$3$LKEY,
    vectorNth2: PersistentVectorValue.prototype.cljs$core$IIndexed$_nth$arity$2$LKEY,
    vectorNth3: PersistentVectorValue.prototype.cljs$core$IIndexed$_nth$arity$3$LKEY,
    call1, call2, fixedFn1, fixedFn2, fnCall, isReduced, reduceWalk, seqReduce, bbpReducePath,
    countKey: methodKeys[10], conjKey: methodKeys[7],
    nativeMethods, externalMethod,
    viewOf, isView, lazyOf, isLazy, chunkedConsOf, isChunkedCons, chunkOf,
    isMapTransient, transientSetOf, isTransientCell, isTransient, isAtomCell,
    queueHas: queues.has, recordTypeOf, isTypeValue,
    keyword, internedKeywords, keywordOf, symbolOf, vectorStore, holdsVector,
    mapOf, cellOf, isCell, runtimeKind, ownedKind, kindIn, slotWrites,
    extendedMethod, builtin, keyMethod, keywordEquiv, symbolEquiv, arrayIndex,
    extended: demandGate,
    owned: Array.from({length: 128}, (_, kind) => ownedKind(kind))
  };
  globalThis.__lightSessionHost.intrinsics = bbpIntrinsics;
