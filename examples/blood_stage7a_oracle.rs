// Differential oracle for Stage 7A: bbp-tables, bbp-rt, bbp-host, and core bbp-vm leaves.
use bbp_host::bbp_rt;
use bbp_host::bbp_vm::{
    export_schema, integer, regexp_case, regexp_emoji, regexp_folds, regexp_properties,
    unicode_data, value,
};
use bbp_host::{IsolateArena, jit};
use std::io::{self, Write};
use std::time::Instant;

// Minimal FIPS 180-4 SHA-256 matching experiments/blood-cljs/src/sha256.blood.
struct Sha256 {
    s: [u32; 8],
    block: [u8; 64],
    filled: usize,
    length: u64,
}

const ROUND: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha256 {
    fn new() -> Self {
        Self {
            s: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            block: [0; 64],
            filled: 0,
            length: 0,
        }
    }

    fn compress(s: &mut [u32; 8], data: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                data[i * 4],
                data[i * 4 + 1],
                data[i * 4 + 2],
                data[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *s;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = g ^ (e & (f ^ g));
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(ROUND[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) | (c & (a | b));
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        s[0] = s[0].wrapping_add(a);
        s[1] = s[1].wrapping_add(b);
        s[2] = s[2].wrapping_add(c);
        s[3] = s[3].wrapping_add(d);
        s[4] = s[4].wrapping_add(e);
        s[5] = s[5].wrapping_add(f);
        s[6] = s[6].wrapping_add(g);
        s[7] = s[7].wrapping_add(h);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.length += data.len() as u64;
        if self.filled > 0 {
            let take = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            self.filled += take;
            data = &data[take..];
            if self.filled == 64 {
                Self::compress(&mut self.s, &self.block);
                self.filled = 0;
            }
        }
        while data.len() >= 64 {
            Self::compress(&mut self.s, &data[..64]);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.block[..data.len()].copy_from_slice(data);
            self.filled = data.len();
        }
    }

    fn finish_hex(mut self) -> String {
        let bits = self.length * 8;
        self.update(&[0x80]);
        if self.filled > 56 {
            let zeros = [0u8; 64];
            self.update(&zeros[..64 - self.filled]);
        }
        let zeros = [0u8; 64];
        self.update(&zeros[..56 - self.filled]);
        self.update(&bits.to_be_bytes());
        let mut out = String::with_capacity(64);
        for w in self.s {
            out.push_str(&format!("{w:08x}"));
        }
        out
    }
}

fn push_u32_hash(out: &mut String, label: &str, data: &[u32]) {
    let mut h = Sha256::new();
    let mut buf = Vec::with_capacity(data.len() * 4);
    for &x in data {
        buf.extend_from_slice(&x.to_le_bytes());
    }
    h.update(&buf);
    out.push_str(&format!("{label} len={} sha256={}\n", data.len(), h.finish_hex()));
}

fn push_u16_hash(out: &mut String, label: &str, data: &[u16]) {
    let mut h = Sha256::new();
    let mut buf = Vec::with_capacity(data.len() * 2);
    for &x in data {
        buf.extend_from_slice(&x.to_le_bytes());
    }
    h.update(&buf);
    out.push_str(&format!("{label} len={} sha256={}\n", data.len(), h.finish_hex()));
}

fn push_u8_hash(out: &mut String, label: &str, data: &[u8]) {
    let mut h = Sha256::new();
    h.update(data);
    out.push_str(&format!("{label} len={} sha256={}\n", data.len(), h.finish_hex()));
}

fn push_u64_hash(out: &mut String, label: &str, data: &[u64]) {
    let mut h = Sha256::new();
    let mut buf = Vec::with_capacity(data.len() * 8);
    for &x in data {
        buf.extend_from_slice(&x.to_le_bytes());
    }
    h.update(&buf);
    out.push_str(&format!("{label} len={} sha256={}\n", data.len(), h.finish_hex()));
}

fn property_aliases_eq(aliases: &[u8], key: &[u8]) -> bool {
    if aliases == key {
        return true;
    }
    aliases.split(|&b| b == b',').any(|part| part == key)
}

fn all_schema_constants_hash() -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut fnv = |v: i64| {
        let x = v as u64;
        for i in 0..8 {
            h = (h ^ ((x >> (i * 8)) & 0xff)).wrapping_mul(0x100000001b3);
        }
    };
    fnv(export_schema::opcode__Const);
    fnv(export_schema::opcode__Undefined);
    fnv(export_schema::opcode__GetLocal);
    fnv(export_schema::opcode__SetLocal);
    fnv(export_schema::opcode__Pop);
    fnv(export_schema::opcode__Dup);
    fnv(export_schema::opcode__Add);
    fnv(export_schema::opcode__Sub);
    fnv(export_schema::opcode__Mul);
    fnv(export_schema::opcode__Lt);
    fnv(export_schema::opcode__StrictEq);
    fnv(export_schema::opcode__Not);
    fnv(export_schema::opcode__Jump);
    fnv(export_schema::opcode__JumpIfFalse);
    fnv(export_schema::opcode__Return);
    fnv(export_schema::opcode__NewObject);
    fnv(export_schema::opcode__HostEffect);
    fnv(export_schema::opcode__NewVector);
    fnv(export_schema::opcode__NewMap);
    fnv(export_schema::opcode__Count);
    fnv(export_schema::opcode__Nth);
    fnv(export_schema::opcode__Get);
    fnv(export_schema::opcode__GetOr);
    fnv(export_schema::opcode__Assoc);
    fnv(export_schema::opcode__Dissoc);
    fnv(export_schema::opcode__Conj);
    fnv(export_schema::opcode__PopLast);
    fnv(export_schema::opcode__NewVectorBuilder);
    fnv(export_schema::opcode__NewMapBuilder);
    fnv(export_schema::opcode__BuilderConj);
    fnv(export_schema::opcode__BuilderAssoc);
    fnv(export_schema::opcode__Freeze);
    fnv(export_schema::opcode__Div);
    fnv(export_schema::opcode__Rem);
    fnv(export_schema::opcode__Neg);
    fnv(export_schema::opcode__ToNumber);
    fnv(export_schema::opcode__ToNumberPair);
    fnv(export_schema::opcode__Gt);
    fnv(export_schema::opcode__Le);
    fnv(export_schema::opcode__Ge);
    fnv(export_schema::opcode__LooseEq);
    fnv(export_schema::opcode__ThrowError);
    fnv(export_schema::opcode__Function);
    fnv(export_schema::opcode__Call);
    fnv(export_schema::opcode__CurrentFunction);
    fnv(export_schema::opcode__GetCapture);
    fnv(export_schema::opcode__NewCell);
    fnv(export_schema::opcode__CellInit);
    fnv(export_schema::opcode__CellGet);
    fnv(export_schema::opcode__CellSet);
    fnv(export_schema::opcode__AtomNew);
    fnv(export_schema::opcode__AtomLoad);
    fnv(export_schema::opcode__AtomCas);
    fnv(export_schema::opcode__Need);
    fnv(export_schema::opcode__Throw);
    fnv(export_schema::opcode__PushCatch);
    fnv(export_schema::opcode__PushFinally);
    fnv(export_schema::opcode__PopCatch);
    fnv(export_schema::opcode__PopFinally);
    fnv(export_schema::opcode__EndFinally);
    fnv(export_schema::opcode__Reduce);
    fnv(export_schema::opcode__NeedAll);
    fnv(export_schema::opcode__BitAnd);
    fnv(export_schema::opcode__BitOr);
    fnv(export_schema::opcode__BitXor);
    fnv(export_schema::opcode__Shl);
    fnv(export_schema::opcode__Sar);
    fnv(export_schema::opcode__UShr);
    fnv(export_schema::opcode__BitNot);
    fnv(export_schema::opcode__Pow);
    fnv(export_schema::opcode__CallFinally);
    fnv(export_schema::opcode__DropCompletion);
    fnv(export_schema::opcode__Plus);
    fnv(export_schema::opcode__CompareLt);
    fnv(export_schema::opcode__CompareGt);
    fnv(export_schema::opcode__CompareLe);
    fnv(export_schema::opcode__CompareGe);
    fnv(export_schema::opcode__Typeof);
    fnv(export_schema::opcode__GetField);
    fnv(export_schema::opcode__PutField);
    fnv(export_schema::opcode__DefineField);
    fnv(export_schema::opcode__GetBuiltinGlobal);
    fnv(export_schema::opcode__CallMethod);
    fnv(export_schema::opcode__NewObjectLiteral);
    fnv(export_schema::opcode__ToString);
    fnv(export_schema::opcode__GetThis);
    fnv(export_schema::opcode__NewArray);
    fnv(export_schema::opcode__AppendElement);
    fnv(export_schema::opcode__AppendHole);
    fnv(export_schema::opcode__GetElem);
    fnv(export_schema::opcode__PutElem);
    fnv(export_schema::opcode__Dup2);
    fnv(export_schema::opcode__ToPropertyKey);
    fnv(export_schema::opcode__Construct);
    fnv(export_schema::opcode__SetProto);
    fnv(export_schema::opcode__Instanceof);
    fnv(export_schema::opcode__Delete);
    fnv(export_schema::opcode__In);
    fnv(export_schema::opcode__ForInStart);
    fnv(export_schema::opcode__ForInNext);
    fnv(export_schema::opcode__NewArguments);
    fnv(export_schema::opcode__Method);
    fnv(export_schema::opcode__DefineGetter);
    fnv(export_schema::opcode__DefineSetter);
    fnv(export_schema::opcode__GetGlobalObject);
    fnv(export_schema::opcode__GetGlobal);
    fnv(export_schema::opcode__GetGlobalOrUndefined);
    fnv(export_schema::opcode__PutGlobal);
    fnv(export_schema::opcode__DeclareGlobalVar);
    fnv(export_schema::opcode__DeclareGlobalFunction);
    fnv(export_schema::opcode__TemplateObject);
    fnv(export_schema::opcode__ToNumeric);
    fnv(export_schema::opcode__Inc);
    fnv(export_schema::opcode__Dec);
    fnv(export_schema::opcode__RegExpLiteral);
    fnv(export_schema::opcode__GetIterator);
    fnv(export_schema::opcode__RequireObject);
    fnv(export_schema::opcode__PendingThrow);
    fnv(export_schema::opcode__CallSpread);
    fnv(export_schema::opcode__CallMethodSpread);
    fnv(export_schema::opcode__ConstructSpread);
    fnv(export_schema::opcode__CheckSpreadArguments);
    fnv(export_schema::opcode__GeneratorStart);
    fnv(export_schema::opcode__GeneratorYield);
    fnv(export_schema::opcode__GeneratorInitialYield);
    fnv(export_schema::opcode__GeneratorYieldStar);
    fnv(export_schema::opcode__RequireCoercible);
    fnv(export_schema::opcode__OwnKeys);
    fnv(export_schema::opcode__IsEnumerable);
    fnv(export_schema::opcode__DefineElem);
    fnv(export_schema::opcode__AsyncStart);
    fnv(export_schema::opcode__Await);
    fnv(export_schema::opcode__DefineGetterElem);
    fnv(export_schema::opcode__DefineSetterElem);
    fnv(export_schema::opcode__SetComputedName);
    fnv(export_schema::opcode__CheckDirectEval);
    fnv(export_schema::opcode__DeclareGlobalLet);
    fnv(export_schema::opcode__DeclareGlobalConst);
    fnv(export_schema::opcode__InitGlobalLexical);
    fnv(export_schema::opcode__CheckGlobalVar);
    fnv(export_schema::opcode__CheckGlobalFunction);
    fnv(export_schema::opcode__DeleteGlobal);
    fnv(export_schema::opcode__DeclareGlobalConstValue);
    fnv(export_schema::opcode__CheckGlobalLexicalConflict);
    fnv(export_schema::opcode__GetRawThis);
    fnv(export_schema::opcode__CheckSloppyThis);
    fnv(export_schema::opcode__DefineClassMethod);
    fnv(export_schema::opcode__DefineClassGetter);
    fnv(export_schema::opcode__DefineClassSetter);
    fnv(export_schema::opcode__PutGlobalStrict);
    fnv(export_schema::opcode__PutFieldStrict);
    fnv(export_schema::opcode__PutElemStrict);
    fnv(export_schema::opcode__DeleteStrict);
    fnv(export_schema::opcode__GetNewTarget);
    fnv(export_schema::opcode__CheckHeritage);
    fnv(export_schema::opcode__InitHeritage);
    fnv(export_schema::opcode__GetSuperConstructor);
    fnv(export_schema::opcode__ConstructSuper);
    fnv(export_schema::opcode__ConstructSuperSpread);
    fnv(export_schema::opcode__BindThis);
    fnv(export_schema::opcode__ResolveThis);
    fnv(export_schema::opcode__ForwardArguments);
    fnv(export_schema::opcode__GetSuperBase);
    fnv(export_schema::opcode__GetSuperElem);
    fnv(export_schema::opcode__PutSuperElem);
    fnv(export_schema::opcode__ToSuperKey);
    fnv(export_schema::opcode__Dup3);
    fnv(export_schema::opcode__PutSuperElemStrict);
    fnv(export_schema::opcode__UsingCheck);
    fnv(export_schema::opcode__PendingException);
    fnv(export_schema::opcode__SuppressedError);
    fnv(export_schema::opcode__PendingCancel);
    fnv(export_schema::opcode__UsingDispose);
    fnv(export_schema::opcode__IsCell);
    fnv(export_schema::opcode__IsObject);
    fnv(export_schema::opcode__ToObject);
    fnv(export_schema::opcode__UsingCheckAsync);
    fnv(export_schema::opcode__UsingDisposeAsync);
    fnv(export_schema::opcode__Rest);
    fnv(export_schema::opcode__CopyDataProperties);
    fnv(export_schema::opcode__AsyncGeneratorStart);
    fnv(export_schema::opcode__GetAsyncIterator);
    fnv(export_schema::opcode__NewPrivateName);
    fnv(export_schema::opcode__GetPrivate);
    fnv(export_schema::opcode__PutPrivate);
    fnv(export_schema::opcode__DefinePrivateField);
    fnv(export_schema::opcode__DefinePrivateMethod);
    fnv(export_schema::opcode__DefinePrivateGetter);
    fnv(export_schema::opcode__DefinePrivateSetter);
    fnv(export_schema::opcode__PrivateIn);
    fnv(export_schema::opcode__NewFormList);
    fnv(export_schema::opcode__NewFormVector);
    fnv(export_schema::opcode__NewFormMap);
    fnv(export_schema::opcode__FormOp);
    fnv(export_schema::opcode__NewFormSet);
    fnv(export_schema::opcode__NewStruct);
    fnv(export_schema::opcode__NewFixedCell);
    fnv(export_schema::opcode__NewSealableCell);
    fnv(export_schema::opcode__NewMappedArguments);
    fnv(export_schema::form_op__Keyword);
    fnv(export_schema::form_op__Symbol);
    fnv(export_schema::form_op__Kind);
    fnv(export_schema::form_op__Namespace);
    fnv(export_schema::form_op__Name);
    fnv(export_schema::form_op__Count);
    fnv(export_schema::form_op__Nth);
    fnv(export_schema::form_op__Get);
    fnv(export_schema::form_op__Assoc);
    fnv(export_schema::form_op__Dissoc);
    fnv(export_schema::form_op__Conj);
    fnv(export_schema::form_op__Equals);
    fnv(export_schema::form_op__Hash);
    fnv(export_schema::form_op__Meta);
    fnv(export_schema::form_op__WithMeta);
    fnv(export_schema::form_op__Value);
    fnv(export_schema::form_op__Keys);
    fnv(export_schema::form_op__Disj);
    fnv(export_schema::form_op__CljTruth);
    fnv(export_schema::form_op__CljCount);
    fnv(export_schema::form_op__CljSeq);
    fnv(export_schema::form_op__CljFirst);
    fnv(export_schema::form_op__CljRest);
    fnv(export_schema::form_op__CljNext);
    fnv(export_schema::form_op__CljCons);
    fnv(export_schema::form_op__CljNth);
    fnv(export_schema::form_op__CljNthOr);
    fnv(export_schema::form_op__CljGet);
    fnv(export_schema::form_op__CljContains);
    fnv(export_schema::form_op__CljAssoc);
    fnv(export_schema::form_op__CljDissoc);
    fnv(export_schema::form_op__CljConj);
    fnv(export_schema::form_op__CljDisj);
    fnv(export_schema::form_op__CljMeta);
    fnv(export_schema::form_op__CljWithMeta);
    fnv(export_schema::form_op__CljConcat);
    fnv(export_schema::form_op__CljConcatAll);
    fnv(export_schema::form_op__CljZipMap);
    fnv(export_schema::form_op__CljKeyword);
    fnv(export_schema::form_op__CljKeywordNs);
    fnv(export_schema::form_op__CljSymbol);
    fnv(export_schema::form_op__CljSymbolNs);
    fnv(export_schema::form_op__StructType);
    fnv(export_schema::form_op__StructField);
    fnv(export_schema::form_op__StructTypeOf);
    fnv(export_schema::form_op__RecordFromMap);
    fnv(export_schema::form_op__CljDispatch);
    fnv(export_schema::form_op__CljIsAtom);
    fnv(export_schema::form_op__LazySeq);
    fnv(export_schema::form_op__CljRealized);
    fnv(export_schema::form_op__CljList);
    fnv(export_schema::form_op__CljChunkedSeq);
    fnv(export_schema::form_op__CljChunkFirst);
    fnv(export_schema::form_op__CljChunkRest);
    fnv(export_schema::form_op__CljChunkNext);
    fnv(export_schema::form_op__CljChunkCons);
    fnv(export_schema::form_op__CljRealizeAll);
    fnv(export_schema::form_op__CljRangeCons);
    fnv(export_schema::form_op__CljIsZero);
    fnv(export_schema::form_op__CljIsFalse);
    fnv(export_schema::form_op__CljInvoke);
    fnv(export_schema::form_op__CljReduced);
    fnv(export_schema::form_op__CljIsReduced);
    fnv(export_schema::form_op__CljUnreduced);
    fnv(export_schema::form_op__CljIsEditable);
    fnv(export_schema::form_op__LiteralMap);
    fnv(export_schema::form_op__LiteralSet);
    fnv(export_schema::form_op__PrintItems);
    fnv(export_schema::form_op__ArrayMap);
    fnv(export_schema::form_op__ReaderCollection);
    fnv(export_schema::form_op__SortedMap);
    fnv(export_schema::form_op__CljCoreResolver);
    fnv(export_schema::form_op__CljGet2);
    fnv(export_schema::form_op__AtomAux);
    fnv(export_schema::form_op__CompilerLiteral);
    fnv(export_schema::form_op__LiteralPayload);
    fnv(export_schema::form_op__CljProtocolLookup);
    fnv(export_schema::form_op__InitializerSlot);
    fnv(export_schema::form_op__InitializerSlotGet);
    fnv(export_schema::form_op__InitializerSlotSet);
    fnv(export_schema::form_op__CljCallable);
    fnv(export_schema::form_op__CljCallMember);
    fnv(export_schema::form_op__CljReadRoot);
    fnv(export_schema::form_op__CljIsList);
    fnv(export_schema::form_op__CljIsSeq);
    fnv(export_schema::form_op__CljIsSequential);
    fnv(export_schema::form_op__CljIsColl);
    fnv(export_schema::form_op__CljIsVector);
    fnv(export_schema::form_op__CljIsMapEntry);
    fnv(export_schema::form_op__Sequence);
    fnv(export_schema::form_op__CljPeek);
    fnv(export_schema::form_op__CljWithExportedMeta);
    fnv(export_schema::form_op__FnApplyNull);
    fnv(export_schema::form_op__FnApplyReceiver);
    fnv(export_schema::form_op__CljPop);
    fnv(export_schema::form_op__SortedMapBy);
    fnv(export_schema::form_op__SortedComparator);
    fnv(export_schema::form_op__SortedEntry);
    fnv(export_schema::form_op__SortedInsert);
    fnv(export_schema::form_op__SortedReplace);
    fnv(export_schema::form_op__SortedRemove);
    fnv(export_schema::form_op__Compare);
    fnv(export_schema::form_op__IsSortedBy);
    fnv(export_schema::form_op__IsArrayMap);
    fnv(export_schema::form_op__Regex);
    fnv(export_schema::form_op__MutableStructType);
    fnv(export_schema::form_op__StructSet);
    fnv(export_schema::form_op__StructState);
    fnv(export_schema::form_op__Empty);
    fnv(export_schema::form_op__ReferenceType);
    fnv(export_schema::form_op__WithReferenceType);
    fnv(export_schema::form_op__CljDrop);
    fnv(export_schema::form_op__ReferencePayload);
    fnv(export_schema::form_op__FnWithApplyTo);
    fnv(export_schema::form_op__FnApplyToEntry);
    fnv(export_schema::form_op__Delay);
    fnv(export_schema::form_op__CljForce);
    fnv(export_schema::form_op__CljDelayState);
    fnv(export_schema::form_op__SealBindings);
    fnv(export_schema::form_op__Seal);
    fnv(export_schema::form_op__IdentityHash);
    fnv(export_schema::form_op__SealReachable);
    fnv(export_schema::form_op__HasHostKeys);
    fnv(export_schema::throw_kind__Unresolvable);
    fnv(export_schema::throw_kind__Uninitialized);
    fnv(export_schema::throw_kind__ConstAssignment);
    fnv(export_schema::throw_kind__DeleteSuper);
    fnv(export_schema::throw_kind__YieldStarMissingThrow);
    fnv(export_schema::well_known__Iterator);
    fnv(export_schema::well_known__AsyncIterator);
    fnv(export_schema::well_known__ToPrimitive);
    fnv(export_schema::well_known__HasInstance);
    fnv(export_schema::well_known__ToStringTag);
    fnv(export_schema::well_known__Dispose);
    fnv(export_schema::well_known__AsyncDispose);
    fnv(export_schema::well_known__Unscopables);
    fnv(export_schema::well_known__Species);
    fnv(export_schema::well_known__IsConcatSpreadable);
    fnv(export_schema::well_known__Match);
    fnv(export_schema::well_known__MatchAll);
    fnv(export_schema::well_known__Search);
    fnv(export_schema::well_known__Replace);
    fnv(export_schema::well_known__Split);
    fnv(export_schema::constant__Undefined);
    fnv(export_schema::constant__Null);
    fnv(export_schema::constant__Bool);
    fnv(export_schema::constant__Number);
    fnv(export_schema::constant__String);
    fnv(export_schema::constant__Symbol);
    fnv(export_schema::constant__BigInt);
    fnv(export_schema::constructor__None);
    fnv(export_schema::constructor__Ordinary);
    fnv(export_schema::constructor__BaseClass);
    fnv(export_schema::constructor__DerivedClass);
    fnv(export_schema::constructor__DefaultDerivedClass);
    fnv(export_schema::operand__None);
    fnv(export_schema::operand__Const);
    fnv(export_schema::operand__Local);
    fnv(export_schema::operand__Target);
    fnv(export_schema::operand__Function);
    fnv(export_schema::operand__Capture);
    fnv(export_schema::operand__Immediate);
    fnv(export_schema::count__None);
    fnv(export_schema::count__Operand);
    fnv(export_schema::count__Captures);
    fnv(export_schema::count__FormArity);
    fnv(export_schema::flow__Next);
    fnv(export_schema::flow__Jump);
    fnv(export_schema::flow__Branch);
    fnv(export_schema::flow__Catch);
    fnv(export_schema::flow__End);
    fnv(export_schema::function_row__Bytes);
    fnv(export_schema::function_row__SourceText);
    fnv(export_schema::function_row__SimpleParameters);
    fnv(export_schema::eval_source__Local);
    fnv(export_schema::eval_source__Capture);
    fnv(export_schema::eval_source__CurrentFunction);
    fnv(export_schema::eval_source__This);
    fnv(export_schema::eval_source__GlobalObject);
    fnv(export_schema::eval_source__NewTarget);
    fnv(export_schema::eval_role__Binding);
    fnv(export_schema::eval_role__Receiver);
    fnv(export_schema::eval_role__NewTarget);
    fnv(export_schema::eval_role__Environment);
    fnv(export_schema::eval_role__SuperHome);
    fnv(export_schema::eval_role__SuperFields);
    fnv(export_schema::eval_role__Cell);
    fnv(export_schema::pattern_row__Words);
    fnv(export_schema::pattern_row__Runtime);
    fnv(export_schema::regexp_repeat__Unbounded);
    fnv(export_schema::regexp_op__Char);
    fnv(export_schema::regexp_op__Dot);
    fnv(export_schema::regexp_op__Class);
    fnv(export_schema::regexp_op__Assert);
    fnv(export_schema::regexp_op__Backreference);
    fnv(export_schema::regexp_op__Start);
    fnv(export_schema::regexp_op__End);
    fnv(export_schema::regexp_op__Clear);
    fnv(export_schema::regexp_op__Split);
    fnv(export_schema::regexp_op__Jump);
    fnv(export_schema::regexp_op__RepeatInit);
    fnv(export_schema::regexp_op__RepeatHead);
    fnv(export_schema::regexp_op__RepeatBegin);
    fnv(export_schema::regexp_op__RepeatEnd);
    fnv(export_schema::regexp_op__Look);
    fnv(export_schema::regexp_op__LookEnd);
    fnv(export_schema::regexp_op__Accept);
    fnv(export_schema::regexp_op__Range);
    fnv(export_schema::regexp_op__Escape);
    fnv(export_schema::regexp_op__Capture);
    fnv(export_schema::regexp_op__Name);
    fnv(export_schema::regexp_op__ReverseChar);
    fnv(export_schema::regexp_op__ReverseDot);
    fnv(export_schema::regexp_op__ReverseClass);
    fnv(export_schema::regexp_op__ReverseBackreference);
    fnv(export_schema::regexp_op__ReverseEnd);
    fnv(export_schema::regexp_op__Set);
    fnv(export_schema::regexp_op__ReverseSet);
    fnv(export_schema::regexp_op__SetRanges);
    fnv(export_schema::regexp_op__SetString);
    fnv(export_schema::regexp_op__SetPoint);
    fnv(export_schema::regexp_op__SetEmoji);
    fnv(export_schema::regexp_op__SetUnion);
    fnv(export_schema::regexp_op__SetIntersect);
    fnv(export_schema::regexp_op__SetSubtract);
    fnv(export_schema::regexp_op__SetComplement);
    fnv(export_schema::regexp_op_flag__IgnoreCase);
    fnv(export_schema::regexp_op_flag__Multiline);
    fnv(export_schema::regexp_op_flag__DotAll);
    fnv(export_schema::regexp_op_flag__Inverted);
    fnv(export_schema::regexp_op_flag__Greedy);
    fnv(export_schema::regexp_op_flag__Negative);
    fnv(export_schema::regexp_flag__HasIndices);
    fnv(export_schema::regexp_flag__Global);
    fnv(export_schema::regexp_flag__IgnoreCase);
    fnv(export_schema::regexp_flag__Multiline);
    fnv(export_schema::regexp_flag__DotAll);
    fnv(export_schema::regexp_flag__Unicode);
    fnv(export_schema::regexp_flag__UnicodeSets);
    fnv(export_schema::regexp_flag__Sticky);
    fnv(export_schema::regexp_assertion__Start);
    fnv(export_schema::regexp_assertion__End);
    fnv(export_schema::regexp_assertion__WordBoundary);
    fnv(export_schema::regexp_assertion__NotWordBoundary);
    fnv(export_schema::regexp_escape__Digit);
    fnv(export_schema::regexp_escape__NotDigit);
    fnv(export_schema::regexp_escape__Word);
    fnv(export_schema::regexp_escape__NotWord);
    fnv(export_schema::regexp_escape__Space);
    fnv(export_schema::regexp_escape__NotSpace);
    fnv(export_schema::regexp_failure__None);
    fnv(export_schema::regexp_failure__Syntax);
    fnv(export_schema::regexp_failure__Limit);
    fnv(export_schema::regexp_failure__Unsupported);
    fnv(export_schema::resume_kind__Next);
    fnv(export_schema::resume_kind__Return);
    fnv(export_schema::resume_kind__Throw);
    h
}

fn run_tables() -> String {
    let mut out = String::new();
    push_u32_hash(&mut out, "unicode.UPPER_CODES", &unicode_data::unicode__UPPER_CODES);
    push_u16_hash(&mut out, "unicode.UPPER_STARTS", &unicode_data::unicode__UPPER_STARTS);
    push_u32_hash(&mut out, "unicode.UPPER_RUN", &unicode_data::unicode__UPPER_RUN);
    push_u32_hash(&mut out, "unicode.LOWER_CODES", &unicode_data::unicode__LOWER_CODES);
    push_u16_hash(&mut out, "unicode.LOWER_STARTS", &unicode_data::unicode__LOWER_STARTS);
    push_u32_hash(&mut out, "unicode.LOWER_RUN", &unicode_data::unicode__LOWER_RUN);
    push_u32_hash(&mut out, "unicode.NFD_CODES", &unicode_data::unicode__NFD_CODES);
    push_u16_hash(&mut out, "unicode.NFD_STARTS", &unicode_data::unicode__NFD_STARTS);
    push_u32_hash(&mut out, "unicode.NFD_RUN", &unicode_data::unicode__NFD_RUN);
    push_u32_hash(&mut out, "unicode.NFKD_CODES", &unicode_data::unicode__NFKD_CODES);
    push_u16_hash(&mut out, "unicode.NFKD_STARTS", &unicode_data::unicode__NFKD_STARTS);
    push_u32_hash(&mut out, "unicode.NFKD_RUN", &unicode_data::unicode__NFKD_RUN);
    push_u32_hash(&mut out, "unicode.CLASS_CODES", &unicode_data::unicode__CLASS_CODES);
    push_u8_hash(&mut out, "unicode.CLASSES", &unicode_data::unicode__CLASSES);
    push_u64_hash(&mut out, "unicode.COMPOSE_PAIRS", &unicode_data::unicode__COMPOSE_PAIRS);
    push_u32_hash(&mut out, "unicode.COMPOSED", &unicode_data::unicode__COMPOSED);
    push_u32_hash(&mut out, "unicode.CASED_FIRST", &unicode_data::unicode__CASED_FIRST);
    push_u32_hash(&mut out, "unicode.CASED_LAST", &unicode_data::unicode__CASED_LAST);
    push_u32_hash(&mut out, "unicode.CASE_IGNORABLE_FIRST", &unicode_data::unicode__CASE_IGNORABLE_FIRST);
    push_u32_hash(&mut out, "unicode.CASE_IGNORABLE_LAST", &unicode_data::unicode__CASE_IGNORABLE_LAST);
    push_u32_hash(&mut out, "unicode.SOFT_DOTTED_FIRST", &unicode_data::unicode__SOFT_DOTTED_FIRST);
    push_u32_hash(&mut out, "unicode.SOFT_DOTTED_LAST", &unicode_data::unicode__SOFT_DOTTED_LAST);

    push_u32_hash(&mut out, "folds.SIMPLE_FOLD", &regexp_folds::regexp__SIMPLE_FOLD);
    push_u32_hash(&mut out, "folds.SIMPLE_FOLD_INVERSE", &regexp_folds::regexp__SIMPLE_FOLD_INVERSE);
    push_u32_hash(&mut out, "folds.LEGACY_UPPER", &regexp_folds::regexp__LEGACY_UPPER);
    push_u32_hash(&mut out, "folds.LEGACY_UPPER_INVERSE", &regexp_folds::regexp__LEGACY_UPPER_INVERSE);

    let mut eh = Sha256::new();
    for nm in &regexp_emoji::regexp__EMOJI_NAMES {
        eh.update(nm);
        eh.update(&[0]);
    }
    out.push_str(&format!(
        "emoji.NAMES count={} sha256={}\n",
        regexp_emoji::regexp__EMOJI_NAMES.len(),
        eh.finish_hex()
    ));
    push_u32_hash(&mut out, "emoji.POINTS", &regexp_emoji::regexp__EMOJI_POINTS);
    push_u32_hash(&mut out, "emoji.FOLD", &regexp_emoji::regexp__EMOJI_FOLD);
    push_u32_hash(&mut out, "emoji.FORWARD", &regexp_emoji::regexp__EMOJI_FORWARD);
    push_u32_hash(&mut out, "emoji.REVERSE", &regexp_emoji::regexp__EMOJI_REVERSE);

    let mut ph = Sha256::new();
    let mut pbuf = Vec::with_capacity(32);
    for p in &regexp_properties::PROPERTIES {
        pbuf.clear();
        let gcode: u8 = match p.group {
            regexp_properties::Group::Binary => 0,
            regexp_properties::Group::Category => 1,
            regexp_properties::Group::Script => 2,
            regexp_properties::Group::ScriptExtensions => 3,
        };
        pbuf.push(gcode);
        pbuf.extend_from_slice(&p.start.to_le_bytes());
        pbuf.extend_from_slice(&p.count.to_le_bytes());
        pbuf.extend_from_slice(&(p.aliases.len() as u32).to_le_bytes());
        ph.update(&pbuf);
        ph.update(p.aliases);
    }
    out.push_str(&format!(
        "props.PROPERTIES count={} sha256={}\n",
        regexp_properties::PROPERTIES.len(),
        ph.finish_hex()
    ));
    let mut match_count: u64 = 0;
    for p in &regexp_properties::PROPERTIES {
        if property_aliases_eq(p.aliases, b"Greek") { match_count += 1; }
        if property_aliases_eq(p.aliases, b"Grek") { match_count += 1; }
        if property_aliases_eq(p.aliases, b"AHex") { match_count += 1; }
        if property_aliases_eq(p.aliases, b"Zzzz") { match_count += 1; }
        if property_aliases_eq(p.aliases, b"NoSuchProp") { match_count += 1; }
    }
    out.push_str(&format!("props.alias_matches={match_count}\n"));
    push_u32_hash(&mut out, "props.RANGES", &regexp_properties::RANGES);

    out.push_str(&format!("schema.CONSTS hash={:016x}\n", all_schema_constants_hash()));

    let mut fh = Sha256::new();
    let mut fbuf = String::new();
    for op in -4i64..=300 {
        fbuf.push_str(&format!(
            "{op}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            String::from_utf8_lossy(export_schema::export_well_known_symbol(op)),
            export_schema::export_descriptor(op),
            if export_schema::export_direct_eval_call(op) { "1" } else { "0" },
            export_schema::export_form_arity(op),
            export_schema::export_selector_count(op),
            if export_schema::export_name_operand(op) { "1" } else { "0" },
            export_schema::export_stack_effect(op),
            String::from_utf8_lossy(export_schema::export_form_op_name(op)),
            String::from_utf8_lossy(export_schema::export_opcode_name(op)),
        ));
    }
    fh.update(fbuf.as_bytes());
    out.push_str(&format!("schema.FNS sha256={}\n", fh.finish_hex()));
    out
}

fn xorshift64(s: &mut u64) -> u64 {
    let mut x = *s;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *s = x;
    x
}

fn make_test_floats() -> Vec<f64> {
    let mut out = vec![
        0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 2.5, -2.5, 3.5, -3.5,
        0.1, 0.2, 0.3, 0.1 + 0.2,
        1e-4, 9.999e-5, 1e-5, 1e-6, 1e-20, 1e-100, 1e-300, 1e-308,
        f64::from_bits(1),
        f64::from_bits(2),
        f64::from_bits(0x000f_ffff_ffff_ffff),
        f64::from_bits(0x0010_0000_0000_0000),
        f64::from_bits(0x7fef_ffff_ffff_ffff),
        f64::from_bits(0xffef_ffff_ffff_ffff),
        1e14, 1e15, 1e16, 1e20, 1e100, 1e300,
        1234567890123456.0, 12345678901234568.0,
        4503599627370495.5, 4503599627370496.0,
        f64::from_bits(0x3fdf_ffff_ffff_ffff),
        std::f64::consts::PI, std::f64::consts::TAU, std::f64::consts::E,
        f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
        9223372036854775808.0, -9223372036854775808.0,
        9223372036854774784.0, -9223372036854774784.0,
        1e25, -1e25,
    ];
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..160 {
        out.push(f64::from_bits(xorshift64(&mut seed)));
    }
    out
}

fn value_parts_str(vp: value::ValueParts) -> String {
    match vp {
        value::ValueParts::Undefined => "Undefined".to_string(),
        value::ValueParts::Null => "Null".to_string(),
        value::ValueParts::Bool { v } => format!("Bool({v})"),
        value::ValueParts::Number { v } => format!("Number({:016x})", v.to_bits()),
        value::ValueParts::String { s } => format!("String({s})"),
        value::ValueParts::Symbol { s } => format!("Symbol({s})"),
        value::ValueParts::BigInt { b } => format!("BigInt({b})"),
        value::ValueParts::Object { o } => format!("Object({o})"),
        value::ValueParts::Empty => "Empty".to_string(),
        value::ValueParts::Accessor { a } => format!("Accessor({a})"),
    }
}

fn run_rt() -> String {
    let mut arena = IsolateArena::new(32 * 1024 * 1024).expect("arena");
    arena.with(|| {
        let mut out = String::new();
        for a in [i8::MIN, -127, -7, -1, 0, 1, 7, 127] {
            for b in [i8::MIN, -5, -3, -1, 1, 3, 5, 127] {
                out.push_str(&format!("emod8 {a},{b}={}\n", bbp_rt::euclid_mod(a, b)));
            }
        }
        for a in [i16::MIN, -1000, -1, 0, 1, 1000, i16::MAX] {
            for b in [i16::MIN, -7, -1, 1, 7, i16::MAX] {
                out.push_str(&format!("emod16 {a},{b}={}\n", bbp_rt::euclid_mod(a, b)));
            }
        }
        for a in [i32::MIN, -100000, -1, 0, 1, 100000, i32::MAX] {
            for b in [i32::MIN, -13, -1, 1, 13, i32::MAX] {
                out.push_str(&format!("emod32 {a},{b}={}\n", bbp_rt::euclid_mod(a, b)));
            }
        }
        for a in [i64::MIN, -1000000000000, -5, -1, 0, 1, 5, 1000000000000, i64::MAX] {
            for b in [i64::MIN, -3, -1, 1, 3, i64::MAX] {
                out.push_str(&format!("emod64 {a},{b}={}\n", bbp_rt::euclid_mod(a, b)));
            }
        }
        let floats = make_test_floats();
        for (i, &x) in floats.iter().enumerate() {
            out.push_str(&format!("f2i {i}={}\n", bbp_rt::f2i_wrap(x)));
        }
        let uvals: [u64; 5] = [0, 1, 0x8000_0000_0000_0000, 0xdead_beef_cafe_babe, 0xffff_ffff_ffff_ffff];
        for &a in &uvals {
            out.push_str(&format!(
                "bit {:016x} pc={} clz={} ctz={} rl={:016x} rr={:016x} bs64={:016x}\n",
                a,
                bbp_rt::externs::gs_popcount(a),
                bbp_rt::externs::gs_clz(a),
                bbp_rt::externs::gs_ctz(a),
                bbp_rt::externs::gs_rotl64(a, 13),
                bbp_rt::externs::gs_rotr64(a, 37),
                bbp_rt::externs::gs_byte_swap64(a),
            ));
            let a32 = (a & 0xffff_ffff) as u32;
            let a16 = (a & 0xffff) as u16;
            out.push_str(&format!(
                "bit32 {:08x} rl={:08x} rr={:08x} bs32={:08x} bs16={}\n",
                a32,
                bbp_rt::externs::gs_rotl32(a32, 7),
                bbp_rt::externs::gs_rotr32(a32, 40),
                bbp_rt::externs::gs_byte_swap32(a32),
                bbp_rt::externs::gs_byte_swap16(a16),
            ));
        }
        for &a in &uvals {
            for &b in &uvals {
                let mut wl = 0u64;
                let wh = bbp_rt::externs::gs_mul_wide(a, b, &mut wl);
                let mh = bbp_rt::externs::gs_mul_hi(a, b);
                let mut ak = 0u64;
                let ac = bbp_rt::externs::gs_add_carry(a, b, a ^ b, &mut ak);
                let mut sk = 0u64;
                let sb = bbp_rt::externs::gs_sub_borrow(a, b, 1, &mut sk);
                out.push_str(&format!("w {mh:016x},{wh:016x},{wl:016x},{ac:016x},{ak},{sb:016x},{sk}\n"));
            }
        }
        let mut set_a = [0u64; 4];
        for b in [b'a', b'x', 200u8] {
            set_a[(b >> 6) as usize] |= 1u64 << (b & 63);
        }
        let mut set_b = [0u64; 4];
        for b in [b'y', 201u8] {
            set_b[(b >> 6) as usize] |= 1u64 << (b & 63);
        }
        let hay: [u8; 10] = [1, 2, b'a', b'z', b'x', b'q', b'y', 200, 0, 201];
        out.push_str(&format!(
            "bs {} {} {}\n",
            bbp_rt::externs::gs_find_any(&hay, &set_a),
            bbp_rt::externs::gs_find_pair(&hay, &set_a, 2, &set_b),
            bbp_rt::externs::gs_find_pair(&hay, &set_a, -1, &set_b),
        ));

        let mut dbuf = [0u8; 20];
        let mut av = bbp_rt::ArenaVec::<u8>::new();
        for (i, &x) in floats.iter().enumerate() {
            let mut pt = 0i64;
            let cnt = bbp_rt::fmt::f64_digits(x, &mut dbuf, &mut pt);
            let dstr = std::str::from_utf8(&dbuf[..cnt as usize]).unwrap();
            av.clear();
            bbp_rt::fmt::fmt_write(&mut av, &x);
            let fs = std::str::from_utf8(&av[..]).unwrap().to_string();
            av.clear();
            let xf = x as f32;
            bbp_rt::fmt::fmt_write(&mut av, &xf);
            let f32s = std::str::from_utf8(&av[..]).unwrap().to_string();
            out.push_str(&format!("fmt {i} n={cnt} pt={pt} d={dstr} f64={fs} f32={f32s}\n"));
        }

        let bu8: [u8; 5] = [0, 1, 127, 128, 255];
        let bu32: [u32; 4] = [0, 1, 0x1234_5678, u32::MAX];
        let bi64: [i64; 5] = [0, -1, i64::MIN, i64::MAX, 123456789012345];
        let bf64: [f64; 4] = [0.0, -0.0, 1.5, std::f64::consts::PI];
        let eu8 = bbp_rt::to_bytes(&bu8);
        let eu32 = bbp_rt::to_bytes(&bu32);
        let ei64 = bbp_rt::to_bytes(&bi64);
        let ef64 = bbp_rt::to_bytes(&bf64);
        let (du8, oku8) = bbp_rt::from_bytes::<u8>(&eu8[..]);
        let (du32, oku32) = bbp_rt::from_bytes::<u32>(&eu32[..]);
        let (di64, oki64) = bbp_rt::from_bytes::<i64>(&ei64[..]);
        let (df64, okf64) = bbp_rt::from_bytes::<f64>(&ef64[..]);
        out.push_str(&format!(
            "pod ok={oku8},{oku32},{oki64},{okf64} lens={},{},{},{}\n",
            du8.len(),
            du32.len(),
            di64.len(),
            df64.len()
        ));
        let (ru16, r16ok) = bbp_host::bbp_vm::gs_std_binary::read_u16le(&eu32[..], 1);
        let (ri32, ri32ok) = bbp_host::bbp_vm::gs_std_binary::read_i32le(&eu32[..], 9);
        let (rf32, rf32ok) = bbp_host::bbp_vm::gs_std_binary::read_f32le(&eu32[..], 1);
        let (rf64, rf64ok) = bbp_host::bbp_vm::gs_std_binary::read_f64le(&ef64[..], 17);
        out.push_str(&format!(
            "bin {ru16},{r16ok},{ri32},{ri32ok},{:08x},{rf32ok},{:016x},{rf64ok}\n",
            rf32.to_bits(),
            rf64.to_bits()
        ));
        out.push_str(&format!(
            "bin_oob {} {}\n",
            bbp_host::bbp_vm::gs_std_binary::range_ok(&eu8[..], -1, 1),
            bbp_host::bbp_vm::gs_std_binary::range_ok(&eu8[..], 100, 1)
        ));

        let math_xs: [f64; 27] = [
            0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5, 2.0, 2.5, -2.5,
            0.25, 0.99, 1.0 + 1e-10, 1e-10, -1e-10, 1e-15, 1e10, -1e10, 1e20,
            f64::from_bits(1), f64::from_bits(0x0010_0000_0000_0000),
            f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
            f64::from_bits(0x3fdf_ffff_ffff_ffff), 4503599627370495.5,
        ];
        let exps: [i32; 12] = [-1075, -1074, -1023, -1022, -53, -1, 0, 1, 53, 1023, 1024, 2100];
        for (i, &x) in math_xs.iter().enumerate() {
            let mut fe = 0i32;
            let fm = bbp_rt::externs::frexp(x, &mut fe);
            let m_bits = if fm.is_nan() { 0x7ff8_0000_0000_0000u64 } else { fm.to_bits() };
            let r64 = bbp_rt::externs::round(x);
            let r64_bits = if r64.is_nan() { 0x7ff8_0000_0000_0000u64 } else { r64.to_bits() };
            let r32 = bbp_rt::externs::roundf(x as f32);
            let r32_bits = if r32.is_nan() { 0x7fc0_0000u32 } else { r32.to_bits() };
            out.push_str(&format!(
                "m {i} fin={} fr={m_bits:016x},{fe} r64={r64_bits:016x} r32={r32_bits:08x}\n",
                bbp_host::bbp_vm::gs_std_math::is_finite(x),
            ));
        }
        for i in 0..10 {
            let x = math_xs[i];
            for &e in &exps {
                let lx = bbp_rt::externs::ldexp(x, e);
                let lb = if lx.is_nan() { 0x7ff8_0000_0000_0000u64 } else { lx.to_bits() };
                out.push_str(&format!("ld {i},{e}={lb:016x}\n"));
            }
        }
        let hyps: [f64; 11] = [0.0, -0.0, 0.25, -0.25, 0.75, 1.0, 1.5, 2.5, 1e9, -1e9, f64::INFINITY];
        for (i, &x) in hyps.iter().enumerate() {
            let s1 = bbp_rt::externs::asinh(x);
            let c1 = bbp_rt::externs::acosh(x);
            let t1 = bbp_rt::externs::atanh(x);
            av.clear();
            bbp_rt::fmt::fmt_write(&mut av, &s1);
            let sb = std::str::from_utf8(&av[..]).unwrap().to_string();
            av.clear();
            bbp_rt::fmt::fmt_write(&mut av, &c1);
            let cb = std::str::from_utf8(&av[..]).unwrap().to_string();
            av.clear();
            bbp_rt::fmt::fmt_write(&mut av, &t1);
            let tb = std::str::from_utf8(&av[..]).unwrap().to_string();
            out.push_str(&format!("hyp {i} asinh={sb} acosh={cb} atanh={tb}\n"));
        }

        let vals: [value::Value; 18] = [
            value::js_undefined(),
            value::js_null(),
            value::js_hole(),
            value::boolean(false),
            value::boolean(true),
            value::number(0.0),
            value::number(-0.0),
            value::number(42.5),
            value::number(f64::NAN),
            value::number(f64::from_bits(0xffff_0000_0000_0001)),
            value::string_value(7),
            value::symbol_value(19),
            value::bigint_value(3),
            value::object(123456),
            value::accessor_value(9),
            value::Value { word: 0xfff6_0000_0000_0000 },
            value::Value { word: 0xfff5_0000_0000_0002 },
            value::Value { word: 0xfff3_0000_0000_0001 },
        ];
        for (i, &v) in vals.iter().enumerate() {
            out.push_str(&format!(
                "val {i} w={:016x} tag={} ok={} p={} sid={} oid={} bid={} sym={} fl={} num={:016x}\n",
                v.word,
                value::tag(v),
                value::valid_encoding(v),
                value_parts_str(value::parts(v)),
                value::sid(v),
                value::id(v),
                value::big_id(v),
                value::symbol_index(v),
                value::flag(v),
                value::num(v).to_bits(),
            ));
        }

        let mut a = integer::Int::default();
        let mut b = integer::Int::default();
        integer::from_number(&mut a, 12345678901234567.0);
        integer::from_number(&mut b, -9876543210987654.0);
        let mut prod = integer::Int::default();
        integer::multiply(&mut prod, &a, &b);
        let mut sum = integer::Int::default();
        integer::add(&mut sum, &a, &b, false);
        let mut diff = integer::Int::default();
        integer::add(&mut diff, &a, &b, true);
        let mut quot = integer::Int::default();
        let mut rem = integer::Int::default();
        integer::divide(&mut quot, &mut rem, &prod, &b);
        let mut shl = integer::Int::default();
        integer::shift(&mut shl, &a, 37, true);
        let mut shr = integer::Int::default();
        integer::shift(&mut shr, &b, 19, false);
        let mut bw = integer::Int::default();
        integer::bitwise(&mut bw, &a, &b, 65);
        let mut nar = integer::Int::default();
        integer::narrow(&mut nar, &b, 32, true);
        let mut nars = integer::Int::default();
        integer::narrow(&mut nars, &b, 32, false);
        let mut p_copy = integer::Int::default();
        integer::copy(&mut p_copy, &prod);
        let mut p_str = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut p_copy, 10, &mut p_str);
        integer::copy(&mut p_copy, &prod);
        let mut p36 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut p_copy, 36, &mut p36);
        let mut s16 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut shl, 16, &mut s16);
        let mut r10 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut shr, 10, &mut r10);
        let mut bw16 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut bw, 16, &mut bw16);
        let mut n10 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut nar, 10, &mut n10);
        let mut ns10 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut nars, 10, &mut ns10);
        let mut q10 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut quot, 10, &mut q10);
        let mut rm10 = bbp_rt::ArenaVec::<u8>::new();
        integer::format_digits(&mut rem, 10, &mut rm10);
        out.push_str(&format!(
            "int prod10={} prod36={} shl16={} shr10={} xor16={} nar={} nars={} q={} r={} cmp={} cnt={} f={:016x} bits={}\n",
            std::str::from_utf8(&p_str[..]).unwrap(),
            std::str::from_utf8(&p36[..]).unwrap(),
            std::str::from_utf8(&s16[..]).unwrap(),
            std::str::from_utf8(&r10[..]).unwrap(),
            std::str::from_utf8(&bw16[..]).unwrap(),
            std::str::from_utf8(&n10[..]).unwrap(),
            std::str::from_utf8(&ns10[..]).unwrap(),
            std::str::from_utf8(&q10[..]).unwrap(),
            std::str::from_utf8(&rm10[..]).unwrap(),
            integer::compare(&a, &b),
            integer::count(&sum, 999999),
            integer::to_number(&prod).to_bits(),
            integer::bits(&diff),
        ));

        let mut ch_u = Sha256::new();
        let mut ch_l = Sha256::new();
        let mut cbuf_u = Vec::with_capacity(4096);
        let mut cbuf_l = Vec::with_capacity(4096);
        for cp in 0i64..=0x10ffff {
            cbuf_u.extend_from_slice(&(regexp_case::canonical(cp, true) as u32).to_le_bytes());
            cbuf_l.extend_from_slice(&(regexp_case::canonical(cp, false) as u32).to_le_bytes());
            if cbuf_u.len() == 4096 {
                ch_u.update(&cbuf_u);
                cbuf_u.clear();
                ch_l.update(&cbuf_l);
                cbuf_l.clear();
            }
        }
        if !cbuf_u.is_empty() {
            ch_u.update(&cbuf_u);
            ch_l.update(&cbuf_l);
        }
        out.push_str(&format!("fold u={} l={}\n", ch_u.finish_hex(), ch_l.finish_hex()));
        let mut ir_hits: u64 = 0;
        let probes: [i64; 14] = [65, 97, 107, 115, 0x017f, 0x039c, 0x03bc, 0x03c2, 0x03c3, 0x212a, 0x01c5, 0x1e9e, 0x00df, 0x00b5];
        for &c in &probes {
            for &lo in &probes {
                if regexp_case::in_range(c, lo, lo + 2, true) { ir_hits += 1; }
                if regexp_case::in_range(c, lo, lo + 2, false) { ir_hits += 1000; }
            }
        }
        out.push_str(&format!("in_range_hits={ir_hits}\n"));
        out
    })
}

fn fmt_stats(st: bbp_host::ArenaStats) -> String {
    format!(
        "cap={} bump={} live={} peak={} allocs={} frees={} reuses={}",
        st.cap_bytes, st.bumped_bytes, st.live_bytes, st.peak_live_bytes,
        st.alloc_count, st.free_count, st.reuse_count
    )
}

fn run_host() -> String {
    let mut out = String::new();
    let mut arena = IsolateArena::new(4 * 1024 * 1024).expect("arena");
    {
        // Replicate exact ArenaBuf<i64> 10_000 push sequence so stats match identically.
        let mut ptr = std::ptr::null_mut::<u8>();
        let mut len = 0usize;
        let mut cap = 0usize;
        for i in 0..10_000i64 {
            if len >= cap {
                let needed = len + 1;
                let mut new_cap = if cap == 0 { 8 } else { cap.saturating_mul(2) };
                if new_cap < needed {
                    new_cap = needed.next_power_of_two().max(needed);
                }
                let req_bytes = new_cap * 8;
                let bucket_bytes = req_bytes.max(32).next_power_of_two();
                let fitted_cap = (bucket_bytes / 8).max(new_cap);
                ptr = if cap == 0 {
                    arena.alloc(bucket_bytes, 8)
                } else {
                    arena.realloc(ptr, cap * 8, bucket_bytes, 8)
                };
                cap = fitted_cap;
            }
            unsafe { (ptr as *mut i64).add(len).write(i); }
            len += 1;
        }
        let last = unsafe { (ptr as *const i64).add(9_999).read() };
        out.push_str(&format!("arena1 len={len} cap={cap} last={last} {}\n", fmt_stats(arena.stats())));
        arena.free(ptr, cap * 8, 8);
        out.push_str(&format!("arena2 {}\n", fmt_stats(arena.stats())));
    }
    let p1 = arena.alloc(64, 8);
    let p2 = arena.alloc(64, 8);
    arena.free(p2, 64, 8);
    let p3 = arena.alloc(128, 8);
    let p3b = arena.realloc(p3, 128, 256, 8);
    arena.free(p1, 64, 8);
    let p4 = arena.alloc(64, 8);
    let p_big = arena.alloc(1024 * 1024, 8);
    arena.free(p_big, 1024 * 1024, 8);
    arena.trim();
    out.push_str(&format!(
        "arena3 same_p3={} reuse_p4={} {}\n",
        p3 == p3b,
        p4 == p1,
        fmt_stats(arena.stats())
    ));
    arena.free(p3b, 256, 8);
    arena.free(p4, 64, 8);
    out.push_str(&format!("arena4 {}\n", fmt_stats(arena.stats())));
    drop(arena);

    let mut small = IsolateArena::new(128 * 1024).expect("small");
    let oom = small.alloc(256 * 1024, 8);
    out.push_str(&format!("arena_oom={}\n", oom.is_null()));
    drop(small);

    let ps = jit::bbp_rt_jit_page_size();
    let arm64 = jit::bbp_rt_jit_arm64();
    let slim = jit::bbp_rt_jit_stack_limit();
    out.push_str(&format!("jit ps={ps} arm64={arm64} stack_limit_ok={}\n", slim > 0));
    if arm64 {
        let add_mul: [u8; 8] = [0x00, 0x04, 0x01, 0x9b, 0xc0, 0x03, 0x5f, 0xd6];
        let sum_loop: [u8; 36] = [
            0x01, 0x00, 0x80, 0xd2, 0x02, 0x00, 0x80, 0xd2,
            0x5f, 0x00, 0x00, 0xeb, 0x8a, 0x00, 0x00, 0x54,
            0x21, 0x00, 0x02, 0x8b, 0x42, 0x04, 0x00, 0x91,
            0xfc, 0xff, 0xff, 0x17, 0xe0, 0x03, 0x01, 0xaa,
            0xc0, 0x03, 0x5f, 0xd6,
        ];
        let chunk = jit::bbp_rt_jit_alloc_chunk(ps);
        let ok1 = jit::bbp_rt_jit_write_chunk(chunk, 0, add_mul.as_ptr(), add_mul.len() as i64);
        let f_ii: extern "C" fn(i64, i64) -> i64 = unsafe { std::mem::transmute(chunk as usize) };
        let r1 = f_ii(6, 7);
        let pg = jit::bbp_rt_jit_publish(sum_loop.as_ptr(), sum_loop.len() as i64, ps);
        let f_i: extern "C" fn(i64) -> i64 = unsafe { std::mem::transmute(pg as usize) };
        let r2 = f_i(1000);
        // Exercise second chunk offset matching SharedCodePool
        let ok2 = jit::bbp_rt_jit_write_chunk(chunk, 16, sum_loop.as_ptr(), sum_loop.len() as i64);
        let f_i2: extern "C" fn(i64) -> i64 = unsafe { std::mem::transmute((chunk + 16) as usize) };
        let r3 = f_ii(11, 13);
        let r4 = if ok2 { f_i2(500) } else { -1 };
        out.push_str(&format!("jit_run ok1={ok1} r1={r1} r2={r2} r3={r3} r4={r4}\n"));
        jit::bbp_rt_jit_drop(pg, ps);
        jit::bbp_rt_jit_drop(chunk, ps);
    }
    out
}

fn fmt_ms(ns: u64) -> String {
    let us = (ns + 500) / 1000;
    format!("{}.{:03}", us / 1000, us % 1000)
}

fn median(mut v: Vec<u64>) -> u64 {
    v.sort();
    v[v.len() / 2]
}

fn run_bench() -> String {
    let mut out = String::new();

    // 1. unicode-fold
    let mut uf_sum = 0u64;
    for _ in 0..1 {
        let mut s = 0u64;
        for cp in 0i64..=0x10ffff {
            s = s.wrapping_add(regexp_case::canonical(cp, true) as u64);
            s = s.wrapping_add(regexp_case::canonical(cp, false) as u64);
        }
        uf_sum = std::hint::black_box(s);
    }
    let mut uf_times = Vec::new();
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for cp in 0i64..=0x10ffff {
            s = s.wrapping_add(regexp_case::canonical(cp, true) as u64);
            s = s.wrapping_add(regexp_case::canonical(cp, false) as u64);
        }
        let dt = t0.elapsed().as_nanos() as u64;
        assert_eq!(std::hint::black_box(s), uf_sum);
        uf_times.push(dt);
    }
    out.push_str(&format!("bench unicode-fold ms={} checksum={uf_sum}\n", fmt_ms(median(uf_times))));

    // 2. float-fmt
    let mut bfloats = Vec::with_capacity(5000);
    let mut seed: u64 = 0x1234_5678_9abc_def0;
    for i in 0..5000 {
        let v = if i % 5 == 0 {
            i as f64 * 0.123456789
        } else {
            f64::from_bits(xorshift64(&mut seed))
        };
        bfloats.push(v);
    }
    let mut arena = IsolateArena::new(4 * 1024 * 1024).expect("arena");
    let (ff_sum, ff_times) = arena.with(|| {
        let mut ff_buf = bbp_rt::ArenaVec::<u8>::new();
        let mut dbuf = [0u8; 20];
        let mut sum = 0u64;
        for _ in 0..1 {
            let mut s = 0u64;
            for &v in &bfloats {
                let mut pt = 0i64;
                let n = bbp_rt::fmt::f64_digits(v, &mut dbuf, &mut pt);
                ff_buf.clear();
                bbp_rt::fmt::fmt_write(&mut ff_buf, &v);
                s = s.wrapping_add(n as u64).wrapping_add(pt as u64).wrapping_add(ff_buf.len() as u64);
            }
            sum = std::hint::black_box(s);
        }
        let mut times = Vec::new();
        for _ in 0..5 {
            let t0 = Instant::now();
            let mut s = 0u64;
            for &v in &bfloats {
                let mut pt = 0i64;
                let n = bbp_rt::fmt::f64_digits(v, &mut dbuf, &mut pt);
                ff_buf.clear();
                bbp_rt::fmt::fmt_write(&mut ff_buf, &v);
                s = s.wrapping_add(n as u64).wrapping_add(pt as u64).wrapping_add(ff_buf.len() as u64);
            }
            let dt = t0.elapsed().as_nanos() as u64;
            assert_eq!(std::hint::black_box(s), sum);
            times.push(dt);
        }
        (sum, times)
    });
    out.push_str(&format!("bench float-fmt ms={} checksum={ff_sum}\n", fmt_ms(median(ff_times))));

    // 3. arena-vec
    let mut av_sum = 0u64;
    for _ in 0..1 {
        let mut a = IsolateArena::new(4 * 1024 * 1024).expect("arena");
        let s = a.with(|| {
            let mut acc = 0u64;
            for _ in 0..50 {
                let mut b = bbp_rt::ArenaVec::<i64>::new();
                for i in 0..10_000i64 {
                    b.push(i);
                }
                for i in 0..10_000usize {
                    acc = acc.wrapping_add(b[i] as u64);
                }
            }
            acc
        });
        av_sum = std::hint::black_box(s);
    }
    let mut av_times = Vec::new();
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut a = IsolateArena::new(4 * 1024 * 1024).expect("arena");
        let s = a.with(|| {
            let mut acc = 0u64;
            for _ in 0..50 {
                let mut b = bbp_rt::ArenaVec::<i64>::new();
                for i in 0..10_000i64 {
                    b.push(i);
                }
                for i in 0..10_000usize {
                    acc = acc.wrapping_add(b[i] as u64);
                }
            }
            acc
        });
        drop(a);
        let dt = t0.elapsed().as_nanos() as u64;
        assert_eq!(std::hint::black_box(s), av_sum);
        av_times.push(dt);
    }
    out.push_str(&format!("bench arena-vec ms={} checksum={av_sum}\n", fmt_ms(median(av_times))));

    // 4. jit-call
    let add_mul: [u8; 8] = [0x00, 0x04, 0x01, 0x9b, 0xc0, 0x03, 0x5f, 0xd6];
    let ps = jit::bbp_rt_jit_page_size();
    let chunk = jit::bbp_rt_jit_alloc_chunk(ps);
    let _ = jit::bbp_rt_jit_write_chunk(chunk, 0, add_mul.as_ptr(), add_mul.len() as i64);
    let f_ii: extern "C" fn(i64, i64) -> i64 = unsafe { std::mem::transmute(chunk as usize) };
    let mut jc_sum = 0i64;
    for _ in 0..1 {
        let mut acc = 0i64;
        for i in 0..1_000_000i64 {
            acc = acc.wrapping_add(f_ii(i, 3));
        }
        jc_sum = std::hint::black_box(acc);
    }
    let mut jc_times = Vec::new();
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0i64;
        for i in 0..1_000_000i64 {
            acc = acc.wrapping_add(f_ii(i, 3));
        }
        let dt = t0.elapsed().as_nanos() as u64;
        assert_eq!(std::hint::black_box(acc), jc_sum);
        jc_times.push(dt);
    }
    jit::bbp_rt_jit_drop(chunk, ps);
    out.push_str(&format!("bench jit-call ms={} checksum={jc_sum}\n", fmt_ms(median(jc_times))));
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let text = match cmd {
        "tables" => run_tables(),
        "rt" => run_rt(),
        "host" => run_host(),
        "bench" => run_bench(),
        _ => {
            eprintln!("usage: blood_stage7a_oracle <tables|rt|host|bench>");
            std::process::exit(2);
        }
    };
    io::stdout().write_all(text.as_bytes()).unwrap();
}
