/* Direct-threaded (computed goto) and Clang musttail bytecode dispatch kernels
   for unmetered BBP application sessions (light-cljs-1315).
   Operates zero-copy directly on Goose's validated flat slices and gs_rref
   job stacks (locals, operands, frames); never allocates, never retains
   pointers across calls, and exits cleanly back to Goose on any cold opcode,
   cache miss, allocation, or budget boundary. */
#ifndef BBP_DISPATCH_H
#define BBP_DISPATCH_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <math.h>

#ifndef GS_STACK_RESERVE
#define GS_STACK_RESERVE (2048ULL << 20)
#endif

#if (defined(__clang__) || defined(__GNUC__)) && !defined(__TINYC__)
#define BBP_ALWAYS_INLINE __attribute__((always_inline)) inline
#else
#define BBP_ALWAYS_INLINE inline
#endif

#if defined(__clang__) && !defined(__TINYC__)
#define BBP_NO_IDIOM(var) __asm__ volatile("" : "+r"(var))
#else
#define BBP_NO_IDIOM(var) ((void)0)
#endif

#define BBP_NUM_LIMIT    0xfff0000100000000ULL
#define BBP_ACCESSOR_HI  0xfff00001ULL
#define BBP_EMPTY_WORD   0xfff0000200000000ULL
#define BBP_UNDEF_WORD   0xfff0000300000000ULL
#define BBP_NULL_WORD    0xfff0000400000000ULL
#define BBP_BOOL_HI      0xfff00005ULL
#define BBP_BOOL_FALSE   0xfff0000500000000ULL
#define BBP_BOOL_TRUE    0xfff0000500000001ULL
#define BBP_STRING_HI    0xfff00007ULL
#define BBP_OBJECT_HI    0xfff00008ULL
#define BBP_SYMBOL_HI    0xfff00009ULL
#define BBP_BIGINT_HI    0xfff0000aULL
#define BBP_QNAN_WORD    0x7ff8000000000000ULL

#define BBP_NODE_OBJECT    0
#define BBP_NODE_ARRAY     1
#define BBP_NODE_CLOSURE   2
#define BBP_NODE_BINDING   3
#define BBP_NODE_BUILTIN   4
#define BBP_NODE_ARGUMENTS 14
#define BBP_NODE_KEYLIST   16
#define BBP_NODE_PROXY     24
#define BBP_NODE_PRIVATE   29
#define BBP_NODE_REGEXP    34

#define BBP_FLAG_INIT    1u
#define BBP_FLAG_INDEXED 8u
#define BBP_FLAG_ALL     15u
#define BBP_PARENT_MASK  48u
#define BBP_PARENT_IMPL  0u
#define BBP_PARENT_NULL  16u
#define BBP_PARENT_OBJ   32u
#define BBP_PARENT_EXT   48u
#define BBP_META_MASK    192u
#define BBP_META_OBJ     64u

#define BBP_FM_OWN_SHAPE    1u
#define BBP_FM_OWN_DICT     2u
#define BBP_FM_PROTO_VALUE  3u
#define BBP_FM_ARRAY_LEN    4u
#define BBP_FM_STRING_LEN   5u
#define BBP_FM_STRING_PROTO 6u

#define BBP_FIELD_SITES   8192
#define BBP_FRAG_SITES    16384
#define BBP_ROUTE_COUNT   8192
#define BBP_CALL_DISABLED 65535u

/* Match export_schema.goose opcodes for Binary / Unary */
#define BBP_OP_ADD        7
#define BBP_OP_SUB        8
#define BBP_OP_MUL        9
#define BBP_OP_LT         10
#define BBP_OP_STRICTEQ   11
#define BBP_OP_DIV        33
#define BBP_OP_REM        34
#define BBP_OP_NEG        35
#define BBP_OP_GT         38
#define BBP_OP_LE         39
#define BBP_OP_GE         40
#define BBP_OP_LOOSEEQ    41
#define BBP_OP_BITAND     63
#define BBP_OP_BITOR      64
#define BBP_OP_BITXOR     65
#define BBP_OP_SHL        66
#define BBP_OP_SAR        67
#define BBP_OP_USHR       68
#define BBP_OP_BITNOT     69
#define BBP_OP_POW        70
#define BBP_OP_PLUS       73
#define BBP_OP_CMPLT      74
#define BBP_OP_CMPGT      75
#define BBP_OP_CMPLE      76
#define BBP_OP_CMPGE      77
#define BBP_OP_INC        113
#define BBP_OP_DEC        114

#define BBP_EXIT_STEP      0
#define BBP_EXIT_FUEL      1
#define BBP_EXIT_FRAGMENT  2
#define BBP_EXIT_BACKEDGE  3
#define BBP_EXIT_LOOPENTRY 4
#define BBP_EXIT_GROW      5

#define BBP_PACK_LAZY_FN_KEY     (1ULL << 48)
#define BBP_PACK_LEN_KEY         (1ULL << 49)
#define BBP_PACK_GET_INDEXED_NXT (1ULL << 50)

#pragma pack(push, 1)
typedef struct {
    int8_t   kind;
    uint8_t  flags;
    uint8_t  small;
    uint8_t  tail;
    uint32_t link;
    uint32_t shape_or_count;
    uint32_t keys;
    uint32_t function;
    uint32_t length;
    uint32_t start;
    uint32_t count;
    uint64_t value;
    uint64_t namespace_value;
} BbpNode;

typedef struct {
    uint64_t value;
    uint32_t site;
    uint32_t shape;
    uint32_t requested;
    uint32_t aux;
    uint32_t aux2;
    uint8_t  mode;
    int8_t   kind;
    uint8_t  absent;
} BbpFieldSite;

typedef struct {
    uint32_t start;
    uint32_t len;
    uint8_t  wide;
    uint8_t  key;
} BbpStr;

typedef struct {
    uint64_t key;
    uint64_t value;
    uint8_t  attrs;
} BbpProperty;

typedef struct {
    uint32_t start;
    uint32_t count;
    uint32_t constants;
    uint32_t children;
    uint32_t params;
    uint32_t locals;
    uint32_t captures;
    uint8_t  strict;
    int64_t  kind;
    uint8_t  generator;
    uint8_t  asynchronous;
    uint32_t name_start;
    uint32_t name_len;
    uint32_t length;
    uint8_t  has_text;
    uint32_t text_start;
    uint32_t text_end;
    uint8_t  simple;
    uint8_t  eval;
} BbpFunction;

typedef struct {
    int64_t  function;
    int64_t  pc;
    int64_t  local_base;
    int64_t  operand_base;
    uint64_t callee;
    uint64_t receiver;
    int64_t  argument_count;
    uint64_t input;
    uint64_t output;
    int64_t  index;
    uint8_t  native[5];
} BbpFrame;
#pragma pack(pop)

_Static_assert(sizeof(BbpNode) == 48, "BbpNode size");
_Static_assert(sizeof(BbpFieldSite) == 31, "BbpFieldSite size");
_Static_assert(sizeof(BbpStr) == 10, "BbpStr size");
_Static_assert(sizeof(BbpProperty) == 17, "BbpProperty size");
_Static_assert(sizeof(BbpFunction) == 62, "BbpFunction size");
_Static_assert(sizeof(BbpFrame) == 85, "BbpFrame size");

typedef struct {
    uint64_t val;
    int64_t  charged;
} BbpIcRes;

typedef struct {
    const uint64_t     *prog;
    int64_t             prog_len;
    uint64_t           *locals_base;
    int64_t             local_cap;
    uint64_t           *stack_base;
    int64_t             stack_cap;
    BbpFrame           *frames;
    int64_t             frame_cap;
    const uint64_t     *consts_base;
    int64_t             consts_len;
    const BbpFunction  *functions;
    int64_t             functions_len;
    const uint32_t     *heights;
    int64_t             heights_len;
    const uint32_t     *cold;
    int64_t             cold_len;
    const BbpNode      *nodes;
    int64_t             nodes_len;
    const uint64_t     *values;
    int64_t             values_len;
    const BbpStr       *strings;
    int64_t             strings_len;
    const BbpProperty  *properties;
    int64_t             properties_len;
    const BbpFieldSite *field_cache;
    const uint8_t      *intrinsics;
    int64_t             intrinsics_len;
    const int64_t      *loops_entries;
    uint16_t           *jit_sites;
    int64_t             jit_sites_len;
    uint16_t           *jit_route;
    int64_t             jit_route_len;
    uint32_t            proto_epoch;
    uint32_t            call_builtin_code;
    uint64_t            global_val;
    int64_t             handler_top;
    int64_t             memo_blocked;
    int64_t             max_frames;
    int64_t             max_stack;
    int64_t             loop_header;
    int64_t             loop_base;
    int64_t             frag_min_steps;
    int64_t             frag_warmup;
    int64_t             call_hot;
    int64_t             call_max_args;
    uint8_t             loop_rejected;
    uint8_t             fragments_enabled;
    uint8_t             calls_jit_enabled;
    /* Mutable frame state kept in ctx for musttail */
    int64_t             ob;
    int64_t             top;
    int64_t             ltop;
    int64_t             fast_depth;
    int64_t             left;
    int64_t             work_added;
    int64_t             work_rem;
    int64_t             captures;
    int64_t             fid;
    int64_t             f_consts;
    uint8_t             f_strict;
    uint8_t             named_miss;
    int64_t            *out;
} BbpCtx;

static BBP_ALWAYS_INLINE double bbp_bits_f64(uint64_t w) {
    double d;
    memcpy(&d, &w, 8);
    return d;
}

static BBP_ALWAYS_INLINE uint64_t bbp_f64_bits(double d) {
    uint64_t w;
    memcpy(&w, &d, 8);
    return w;
}

static BBP_ALWAYS_INLINE uint64_t bbp_number(double d) {
    uint64_t bits = bbp_f64_bits(d);
    return bits >= BBP_NUM_LIMIT ? BBP_QNAN_WORD : bits;
}

static BBP_ALWAYS_INLINE uint64_t bbp_bool(int b) {
    return b ? BBP_BOOL_TRUE : BBP_BOOL_FALSE;
}

/* Leaf-safe ToUint32: handles all safe integers (|x| <= 2^53-1) plus NaN/Inf
   without calling libm fmod(). Returns 0 in *ok for finite |x| > 2^53-1 so the
   caller bails cleanly back to Goose. */
static BBP_ALWAYS_INLINE int bbp_to_uint32_fast(double x, int64_t *out) {
    if (__builtin_expect(x >= -9007199254740991.0 && x <= 9007199254740991.0, 1)) {
        *out = (int64_t)(uint32_t)(int64_t)trunc(x);
        return 1;
    }
    if (!(x - x == 0.0)) {
        *out = 0;
        return 1;
    }
    return 0;
}

/* Leaf-safe arithmetic: never invokes libm pow()/fmod(). Returns BBP_EMPTY_WORD
   for Pow, Rem, or out-of-range finite bitwise operands so the caller bails. */
static BBP_ALWAYS_INLINE uint64_t bbp_arithmetic_fast(int op, double x, double y) {
    switch (op) {
    case BBP_OP_ADD:
    case BBP_OP_PLUS:     return bbp_number(x + y);
    case BBP_OP_SUB:      return bbp_number(x - y);
    case BBP_OP_MUL:      return bbp_number(x * y);
    case BBP_OP_DIV:      return bbp_number(x / y);
    case BBP_OP_LT:
    case BBP_OP_CMPLT:    return bbp_bool(x < y);
    case BBP_OP_GT:
    case BBP_OP_CMPGT:    return bbp_bool(x > y);
    case BBP_OP_LE:
    case BBP_OP_CMPLE:    return bbp_bool(x <= y);
    case BBP_OP_GE:
    case BBP_OP_CMPGE:    return bbp_bool(x >= y);
    case BBP_OP_STRICTEQ:
    case BBP_OP_LOOSEEQ:  return bbp_bool(x == y);
    case BBP_OP_REM:
    case BBP_OP_POW:      return BBP_EMPTY_WORD;
    default: {
        int64_t ux = 0, uy = 0;
        if (__builtin_expect(!bbp_to_uint32_fast(x, &ux) || !bbp_to_uint32_fast(y, &uy), 0)) {
            return BBP_EMPTY_WORD;
        }
        int64_t ix = ux >= 2147483648LL ? ux - 4294967296LL : ux;
        int64_t iy = uy >= 2147483648LL ? uy - 4294967296LL : uy;
        int64_t c = uy & 31;
        int64_t r;
        switch (op) {
        case BBP_OP_BITAND: r = ix & iy; break;
        case BBP_OP_BITOR:  r = ix | iy; break;
        case BBP_OP_BITXOR: r = ix ^ iy; break;
        case BBP_OP_SHL: {
            int64_t u = ((uint64_t)ux << c) & 4294967295ULL;
            r = u >= 2147483648LL ? u - 4294967296LL : u;
            break;
        }
        case BBP_OP_SAR:    r = ix >> c; break;
        default:            r = (int64_t)((uint64_t)ux >> c); break;
        }
        return bbp_number((double)r);
    }
    }
}

static BBP_ALWAYS_INLINE uint64_t bbp_unary_fast(int op, double n) {
    if (op == BBP_OP_NEG) return bbp_number(-n);
    if (op == BBP_OP_INC) return bbp_number(n + 1.0);
    if (op == BBP_OP_DEC) return bbp_number(n - 1.0);
    if (op == BBP_OP_BITNOT) {
        int64_t u = 0;
        if (__builtin_expect(!bbp_to_uint32_fast(n, &u), 0)) return BBP_EMPTY_WORD;
        int64_t i = u >= 2147483648LL ? u - 4294967296LL : u;
        return bbp_number((double)(-1LL - i));
    }
    return bbp_number(n);
}

static BBP_ALWAYS_INLINE int bbp_truthy(const BbpStr *strings, int64_t strings_len, uint64_t v) {
    uint64_t hi = v >> 32;
    if (hi == BBP_OBJECT_HI) return 1;
    if (hi == BBP_BOOL_HI) return v == BBP_BOOL_TRUE;
    if (v == BBP_NULL_WORD || v == BBP_UNDEF_WORD) return 0;
    if (v < BBP_NUM_LIMIT) {
        double n = bbp_bits_f64(v);
        return n != 0.0 && n == n;
    }
    if (hi == BBP_STRING_HI) {
        uint32_t s = (uint32_t)v;
        return (int64_t)s < strings_len && strings[s].len != 0;
    }
    if (hi == BBP_BIGINT_HI) {
        uint32_t b = (uint32_t)v;
        return (int64_t)b < strings_len && strings[b].len > 1;
    }
    return v != BBP_EMPTY_WORD;
}

static BBP_ALWAYS_INLINE int bbp_strict_eq(int64_t nodes_len, uint64_t x, uint64_t y) {
    if (x < BBP_NUM_LIMIT && y < BBP_NUM_LIMIT) {
        return bbp_bits_f64(x) == bbp_bits_f64(y) ? 1 : 0;
    }
    uint64_t xhi = x >> 32, yhi = y >> 32;
    int xprim = (x == BBP_NULL_WORD || x == BBP_UNDEF_WORD || xhi == BBP_BOOL_HI);
    int yprim = (y == BBP_NULL_WORD || y == BBP_UNDEF_WORD || yhi == BBP_BOOL_HI);
    if (xprim && yprim) return x == y ? 1 : 0;
    if (xhi == BBP_OBJECT_HI && (int64_t)(uint32_t)x < nodes_len) {
        if (y == x) return 1;
        if (yprim || y < BBP_NUM_LIMIT) return 0;
    } else if (yhi == BBP_OBJECT_HI && (int64_t)(uint32_t)y < nodes_len && (xprim || x < BBP_NUM_LIMIT)) {
        return 0;
    }
    return -1;
}

static BBP_ALWAYS_INLINE int bbp_scalar_input(uint64_t v) {
    return v < BBP_NUM_LIMIT || (v >> 32) == BBP_BOOL_HI || v == BBP_NULL_WORD || v == BBP_UNDEF_WORD;
}

static BBP_ALWAYS_INLINE int bbp_inline_slots(const BbpNode *n) {
    if (n->flags & BBP_FLAG_INDEXED) return 3;
    if (n->kind == BBP_NODE_OBJECT) return 4;
    if (n->kind == BBP_NODE_ARRAY) return 2;
    if (n->kind == BBP_NODE_ARGUMENTS || n->kind == BBP_NODE_REGEXP) return 1;
    return 0;
}

static BBP_ALWAYS_INLINE uint64_t bbp_inline_field(const BbpNode *n, int i) {
    if (i == 2) return ((uint64_t)n->length << 32) | (uint64_t)n->function;
    if (i == 3) return ((uint64_t)n->count << 32) | (uint64_t)n->start;
    return (i == 0 && n->kind != BBP_NODE_REGEXP) ? n->value : n->namespace_value;
}

static BBP_ALWAYS_INLINE int64_t bbp_number_index(uint64_t v) {
    if (v >= BBP_NUM_LIMIT) return -1;
    double d = bbp_bits_f64(v);
    if (!(d >= 0.0 && d < 2147483648.0)) return -1;
    int64_t idx = (int64_t)d;
    return ((double)idx == d) ? idx : -1;
}

/* Pure read-only IC probe returning {val, charged} by value so callers never
   take &rem / &left / &work_added and never spill loop state across reads. */
static BBP_ALWAYS_INLINE BbpIcRes bbp_read_ic(const BbpCtx *ctx, int64_t site_pc, uint64_t v, int lazy_fn_key) {
    BbpIcRes miss = { BBP_EMPTY_WORD, 0 };
    uint32_t spc = (uint32_t)site_pc;
    uint64_t hi = v >> 32;
    if (__builtin_expect(hi == BBP_OBJECT_HI, 1)) {
        uint32_t o = (uint32_t)v;
        if ((int64_t)o >= ctx->nodes_len) return miss;
        const BbpNode *rec = &ctx->nodes[o];
        int8_t rkind = rec->kind;
        if (__builtin_expect(rkind == BBP_NODE_PROXY, 0)) return miss;
        int is_init = (rec->flags & BBP_FLAG_INIT) != 0;
        int rec_sizes = is_init || rkind == BBP_NODE_KEYLIST || rkind == BBP_NODE_PRIVATE;
        uint32_t key_cnt = rec_sizes ? rec->shape_or_count : rec->small;
        if (__builtin_expect(lazy_fn_key && rkind == BBP_NODE_CLOSURE && key_cnt == 0 && !is_init, 0)) return miss;
        uint32_t shape = rec_sizes ? 0u : rec->shape_or_count;
        uint32_t fam = (rkind == BBP_NODE_OBJECT) ? shape : (shape ^ ((uint32_t)(uint8_t)rkind << 16));
        int64_t mixed = site_pc * 1619LL + (int64_t)fam * 997LL;
        int64_t idx = (mixed ^ (mixed >> 11)) & (BBP_FIELD_SITES - 1);
        const BbpFieldSite *site = &ctx->field_cache[idx];
        if (__builtin_expect(site->site == spc && site->kind == rkind, 1)) {
            uint32_t rcount = (rkind == BBP_NODE_OBJECT && !(rec->flags & BBP_FLAG_INDEXED)) ? 0u : rec->count;
            uint8_t mode = site->mode;
            if (__builtin_expect(mode == BBP_FM_OWN_SHAPE && !is_init && shape == site->shape &&
                                 (rkind != BBP_NODE_OBJECT || rcount == 0), 1)) {
                int local = bbp_inline_slots(rec);
                int64_t si = (int64_t)site->aux;
                uint64_t res;
                if (si < local) {
                    res = bbp_inline_field(rec, (int)si);
                } else {
                    int64_t row = (int64_t)rec->keys + si - local;
                    if (row < 0 || row >= ctx->values_len) return miss;
                    res = ctx->values[row];
                }
                BbpIcRes ok = { (res >> 32) == BBP_ACCESSOR_HI ? BBP_EMPTY_WORD : res, 0 };
                return ok;
            }
            if (mode == BBP_FM_PROTO_VALUE && !is_init && shape == site->shape &&
                site->aux2 == ctx->proto_epoch && (rkind != BBP_NODE_OBJECT || rcount == 0)) {
                uint8_t ext_bits = rec->flags & (uint8_t)(~BBP_FLAG_ALL);
                if (ext_bits != BBP_PARENT_EXT) {
                    int packed = ((rec->flags & BBP_PARENT_MASK) == BBP_PARENT_EXT) && ((rec->flags & BBP_META_OBJ) != 0);
                    uint8_t ltags = packed ? (uint8_t)(BBP_PARENT_OBJ | (rec->flags & BBP_META_MASK)) : ext_bits;
                    uint8_t pbits = ltags & BBP_PARENT_MASK;
                    uint32_t ptag = 4294967295u;
                    if (pbits == BBP_PARENT_OBJ) {
                        ptag = packed ? (rec->link & 65535u) : rec->link;
                    } else if (pbits == BBP_PARENT_NULL) {
                        ptag = 4294967294u;
                    } else if (pbits == BBP_PARENT_IMPL) {
                        if ((ctx->global_val >> 32) != BBP_OBJECT_HI) {
                            ptag = 4294967294u;
                        } else if (rkind != BBP_NODE_CLOSURE) {
                            ptag = (uint32_t)(4294967040LL + (int64_t)rkind);
                        } else {
                            int64_t cfid = (int64_t)rec->function;
                            if (cfid >= 0 && cfid < ctx->functions_len) {
                                const BbpFunction *cf = &ctx->functions[cfid];
                                if (!cf->generator && !cf->asynchronous) {
                                    ptag = (uint32_t)(4294967040LL + (int64_t)BBP_NODE_CLOSURE);
                                }
                            }
                        }
                    }
                    if (site->aux == ptag) {
                        BbpIcRes ok = { site->value, 0 };
                        return ok;
                    }
                }
            }
            if (mode == BBP_FM_OWN_DICT && is_init && site->aux < key_cnt &&
                (rkind != BBP_NODE_OBJECT || rcount == 0)) {
                int64_t row = (int64_t)rec->keys + (int64_t)site->aux;
                if (row >= 0 && row < ctx->properties_len) {
                    const BbpProperty *entry = &ctx->properties[row];
                    if ((entry->key >> 32) == BBP_STRING_HI && (uint32_t)entry->key == site->aux2) {
                        BbpIcRes ok = { (entry->value >> 32) == BBP_ACCESSOR_HI ? BBP_EMPTY_WORD : entry->value, 0 };
                        return ok;
                    }
                }
            }
            if (mode == BBP_FM_ARRAY_LEN) {
                BbpIcRes ok = { bbp_number((double)rec->length), 6 };
                return ok;
            }
        }
        return miss;
    }
    if (hi == BBP_STRING_HI && (ctx->global_val >> 32) == BBP_OBJECT_HI) {
        int64_t mixed = site_pc * 1619LL + (int64_t)0x53545200LL * 997LL;
        int64_t idx = (mixed ^ (mixed >> 11)) & (BBP_FIELD_SITES - 1);
        const BbpFieldSite *site = &ctx->field_cache[idx];
        if (site->site == spc) {
            if (site->mode == BBP_FM_STRING_LEN) {
                uint32_t s = (uint32_t)v;
                if ((int64_t)s < ctx->strings_len) {
                    BbpIcRes ok = { bbp_number((double)ctx->strings[s].len), 6 };
                    return ok;
                }
            }
            if (site->mode == BBP_FM_STRING_PROTO && site->aux2 == ctx->proto_epoch) {
                BbpIcRes ok = { site->value, 0 };
                return ok;
            }
        }
    }
    return miss;
}

/* Capacity-checked zero-copy writes directly inside Goose's pre-sized job slices. */

/* ============================================================================
   Prototype (b1): Computed-goto (&&label) direct-threaded dispatch loop (leaf)
   ============================================================================ */
static __attribute__((noinline)) void bbp_run_threaded(BbpCtx *ctx) {
    int64_t *st = ctx->out;
    const uint64_t *prog = ctx->prog;
    int64_t prog_len = ctx->prog_len;
    uint64_t *locals_base = ctx->locals_base;
    uint64_t *stack_base = ctx->stack_base;
    const uint64_t *consts_base = ctx->consts_base;
    int64_t consts_len = ctx->consts_len;

    int64_t pc = st[0];
    uint64_t *sp = stack_base + st[2];
    int64_t lb = st[3];
    uint64_t *locals = locals_base + lb;
    int64_t ob = st[4];
    int64_t top = st[5];
    int64_t ltop = st[6];
    int64_t fast_depth = st[7];
    int64_t left = st[9];
    int64_t rem = left - st[8];
    int64_t work_added = st[10];
    int64_t work_rem = st[11];
    int64_t captures = st[12];
    int64_t fid = st[13];
    int64_t f_consts = st[14];
    const uint64_t *consts = consts_base + f_consts;
    uint8_t f_strict = (uint8_t)st[15];
    uint8_t named_miss = (uint8_t)st[16];
    int64_t exit_reason = BBP_EXIT_STEP;
    int64_t exit_at = st[1];
    uint64_t w = 0;

    static void *const table[48] = {
        &&L_cold, &&L_const, &&L_const_test, &&L_undef,
        &&L_load, &&L_load_get_named, &&L_load_get_named_store, &&L_load_jump_unless,
        &&L_load_load, &&L_load_const, &&L_store, &&L_pop,
        &&L_dup, &&L_dup_get_named, &&L_dup_get_named_load, &&L_dup_store_pop,
        &&L_dup_and, &&L_dup_or, &&L_dup_present, &&L_dup_nullish,
        &&L_dup2, &&L_dup3, &&L_strict_eq, &&L_strict_eq_ju,
        &&L_strict_eq_not, &&L_strict_eq_not_br, &&L_binary, &&L_unary,
        &&L_numeric2, &&L_not, &&L_not_branch, &&L_jump,
        &&L_jump_unless, &&L_return, &&L_call, &&L_call_method,
        &&L_args_store, &&L_callee, &&L_capture, &&L_capture_read,
        &&L_capture_read_load, &&L_capture_read_const, &&L_capture_pair, &&L_read_cell,
        &&L_get_named, &&L_this, &&L_global, &&L_cold
    };

#define DISPATCH() do { \
    if (__builtin_expect(rem <= 0, 0)) { exit_at = pc - 1; exit_reason = BBP_EXIT_FUEL; goto L_exit; } \
    w = prog[pc++]; \
    rem--; \
    goto *table[w & 0xffu]; \
} while (0)

#define BAIL_STEP() do { pc--; exit_at = pc; rem++; goto L_exit; } while (0)

#define APPLY_IC_CHARGE(ic) do { \
    if (__builtin_expect((ic).charged != 0, 0)) { \
        int64_t _ran = left - rem; \
        if (work_rem - work_added - _ran < (ic).charged) BAIL_STEP(); \
        work_added += (ic).charged; \
        int64_t _wrem = work_rem - work_added; \
        if (left > _wrem) { rem = _wrem - _ran; left = _wrem; } \
    } \
} while (0)

    DISPATCH();

L_cold:
    BAIL_STEP();

L_const: {
    *sp++ = consts[(w >> 8) & 65535u];
    DISPATCH();
}
L_const_test: {
    if (rem >= 3) {
        uint64_t x = sp[-1];
        if ((x >> 32) != BBP_BIGINT_HI) {
            uint64_t d = (w >> 24) & 255u;
            int nullish = (int)(d & 1u);
            int64_t skip = nullish ? 3 : 2;
            sp--; rem -= skip; pc += skip;
            if (((x == BBP_NULL_WORD || x == BBP_UNDEF_WORD) == nullish) && (d & 2u)) {
                pc = (int64_t)(w >> 32);
            }
            DISPATCH();
        }
    }
    *sp++ = consts[(w >> 8) & 65535u];
    DISPATCH();
}
L_undef:
    *sp++ = BBP_UNDEF_WORD;
    DISPATCH();

L_load: {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) { *sp++ = v; DISPATCH(); }
    BAIL_STEP();
}
L_load_get_named: {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
            if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
                APPLY_IC_CHARGE(ic);
                named_miss = 0;
                *sp++ = ic.val; pc++; rem--;
                DISPATCH();
            }
            BAIL_STEP();
        }
        *sp++ = v; DISPATCH();
    }
    if ((w & BBP_PACK_LEN_KEY) != 0 && rem > 0) {
        int64_t ran_now = left - rem;
        if (work_rem - work_added - ran_now >= 7) {
            *sp++ = bbp_number((double)ctx->frames[top].argument_count);
            pc++; rem--; work_added += 6;
            int64_t wrem = work_rem - work_added;
            if (left > wrem) { rem = wrem - (ran_now + 1); left = wrem; }
            DISPATCH();
        }
    }
    BAIL_STEP();
}
L_load_get_named_store: {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
            if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
                APPLY_IC_CHARGE(ic);
                named_miss = 0;
                pc++; rem--;
                if (rem > 0 && ctx->loops_entries[(pc + 1) & 63] != pc + 1) {
                    locals[(w >> 40) & 255u] = ic.val;
                    pc++; rem--;
                    DISPATCH();
                }
                *sp++ = ic.val; DISPATCH();
            }
            BAIL_STEP();
        }
        *sp++ = v; DISPATCH();
    }
    if ((w & BBP_PACK_LEN_KEY) != 0 && rem > 0) {
        int64_t ran_now = left - rem;
        if (work_rem - work_added - ran_now >= 7) {
            uint64_t n = bbp_number((double)ctx->frames[top].argument_count);
            pc++; rem--; work_added += 6;
            int64_t wrem = work_rem - work_added;
            if (left > wrem) { rem = wrem - (ran_now + 1); left = wrem; }
            if (rem > 0 && ctx->loops_entries[(pc + 1) & 63] != pc + 1) {
                locals[(w >> 40) & 255u] = n;
                pc++; rem--;
                DISPATCH();
            }
            *sp++ = n; DISPATCH();
        }
    }
    BAIL_STEP();
}
L_load_jump_unless: {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            rem--;
            pc = bbp_truthy(ctx->strings, ctx->strings_len, v) ? (pc + 1) : (int64_t)(w >> 32);
            DISPATCH();
        }
        *sp++ = v; DISPATCH();
    }
    BAIL_STEP();
}
L_load_load: {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            uint64_t y = locals[(w >> 24) & 65535u];
            if (__builtin_expect(y != BBP_EMPTY_WORD, 1)) {
                sp[0] = v; sp[1] = y; sp += 2; pc++; rem--;
                DISPATCH();
            }
        }
        *sp++ = v; DISPATCH();
    }
    if ((w & BBP_PACK_GET_INDEXED_NXT) != 0 && rem >= 2) {
        int64_t idx = bbp_number_index(locals[(w >> 24) & 65535u]);
        if (idx >= 0 && idx < ctx->frames[top].argument_count) {
            int64_t off = (int64_t)ctx->functions[fid].locals + idx;
            if (lb + off < ltop) {
                *sp++ = locals[off];
                pc += 2; rem -= 2;
                DISPATCH();
            }
        }
    }
    BAIL_STEP();
}
L_load_const: {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            sp[0] = v; sp[1] = consts[(w >> 24) & 65535u]; sp += 2; pc++; rem--;
            DISPATCH();
        }
        *sp++ = v; DISPATCH();
    }
    if ((w & BBP_PACK_GET_INDEXED_NXT) != 0 && rem >= 2) {
        int64_t idx = bbp_number_index(consts[(w >> 24) & 65535u]);
        if (idx >= 0 && idx < ctx->frames[top].argument_count) {
            int64_t off = (int64_t)ctx->functions[fid].locals + idx;
            if (lb + off < ltop) {
                *sp++ = locals[off];
                pc += 2; rem -= 2;
                DISPATCH();
            }
        }
    }
    BAIL_STEP();
}
L_store: {
    locals[(w >> 8) & 65535u] = *--sp;
    if (__builtin_expect(ctx->loops_entries[pc & 63] == pc && ctx->memo_blocked < 0 &&
                         (sp - stack_base) == ob && rem >= 256, 0)) {
        exit_at = pc - 1;
        exit_reason = BBP_EXIT_LOOPENTRY;
        goto L_exit;
    }
    DISPATCH();
}
L_pop:
    sp--;
    DISPATCH();

L_dup: {
    uint64_t v = sp[-1];
    *sp++ = v;
    DISPATCH();
}
L_dup_get_named: {
    uint64_t v = sp[-1];
    if (rem > 0) {
        BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
        if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
            APPLY_IC_CHARGE(ic);
            named_miss = 0; *sp++ = ic.val; pc++; rem--;
            DISPATCH();
        }
        BAIL_STEP();
    }
    *sp++ = v; DISPATCH();
}
L_dup_get_named_load: {
    uint64_t v = sp[-1];
    if (rem > 0) {
        BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
        if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
            APPLY_IC_CHARGE(ic);
            named_miss = 0; pc++; rem--;
            if (rem > 0) {
                uint64_t first = locals[(w >> 8) & 65535u];
                if (first != BBP_EMPTY_WORD) {
                    sp[0] = ic.val; sp[1] = first; sp += 2; pc++; rem--;
                    DISPATCH();
                }
            }
            *sp++ = ic.val; DISPATCH();
        }
        BAIL_STEP();
    }
    *sp++ = v; DISPATCH();
}
L_dup_store_pop: {
    if (rem >= 2) {
        locals[(w >> 8) & 65535u] = *--sp;
        pc += 2; rem -= 2;
        DISPATCH();
    }
    uint64_t v = sp[-1]; *sp++ = v; DISPATCH();
}
L_dup_and: {
    uint64_t v = sp[-1];
    if (rem >= 5) {
        rem--;
        if (!bbp_truthy(ctx->strings, ctx->strings_len, v)) { pc = (int64_t)(w >> 32); }
        else { pc++; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        DISPATCH();
    }
    *sp++ = v; DISPATCH();
}
L_dup_or: {
    uint64_t v = sp[-1];
    if (rem >= 5) {
        rem -= 2;
        if (bbp_truthy(ctx->strings, ctx->strings_len, v)) { pc = (int64_t)(w >> 32); }
        else { pc += 2; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        DISPATCH();
    }
    *sp++ = v; DISPATCH();
}
L_dup_present: {
    uint64_t v = sp[-1];
    if (rem >= 5 && (v >> 32) != BBP_BIGINT_HI) {
        rem -= 3;
        if (!(v == BBP_NULL_WORD || v == BBP_UNDEF_WORD)) { pc = (int64_t)(w >> 32); }
        else { pc += 3; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        DISPATCH();
    }
    *sp++ = v; DISPATCH();
}
L_dup_nullish: {
    uint64_t v = sp[-1];
    if (rem >= 5 && (v >> 32) != BBP_BIGINT_HI) {
        rem -= 4;
        if (v == BBP_NULL_WORD || v == BBP_UNDEF_WORD) { pc = (int64_t)(w >> 32); }
        else { pc += 4; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        DISPATCH();
    }
    *sp++ = v; DISPATCH();
}
L_dup2: {
    uint64_t a = sp[-2], b = sp[-1];
    sp[0] = a; sp[1] = b; sp += 2;
    DISPATCH();
}
L_dup3: {
    uint64_t a = sp[-3], b = sp[-2], c = sp[-1];
    sp[0] = a; sp[1] = b; sp[2] = c; sp += 3;
    DISPATCH();
}
L_strict_eq: {
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) BAIL_STEP();
    sp--; sp[-1] = bbp_bool(r == 1);
    DISPATCH();
}
L_strict_eq_ju: {
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) BAIL_STEP();
    sp -= 2;
    if (rem > 0) { rem--; pc = (r == 1) ? (pc + 1) : (int64_t)(w >> 32); }
    else { *sp++ = bbp_bool(r == 1); }
    DISPATCH();
}
L_strict_eq_not: {
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) BAIL_STEP();
    sp--;
    if (rem > 0) { pc++; rem--; sp[-1] = bbp_bool(r == 0); }
    else { sp[-1] = bbp_bool(r == 1); }
    DISPATCH();
}
L_strict_eq_not_br: {
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) BAIL_STEP();
    sp -= 2;
    if (rem > 0) {
        pc++; rem--;
        if (rem > 0) { pc = (r == 1) ? (int64_t)(w >> 32) : (pc + 1); rem--; }
        else { *sp++ = bbp_bool(r == 0); }
    } else { *sp++ = bbp_bool(r == 1); }
    DISPATCH();
}
L_binary: {
    int bop = (int)((w >> 8) & 255u);
    uint64_t x = sp[-2], y = sp[-1];
    if (__builtin_expect(x < BBP_NUM_LIMIT && y < BBP_NUM_LIMIT, 1)) {
        uint64_t res = bbp_arithmetic_fast(bop, bbp_bits_f64(x), bbp_bits_f64(y));
        if (__builtin_expect(res != BBP_EMPTY_WORD, 1)) {
            sp--; sp[-1] = res;
            DISPATCH();
        }
        BAIL_STEP();
    }
    if (bop == BBP_OP_LOOSEEQ &&
        (x == BBP_NULL_WORD || x == BBP_UNDEF_WORD || y == BBP_NULL_WORD || y == BBP_UNDEF_WORD) &&
        (x >> 32) != BBP_BIGINT_HI && (y >> 32) != BBP_BIGINT_HI) {
        sp--; sp[-1] = bbp_bool((x == BBP_NULL_WORD || x == BBP_UNDEF_WORD) && (y == BBP_NULL_WORD || y == BBP_UNDEF_WORD));
        DISPATCH();
    }
    BAIL_STEP();
}
L_unary: {
    uint64_t v = sp[-1];
    if (__builtin_expect(v < BBP_NUM_LIMIT, 1)) {
        uint64_t res = bbp_unary_fast((int)((w >> 8) & 255u), bbp_bits_f64(v));
        if (__builtin_expect(res != BBP_EMPTY_WORD, 1)) {
            sp[-1] = res;
            DISPATCH();
        }
    }
    BAIL_STEP();
}
L_numeric2:
    if (sp[-1] < BBP_NUM_LIMIT && sp[-2] < BBP_NUM_LIMIT) DISPATCH();
    BAIL_STEP();

L_not:
    sp[-1] = bbp_bool(!bbp_truthy(ctx->strings, ctx->strings_len, sp[-1]));
    DISPATCH();

L_not_branch: {
    uint64_t v = *--sp;
    if (rem > 0) { pc = bbp_truthy(ctx->strings, ctx->strings_len, v) ? (int64_t)(w >> 32) : (pc + 1); rem--; }
    else { *sp++ = bbp_bool(!bbp_truthy(ctx->strings, ctx->strings_len, v)); }
    DISPATCH();
}
L_jump: {
    int64_t at = pc - 1;
    pc = (int64_t)(w >> 32);
    if (pc < at && (sp - stack_base) == ob && rem >= 256) {
        if (!(ctx->loop_rejected && pc == ctx->loop_header && lb == ctx->loop_base)) {
            exit_at = at; exit_reason = BBP_EXIT_BACKEDGE; goto L_exit;
        }
        if (ctx->fragments_enabled && rem >= ctx->frag_min_steps) {
            if (ctx->jit_sites_len < BBP_FRAG_SITES) { exit_at = at; exit_reason = BBP_EXIT_FRAGMENT; goto L_exit; }
            int64_t site = (pc ^ (pc >> 14)) & (BBP_FRAG_SITES - 1);
            uint16_t route = ctx->jit_sites[site];
            if (route != BBP_CALL_DISABLED) {
                if ((int64_t)route < ctx->frag_warmup) ctx->jit_sites[site] = (uint16_t)(route + 1);
                else { exit_at = at; exit_reason = BBP_EXIT_FRAGMENT; goto L_exit; }
            }
        }
    }
    DISPATCH();
}
L_jump_unless: {
    uint64_t v = *--sp;
    if (!bbp_truthy(ctx->strings, ctx->strings_len, v)) pc = (int64_t)(w >> 32);
    DISPATCH();
}
L_return: {
    if (__builtin_expect(fast_depth > 0 && ctx->handler_top < top, 1)) {
        uint64_t v = *--sp;
        const BbpFrame *caller = &ctx->frames[top - 1];
        int64_t caller_fid = caller->function;
        const BbpFunction *cf = &ctx->functions[caller_fid];
        uint64_t caller_fn = caller->callee;
        int64_t new_cap = 0;
        if (cf->captures != 0 && (caller_fn >> 32) == BBP_OBJECT_HI) {
            new_cap = (int64_t)ctx->nodes[(uint32_t)caller_fn].start;
        }
        ltop = lb;
        sp = stack_base + ob;
        *sp++ = v;
        top--; fast_depth--;
        lb = caller->local_base; locals = locals_base + lb;
        ob = caller->operand_base;
        pc = caller->pc;
        fid = caller_fid;
        f_consts = (int64_t)cf->constants; consts = consts_base + f_consts;
        f_strict = cf->strict;
        captures = new_cap; named_miss = 0;
        if (ctx->fragments_enabled && rem >= ctx->frag_min_steps) {
            if (ctx->jit_sites_len < BBP_FRAG_SITES) { exit_at = pc; exit_reason = BBP_EXIT_FRAGMENT; goto L_exit; }
            int64_t site = (pc ^ (pc >> 14)) & (BBP_FRAG_SITES - 1);
            uint16_t route = ctx->jit_sites[site];
            if (route != BBP_CALL_DISABLED) {
                if ((int64_t)route < ctx->frag_warmup) ctx->jit_sites[site] = (uint16_t)(route + 1);
                else { exit_at = pc; exit_reason = BBP_EXIT_FRAGMENT; goto L_exit; }
            }
        }
        DISPATCH();
    }
    BAIL_STEP();
}
L_call: {
    int64_t argc = (int64_t)((w >> 8) & 65535u);
    int64_t sp_i = (int64_t)(sp - stack_base);
    int64_t base = sp_i - argc - 1;
    uint64_t target = stack_base[base];
    uint64_t receiver = BBP_UNDEF_WORD;
    int64_t first = base + 1;
    int64_t n_argc = argc;
    goto L_do_call;
L_call_method:
    argc = (int64_t)((w >> 8) & 65535u);
    sp_i = (int64_t)(sp - stack_base);
    base = sp_i - argc - 2;
    target = stack_base[base + 1];
    receiver = stack_base[base];
    first = base + 2;
    if ((target >> 32) == BBP_OBJECT_HI) {
        uint32_t cid = (uint32_t)target;
        if ((int64_t)cid < ctx->nodes_len) {
            const BbpNode *cn = &ctx->nodes[cid];
            if (cn->kind == BBP_NODE_BUILTIN && cn->function == ctx->call_builtin_code) {
                target = receiver;
                receiver = argc > 0 ? stack_base[base + 2] : BBP_UNDEF_WORD;
                first = (base + 3 < sp_i) ? (base + 3) : sp_i;
            }
        }
    }
    n_argc = sp_i - first;
L_do_call:
    if ((target >> 32) == BBP_OBJECT_HI) {
        uint32_t tid = (uint32_t)target;
        if ((int64_t)tid < ctx->nodes_len) {
            const BbpNode *tnode = &ctx->nodes[tid];
            if (tnode->kind == BBP_NODE_CLOSURE &&
                ((int64_t)tid >= ctx->intrinsics_len || ctx->intrinsics[tid] == 0)) {
                int64_t callee_fid = (int64_t)tnode->function;
                if (ctx->calls_jit_enabled && rem > 0 && n_argc <= ctx->call_max_args) {
                    if (ctx->jit_route_len < BBP_ROUTE_COUNT) BAIL_STEP();
                    int64_t ridx = callee_fid & (BBP_ROUTE_COUNT - 1);
                    uint16_t route = ctx->jit_route[ridx];
                    if (route != BBP_CALL_DISABLED) {
                        if ((int64_t)route < ctx->call_hot) ctx->jit_route[ridx] = (uint16_t)(route + 1);
                        else BAIL_STEP();
                    }
                }
                int may_memo = (target == ctx->frames[top].callee) && (callee_fid != ctx->memo_blocked) &&
                               (n_argc <= 4) && (n_argc == 0 || bbp_scalar_input(stack_base[first]));
                if (!may_memo && callee_fid < ctx->functions_len && callee_fid < ctx->heights_len &&
                    (callee_fid >= ctx->cold_len || ctx->cold[callee_fid] == 0) &&
                    top + 1 < ctx->max_frames) {
                    const BbpFunction *nf = &ctx->functions[callee_fid];
                    int64_t cost = (int64_t)nf->locals + n_argc;
                    int64_t nheight = (int64_t)ctx->heights[callee_fid];
                    int64_t ran_now = left - rem;
                    if (nf->kind < 2 && nf->count > 0 && (int64_t)nf->start + (int64_t)nf->count <= prog_len &&
                        cost + nheight <= ctx->max_stack - ltop - base &&
                        cost <= work_rem - work_added - ran_now) {
                        if (__builtin_expect(top + 1 >= ctx->frame_cap || ltop + cost > ctx->local_cap ||
                                             base + nheight > ctx->stack_cap, 0)) {
                            pc--; exit_at = pc; rem++; exit_reason = BBP_EXIT_GROW; goto L_exit;
                        }
                        int64_t new_cap = nf->captures != 0 ? (int64_t)tnode->start : 0;
                        ctx->frames[top].pc = pc;
                        work_added += cost;
                        int64_t wrem = work_rem - work_added;
                        if (left > wrem) { left = wrem; rem = wrem - ran_now; }
                        int64_t new_lb = ltop;
                        uint64_t *nloc = locals_base + new_lb;
                        int64_t supplied = n_argc < (int64_t)nf->params ? n_argc : (int64_t)nf->params;
                        int64_t i = 0;
                        for (; i < supplied; i++) nloc[i] = stack_base[first + i];
                        for (; i < (int64_t)nf->locals; i++) {
                            nloc[i] = BBP_UNDEF_WORD;
                            BBP_NO_IDIOM(i);
                        }
                        uint64_t *nargs = nloc + nf->locals;
                        for (int64_t j = 0; j < n_argc; j++) nargs[j] = stack_base[first + j];
                        ltop = new_lb + cost;
                        sp = stack_base + base;
                        top++;
                        BbpFrame *fr = &ctx->frames[top];
                        fr->function = callee_fid;
                        fr->pc = (int64_t)nf->start;
                        fr->local_base = new_lb;
                        fr->operand_base = base;
                        fr->callee = target;
                        fr->receiver = receiver;
                        fr->argument_count = n_argc;
                        fr->input = BBP_UNDEF_WORD;
                        fr->output = BBP_UNDEF_WORD;
                        fr->index = 0;
                        fr->native[0] = 0; fr->native[1] = 0; fr->native[2] = 0; fr->native[3] = 0; fr->native[4] = 0;
                        fast_depth++;
                        lb = new_lb; locals = nloc;
                        ob = base;
                        fid = callee_fid;
                        f_consts = (int64_t)nf->constants; consts = consts_base + f_consts;
                        f_strict = nf->strict;
                        pc = (int64_t)nf->start;
                        captures = new_cap; named_miss = 0;
                        if (ctx->fragments_enabled && rem >= ctx->frag_min_steps) {
                            if (ctx->jit_sites_len < BBP_FRAG_SITES) { exit_at = pc; exit_reason = BBP_EXIT_FRAGMENT; goto L_exit; }
                            int64_t site = (pc ^ (pc >> 14)) & (BBP_FRAG_SITES - 1);
                            uint16_t route = ctx->jit_sites[site];
                            if (route != BBP_CALL_DISABLED) {
                                if ((int64_t)route < ctx->frag_warmup) ctx->jit_sites[site] = (uint16_t)(route + 1);
                                else { exit_at = pc; exit_reason = BBP_EXIT_FRAGMENT; goto L_exit; }
                            }
                        }
                        DISPATCH();
                    }
                }
            }
        }
    }
    BAIL_STEP();
}
L_args_store:
    if (rem > 0) { locals[(w >> 8) & 65535u] = BBP_EMPTY_WORD; rem--; pc++; DISPATCH(); }
    BAIL_STEP();

L_callee:
    *sp++ = ctx->frames[top].callee;
    DISPATCH();

L_capture: {
    int64_t row = captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) BAIL_STEP();
    *sp++ = ctx->values[row];
    DISPATCH();
}
L_capture_read: {
    int64_t row = captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) BAIL_STEP();
    uint64_t v = ctx->values[row];
    if (rem > 0 && (v >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)v;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *b = &ctx->nodes[nid];
            if (b->kind == BBP_NODE_BINDING && (b->flags & BBP_FLAG_INIT)) {
                *sp++ = b->value; pc++; rem--; DISPATCH();
            }
        }
    }
    *sp++ = v; DISPATCH();
}
L_capture_read_load: {
    int64_t row = captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) BAIL_STEP();
    uint64_t v = ctx->values[row];
    if (rem > 0 && (v >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)v;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *b = &ctx->nodes[nid];
            if (b->kind == BBP_NODE_BINDING && (b->flags & BBP_FLAG_INIT)) {
                uint64_t x = b->value; pc++; rem--;
                if (rem > 0) {
                    uint64_t y = locals[(w >> 24) & 65535u];
                    if (y != BBP_EMPTY_WORD) { sp[0] = x; sp[1] = y; sp += 2; pc++; rem--; DISPATCH(); }
                }
                *sp++ = x; DISPATCH();
            }
        }
    }
    *sp++ = v; DISPATCH();
}
L_capture_read_const: {
    int64_t row = captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) BAIL_STEP();
    uint64_t v = ctx->values[row];
    if (rem > 0 && (v >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)v;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *b = &ctx->nodes[nid];
            if (b->kind == BBP_NODE_BINDING && (b->flags & BBP_FLAG_INIT)) {
                uint64_t x = b->value; pc++; rem--;
                if (rem > 0) {
                    int64_t k = (int64_t)((w >> 24) & 65535u);
                    if (f_consts + k < consts_len) {
                        sp[0] = x; sp[1] = consts[k]; sp += 2; pc++; rem--; DISPATCH();
                    }
                }
                *sp++ = x; DISPATCH();
            }
        }
    }
    *sp++ = v; DISPATCH();
}
L_capture_pair: {
    int64_t row_a = captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row_a >= (uint64_t)ctx->values_len) BAIL_STEP();
    uint64_t v = ctx->values[row_a];
    if (rem > 0) {
        int64_t row_b = captures + (int64_t)((w >> 24) & 65535u);
        if ((uint64_t)row_b < (uint64_t)ctx->values_len) {
            sp[0] = v; sp[1] = ctx->values[row_b]; sp += 2; pc++; rem--; DISPATCH();
        }
    }
    *sp++ = v; DISPATCH();
}
L_read_cell: {
    uint64_t c = sp[-1];
    if ((c >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)c;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *row = &ctx->nodes[nid];
            if (row->kind == BBP_NODE_BINDING && (row->flags & BBP_FLAG_INIT)) {
                sp[-1] = row->value; DISPATCH();
            }
        }
    }
    BAIL_STEP();
}
L_get_named: {
    if (!named_miss) {
        BbpIcRes ic = bbp_read_ic(ctx, pc - 1, sp[-1], (w & BBP_PACK_LAZY_FN_KEY) != 0);
        if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
            APPLY_IC_CHARGE(ic);
            sp[-1] = ic.val; DISPATCH();
        }
    }
    BAIL_STEP();
}
L_this: {
    uint64_t receiver = ctx->frames[top].receiver;
    if ((receiver >> 32) == BBP_OBJECT_HI || !((w >> 8) & 1u) || f_strict) { *sp++ = receiver; DISPATCH(); }
    if (receiver == BBP_UNDEF_WORD || receiver == BBP_NULL_WORD) { *sp++ = ctx->global_val; DISPATCH(); }
    BAIL_STEP();
}
L_global:
    *sp++ = ctx->global_val;
    DISPATCH();

L_exit: {
    int64_t new_sp = (int64_t)(sp - stack_base);
    st[0] = pc;
    st[1] = exit_at;
    st[2] = new_sp;
    st[3] = lb;
    st[4] = ob;
    st[5] = top;
    st[6] = ltop;
    st[7] = fast_depth;
    st[8] = left - rem;
    st[9] = left;
    st[10] = work_added;
    st[12] = captures;
    st[13] = fid;
    st[14] = f_consts;
    st[15] = (int64_t)f_strict;
    st[16] = (int64_t)named_miss;
    st[17] = exit_reason;
}
#undef DISPATCH
#undef BAIL_STEP
#undef APPLY_IC_CHARGE
}

/* ============================================================================
   Prototype (b2): Clang [[clang::musttail]] handler-table dispatch loop (leaf)
   ============================================================================ */
#if defined(__clang__) && (defined(__aarch64__) || defined(__x86_64__))
#define BBP_MUSTTAIL __attribute__((musttail))
#else
#define BBP_MUSTTAIL
#endif

#define BBP_MT_ARGS int64_t pc, uint64_t *sp, uint64_t *locals, const uint64_t *consts, \
                    const uint64_t *prog, int64_t rem, uint64_t w, BbpCtx *ctx

typedef void (*BbpMtHandler)(BBP_MT_ARGS);
static const BbpMtHandler bbp_mt_table[48];

static __attribute__((noinline)) void bbp_mt_exit(int64_t pc, int64_t at, uint64_t *sp, uint64_t *locals,
                                                   int64_t rem, int64_t reason, BbpCtx *ctx) {
    int64_t new_sp = (int64_t)(sp - ctx->stack_base);
    int64_t *st = ctx->out;
    st[0] = pc;
    st[1] = at;
    st[2] = new_sp;
    st[3] = (int64_t)(locals - ctx->locals_base);
    st[4] = ctx->ob;
    st[5] = ctx->top;
    st[6] = ctx->ltop;
    st[7] = ctx->fast_depth;
    st[8] = ctx->left - rem;
    st[9] = ctx->left;
    st[10] = ctx->work_added;
    st[12] = ctx->captures;
    st[13] = ctx->fid;
    st[14] = ctx->f_consts;
    st[15] = (int64_t)ctx->f_strict;
    st[16] = (int64_t)ctx->named_miss;
    st[17] = reason;
}

#define MT_NEXT(npc, nsp, nloc, ncon, nrem) do { \
    int64_t _npc = (npc); \
    int64_t _nrem = (nrem); \
    if (__builtin_expect(_nrem <= 0, 0)) { \
        bbp_mt_exit(_npc, pc - 1, nsp, nloc, _nrem, BBP_EXIT_FUEL, ctx); return; \
    } \
    uint64_t _nw = prog[_npc]; \
    BBP_MUSTTAIL return bbp_mt_table[_nw & 0xffu](_npc + 1, nsp, nloc, ncon, prog, _nrem - 1, _nw, ctx); \
} while (0)

#define MT_BAIL() do { bbp_mt_exit(pc - 1, pc - 1, sp, locals, rem + 1, BBP_EXIT_STEP, ctx); return; } while (0)

#define MT_APPLY_IC_CHARGE(ic) do { \
    if (__builtin_expect((ic).charged != 0, 0)) { \
        int64_t _ran = ctx->left - rem; \
        if (ctx->work_rem - ctx->work_added - _ran < (ic).charged) MT_BAIL(); \
        ctx->work_added += (ic).charged; \
        int64_t _wrem = ctx->work_rem - ctx->work_added; \
        if (ctx->left > _wrem) { rem = _wrem - _ran; ctx->left = _wrem; } \
    } \
} while (0)

static void bbp_mt_cold(BBP_MT_ARGS) { (void)consts; (void)prog; (void)w; MT_BAIL(); }
static void bbp_mt_const(BBP_MT_ARGS) {
    *sp++ = consts[(w >> 8) & 65535u];
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_const_test(BBP_MT_ARGS) {
    if (rem >= 3) {
        uint64_t x = sp[-1];
        if ((x >> 32) != BBP_BIGINT_HI) {
            uint64_t d = (w >> 24) & 255u;
            int nullish = (int)(d & 1u);
            int64_t skip = nullish ? 3 : 2;
            sp--; rem -= skip; pc += skip;
            if (((x == BBP_NULL_WORD || x == BBP_UNDEF_WORD) == nullish) && (d & 2u)) pc = (int64_t)(w >> 32);
            MT_NEXT(pc, sp, locals, consts, rem);
        }
    }
    *sp++ = consts[(w >> 8) & 65535u];
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_undef(BBP_MT_ARGS) {
    (void)w;
    *sp++ = BBP_UNDEF_WORD;
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_load(BBP_MT_ARGS) {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) { *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem); }
    MT_BAIL();
}
static void bbp_mt_load_get_named(BBP_MT_ARGS) {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
            if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
                MT_APPLY_IC_CHARGE(ic);
                ctx->named_miss = 0; *sp++ = ic.val; MT_NEXT(pc + 1, sp, locals, consts, rem - 1);
            }
            MT_BAIL();
        }
        *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
    }
    if ((w & BBP_PACK_LEN_KEY) != 0 && rem > 0) {
        int64_t ran_now = ctx->left - rem;
        if (ctx->work_rem - ctx->work_added - ran_now >= 7) {
            *sp++ = bbp_number((double)ctx->frames[ctx->top].argument_count);
            ctx->work_added += 6;
            int64_t wrem = ctx->work_rem - ctx->work_added;
            int64_t nrem = rem - 1;
            if (ctx->left > wrem) { nrem = wrem - (ran_now + 1); ctx->left = wrem; }
            MT_NEXT(pc + 1, sp, locals, consts, nrem);
        }
    }
    MT_BAIL();
}
static void bbp_mt_load_get_named_store(BBP_MT_ARGS) {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
            if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
                MT_APPLY_IC_CHARGE(ic);
                ctx->named_miss = 0; pc++; rem--;
                if (rem > 0 && ctx->loops_entries[(pc + 1) & 63] != pc + 1) {
                    locals[(w >> 40) & 255u] = ic.val;
                    MT_NEXT(pc + 1, sp, locals, consts, rem - 1);
                }
                *sp++ = ic.val; MT_NEXT(pc, sp, locals, consts, rem);
            }
            MT_BAIL();
        }
        *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
    }
    if ((w & BBP_PACK_LEN_KEY) != 0 && rem > 0) {
        int64_t ran_now = ctx->left - rem;
        if (ctx->work_rem - ctx->work_added - ran_now >= 7) {
            uint64_t n = bbp_number((double)ctx->frames[ctx->top].argument_count);
            pc++; rem--; ctx->work_added += 6;
            int64_t wrem = ctx->work_rem - ctx->work_added;
            if (ctx->left > wrem) { rem = wrem - (ran_now + 1); ctx->left = wrem; }
            if (rem > 0 && ctx->loops_entries[(pc + 1) & 63] != pc + 1) {
                locals[(w >> 40) & 255u] = n;
                MT_NEXT(pc + 1, sp, locals, consts, rem - 1);
            }
            *sp++ = n; MT_NEXT(pc, sp, locals, consts, rem);
        }
    }
    MT_BAIL();
}
static void bbp_mt_load_ju(BBP_MT_ARGS) {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            int64_t npc = bbp_truthy(ctx->strings, ctx->strings_len, v) ? (pc + 1) : (int64_t)(w >> 32);
            MT_NEXT(npc, sp, locals, consts, rem - 1);
        }
        *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
    }
    MT_BAIL();
}
static void bbp_mt_load_load(BBP_MT_ARGS) {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            uint64_t y = locals[(w >> 24) & 65535u];
            if (__builtin_expect(y != BBP_EMPTY_WORD, 1)) {
                sp[0] = v; sp[1] = y; MT_NEXT(pc + 1, sp + 2, locals, consts, rem - 1);
            }
        }
        *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
    }
    if ((w & BBP_PACK_GET_INDEXED_NXT) != 0 && rem >= 2) {
        int64_t idx = bbp_number_index(locals[(w >> 24) & 65535u]);
        if (idx >= 0 && idx < ctx->frames[ctx->top].argument_count) {
            int64_t off = (int64_t)ctx->functions[ctx->fid].locals + idx;
            if ((int64_t)(locals - ctx->locals_base) + off < ctx->ltop) {
                *sp++ = locals[off];
                MT_NEXT(pc + 2, sp, locals, consts, rem - 2);
            }
        }
    }
    MT_BAIL();
}
static void bbp_mt_load_const(BBP_MT_ARGS) {
    uint64_t v = locals[(w >> 8) & 65535u];
    if (__builtin_expect(v != BBP_EMPTY_WORD, 1)) {
        if (rem > 0) {
            sp[0] = v; sp[1] = consts[(w >> 24) & 65535u]; MT_NEXT(pc + 1, sp + 2, locals, consts, rem - 1);
        }
        *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
    }
    if ((w & BBP_PACK_GET_INDEXED_NXT) != 0 && rem >= 2) {
        int64_t idx = bbp_number_index(consts[(w >> 24) & 65535u]);
        if (idx >= 0 && idx < ctx->frames[ctx->top].argument_count) {
            int64_t off = (int64_t)ctx->functions[ctx->fid].locals + idx;
            if ((int64_t)(locals - ctx->locals_base) + off < ctx->ltop) {
                *sp++ = locals[off];
                MT_NEXT(pc + 2, sp, locals, consts, rem - 2);
            }
        }
    }
    MT_BAIL();
}
static void bbp_mt_store(BBP_MT_ARGS) {
    locals[(w >> 8) & 65535u] = *--sp;
    if (__builtin_expect(ctx->loops_entries[pc & 63] == pc && ctx->memo_blocked < 0 &&
                         (sp - ctx->stack_base) == ctx->ob && rem >= 256, 0)) {
        bbp_mt_exit(pc, pc - 1, sp, locals, rem, BBP_EXIT_LOOPENTRY, ctx); return;
    }
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_pop(BBP_MT_ARGS) { (void)w; MT_NEXT(pc, sp - 1, locals, consts, rem); }
static void bbp_mt_dup(BBP_MT_ARGS) { (void)w; *sp = sp[-1]; MT_NEXT(pc, sp + 1, locals, consts, rem); }
static void bbp_mt_dup_get_named(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (rem > 0) {
        BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
        if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
            MT_APPLY_IC_CHARGE(ic);
            ctx->named_miss = 0; *sp++ = ic.val; MT_NEXT(pc + 1, sp, locals, consts, rem - 1);
        }
        MT_BAIL();
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_dup_get_named_load(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (rem > 0) {
        BbpIcRes ic = bbp_read_ic(ctx, pc, v, (w & BBP_PACK_LAZY_FN_KEY) != 0);
        if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
            MT_APPLY_IC_CHARGE(ic);
            ctx->named_miss = 0; pc++; rem--;
            if (rem > 0) {
                uint64_t first = locals[(w >> 8) & 65535u];
                if (first != BBP_EMPTY_WORD) { sp[0] = ic.val; sp[1] = first; MT_NEXT(pc + 1, sp + 2, locals, consts, rem - 1); }
            }
            *sp++ = ic.val; MT_NEXT(pc, sp, locals, consts, rem);
        }
        MT_BAIL();
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_dup_store_pop(BBP_MT_ARGS) {
    if (rem >= 2) { locals[(w >> 8) & 65535u] = *--sp; MT_NEXT(pc + 2, sp, locals, consts, rem - 2); }
    *sp = sp[-1]; MT_NEXT(pc, sp + 1, locals, consts, rem);
}
static void bbp_mt_dup_and(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (rem >= 5) {
        rem--;
        if (!bbp_truthy(ctx->strings, ctx->strings_len, v)) pc = (int64_t)(w >> 32);
        else { pc++; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        MT_NEXT(pc, sp, locals, consts, rem);
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_dup_or(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (rem >= 5) {
        rem -= 2;
        if (bbp_truthy(ctx->strings, ctx->strings_len, v)) pc = (int64_t)(w >> 32);
        else { pc += 2; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        MT_NEXT(pc, sp, locals, consts, rem);
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_dup_present(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (rem >= 5 && (v >> 32) != BBP_BIGINT_HI) {
        rem -= 3;
        if (!(v == BBP_NULL_WORD || v == BBP_UNDEF_WORD)) pc = (int64_t)(w >> 32);
        else { pc += 3; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        MT_NEXT(pc, sp, locals, consts, rem);
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_dup_nullish(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (rem >= 5 && (v >> 32) != BBP_BIGINT_HI) {
        rem -= 4;
        if (v == BBP_NULL_WORD || v == BBP_UNDEF_WORD) pc = (int64_t)(w >> 32);
        else { pc += 4; if ((w >> 24) & 1u) { sp--; pc++; rem--; } }
        MT_NEXT(pc, sp, locals, consts, rem);
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_dup2(BBP_MT_ARGS) { (void)w; sp[0] = sp[-2]; sp[1] = sp[-1]; MT_NEXT(pc, sp + 2, locals, consts, rem); }
static void bbp_mt_dup3(BBP_MT_ARGS) { (void)w; sp[0] = sp[-3]; sp[1] = sp[-2]; sp[2] = sp[-1]; MT_NEXT(pc, sp + 3, locals, consts, rem); }
static void bbp_mt_strict_eq(BBP_MT_ARGS) {
    (void)w;
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) MT_BAIL();
    sp--; sp[-1] = bbp_bool(r == 1);
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_strict_eq_ju(BBP_MT_ARGS) {
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) MT_BAIL();
    sp -= 2;
    if (rem > 0) { MT_NEXT((r == 1) ? (pc + 1) : (int64_t)(w >> 32), sp, locals, consts, rem - 1); }
    *sp++ = bbp_bool(r == 1); MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_strict_eq_not(BBP_MT_ARGS) {
    (void)w;
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) MT_BAIL();
    sp--;
    if (rem > 0) { sp[-1] = bbp_bool(r == 0); MT_NEXT(pc + 1, sp, locals, consts, rem - 1); }
    sp[-1] = bbp_bool(r == 1); MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_strict_eq_not_br(BBP_MT_ARGS) {
    int r = bbp_strict_eq(ctx->nodes_len, sp[-2], sp[-1]);
    if (r < 0) MT_BAIL();
    sp -= 2;
    if (rem > 0) {
        pc++; rem--;
        if (rem > 0) { MT_NEXT((r == 1) ? (int64_t)(w >> 32) : (pc + 1), sp, locals, consts, rem - 1); }
        *sp++ = bbp_bool(r == 0); MT_NEXT(pc, sp, locals, consts, rem);
    }
    *sp++ = bbp_bool(r == 1); MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_binary(BBP_MT_ARGS) {
    int bop = (int)((w >> 8) & 255u);
    uint64_t x = sp[-2], y = sp[-1];
    if (__builtin_expect(x < BBP_NUM_LIMIT && y < BBP_NUM_LIMIT, 1)) {
        uint64_t res = bbp_arithmetic_fast(bop, bbp_bits_f64(x), bbp_bits_f64(y));
        if (__builtin_expect(res != BBP_EMPTY_WORD, 1)) {
            sp--; sp[-1] = res;
            MT_NEXT(pc, sp, locals, consts, rem);
        }
        MT_BAIL();
    }
    if (bop == BBP_OP_LOOSEEQ &&
        (x == BBP_NULL_WORD || x == BBP_UNDEF_WORD || y == BBP_NULL_WORD || y == BBP_UNDEF_WORD) &&
        (x >> 32) != BBP_BIGINT_HI && (y >> 32) != BBP_BIGINT_HI) {
        sp--; sp[-1] = bbp_bool((x == BBP_NULL_WORD || x == BBP_UNDEF_WORD) && (y == BBP_NULL_WORD || y == BBP_UNDEF_WORD));
        MT_NEXT(pc, sp, locals, consts, rem);
    }
    MT_BAIL();
}
static void bbp_mt_unary(BBP_MT_ARGS) {
    uint64_t v = sp[-1];
    if (__builtin_expect(v < BBP_NUM_LIMIT, 1)) {
        uint64_t res = bbp_unary_fast((int)((w >> 8) & 255u), bbp_bits_f64(v));
        if (__builtin_expect(res != BBP_EMPTY_WORD, 1)) {
            sp[-1] = res;
            MT_NEXT(pc, sp, locals, consts, rem);
        }
    }
    MT_BAIL();
}
static void bbp_mt_numeric2(BBP_MT_ARGS) {
    (void)w;
    if (sp[-1] < BBP_NUM_LIMIT && sp[-2] < BBP_NUM_LIMIT) MT_NEXT(pc, sp, locals, consts, rem);
    MT_BAIL();
}
static void bbp_mt_not(BBP_MT_ARGS) {
    (void)w;
    sp[-1] = bbp_bool(!bbp_truthy(ctx->strings, ctx->strings_len, sp[-1]));
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_not_branch(BBP_MT_ARGS) {
    uint64_t v = *--sp;
    if (rem > 0) {
        int64_t npc = bbp_truthy(ctx->strings, ctx->strings_len, v) ? (int64_t)(w >> 32) : (pc + 1);
        MT_NEXT(npc, sp, locals, consts, rem - 1);
    }
    *sp++ = bbp_bool(!bbp_truthy(ctx->strings, ctx->strings_len, v));
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_jump(BBP_MT_ARGS) {
    int64_t at = pc - 1;
    int64_t npc = (int64_t)(w >> 32);
    if (npc < at && (sp - ctx->stack_base) == ctx->ob && rem >= 256) {
        int64_t lb = (int64_t)(locals - ctx->locals_base);
        if (!(ctx->loop_rejected && npc == ctx->loop_header && lb == ctx->loop_base)) {
            bbp_mt_exit(npc, at, sp, locals, rem, BBP_EXIT_BACKEDGE, ctx); return;
        }
        if (ctx->fragments_enabled && rem >= ctx->frag_min_steps) {
            if (ctx->jit_sites_len < BBP_FRAG_SITES) { bbp_mt_exit(npc, at, sp, locals, rem, BBP_EXIT_FRAGMENT, ctx); return; }
            int64_t site = (npc ^ (npc >> 14)) & (BBP_FRAG_SITES - 1);
            uint16_t route = ctx->jit_sites[site];
            if (route != BBP_CALL_DISABLED) {
                if ((int64_t)route < ctx->frag_warmup) ctx->jit_sites[site] = (uint16_t)(route + 1);
                else { bbp_mt_exit(npc, at, sp, locals, rem, BBP_EXIT_FRAGMENT, ctx); return; }
            }
        }
    }
    MT_NEXT(npc, sp, locals, consts, rem);
}
static void bbp_mt_jump_unless(BBP_MT_ARGS) {
    uint64_t v = *--sp;
    int64_t npc = bbp_truthy(ctx->strings, ctx->strings_len, v) ? pc : (int64_t)(w >> 32);
    MT_NEXT(npc, sp, locals, consts, rem);
}
static void bbp_mt_return(BBP_MT_ARGS) {
    (void)w;
    if (__builtin_expect(ctx->fast_depth > 0 && ctx->handler_top < ctx->top, 1)) {
        uint64_t v = *--sp;
        const BbpFrame *caller = &ctx->frames[ctx->top - 1];
        int64_t caller_fid = caller->function;
        const BbpFunction *cf = &ctx->functions[caller_fid];
        uint64_t caller_fn = caller->callee;
        int64_t new_cap = 0;
        if (cf->captures != 0 && (caller_fn >> 32) == BBP_OBJECT_HI) {
            new_cap = (int64_t)ctx->nodes[(uint32_t)caller_fn].start;
        }
        ctx->ltop = (int64_t)(locals - ctx->locals_base);
        sp = ctx->stack_base + ctx->ob;
        *sp++ = v;
        ctx->top--; ctx->fast_depth--;
        locals = ctx->locals_base + caller->local_base;
        ctx->ob = caller->operand_base;
        int64_t npc = caller->pc;
        ctx->fid = caller_fid;
        ctx->f_consts = (int64_t)cf->constants;
        consts = ctx->consts_base + ctx->f_consts;
        ctx->f_strict = cf->strict;
        ctx->captures = new_cap; ctx->named_miss = 0;
        if (ctx->fragments_enabled && rem >= ctx->frag_min_steps) {
            if (ctx->jit_sites_len < BBP_FRAG_SITES) { bbp_mt_exit(npc, pc - 1, sp, locals, rem, BBP_EXIT_FRAGMENT, ctx); return; }
            int64_t site = (npc ^ (npc >> 14)) & (BBP_FRAG_SITES - 1);
            uint16_t route = ctx->jit_sites[site];
            if (route != BBP_CALL_DISABLED) {
                if ((int64_t)route < ctx->frag_warmup) ctx->jit_sites[site] = (uint16_t)(route + 1);
                else { bbp_mt_exit(npc, pc - 1, sp, locals, rem, BBP_EXIT_FRAGMENT, ctx); return; }
            }
        }
        MT_NEXT(npc, sp, locals, consts, rem);
    }
    MT_BAIL();
}
#define BBP_MT_CALL_BODY(IS_METHOD) do { \
    int is_method = (IS_METHOD); \
    int64_t argc = (int64_t)((w >> 8) & 65535u); \
    uint64_t *stack_base = ctx->stack_base; \
    int64_t sp_i = (int64_t)(sp - stack_base); \
    int64_t base, first; \
    uint64_t target, receiver; \
    if (!is_method) { \
        base = sp_i - argc - 1; \
        target = stack_base[base]; \
        receiver = BBP_UNDEF_WORD; \
        first = base + 1; \
    } else { \
        base = sp_i - argc - 2; \
        target = stack_base[base + 1]; \
        receiver = stack_base[base]; \
        first = base + 2; \
        if ((target >> 32) == BBP_OBJECT_HI) { \
            uint32_t cid = (uint32_t)target; \
            if ((int64_t)cid < ctx->nodes_len) { \
                const BbpNode *cn = &ctx->nodes[cid]; \
                if (cn->kind == BBP_NODE_BUILTIN && cn->function == ctx->call_builtin_code) { \
                    target = receiver; \
                    receiver = argc > 0 ? stack_base[base + 2] : BBP_UNDEF_WORD; \
                    first = (base + 3 < sp_i) ? (base + 3) : sp_i; \
                } \
            } \
        } \
    } \
    int64_t n_argc = sp_i - first; \
    if ((target >> 32) == BBP_OBJECT_HI) { \
        uint32_t tid = (uint32_t)target; \
        if ((int64_t)tid < ctx->nodes_len) { \
            const BbpNode *tnode = &ctx->nodes[tid]; \
            if (tnode->kind == BBP_NODE_CLOSURE && \
                ((int64_t)tid >= ctx->intrinsics_len || ctx->intrinsics[tid] == 0)) { \
                int64_t callee_fid = (int64_t)tnode->function; \
                if (ctx->calls_jit_enabled && rem > 0 && n_argc <= ctx->call_max_args) { \
                    if (ctx->jit_route_len < BBP_ROUTE_COUNT) MT_BAIL(); \
                    int64_t ridx = callee_fid & (BBP_ROUTE_COUNT - 1); \
                    uint16_t route = ctx->jit_route[ridx]; \
                    if (route != BBP_CALL_DISABLED) { \
                        if ((int64_t)route < ctx->call_hot) ctx->jit_route[ridx] = (uint16_t)(route + 1); \
                        else MT_BAIL(); \
                    } \
                } \
                int may_memo = (target == ctx->frames[ctx->top].callee) && (callee_fid != ctx->memo_blocked) && \
                               (n_argc <= 4) && (n_argc == 0 || bbp_scalar_input(stack_base[first])); \
                if (!may_memo && callee_fid < ctx->functions_len && callee_fid < ctx->heights_len && \
                    (callee_fid >= ctx->cold_len || ctx->cold[callee_fid] == 0) && \
                    ctx->top + 1 < ctx->max_frames) { \
                    const BbpFunction *nf = &ctx->functions[callee_fid]; \
                    int64_t cost = (int64_t)nf->locals + n_argc; \
                    int64_t nheight = (int64_t)ctx->heights[callee_fid]; \
                    int64_t ran_now = ctx->left - rem; \
                    if (nf->kind < 2 && nf->count > 0 && (int64_t)nf->start + (int64_t)nf->count <= ctx->prog_len && \
                        cost + nheight <= ctx->max_stack - ctx->ltop - base && \
                        cost <= ctx->work_rem - ctx->work_added - ran_now) { \
                        if (__builtin_expect(ctx->top + 1 >= ctx->frame_cap || ctx->ltop + cost > ctx->local_cap || \
                                             base + nheight > ctx->stack_cap, 0)) { \
                            bbp_mt_exit(pc - 1, pc - 1, sp, locals, rem + 1, BBP_EXIT_GROW, ctx); return; \
                        } \
                        int64_t new_cap = nf->captures != 0 ? (int64_t)tnode->start : 0; \
                        ctx->frames[ctx->top].pc = pc; \
                        ctx->work_added += cost; \
                        int64_t wrem = ctx->work_rem - ctx->work_added; \
                        if (ctx->left > wrem) { ctx->left = wrem; rem = wrem - ran_now; } \
                        int64_t new_lb = ctx->ltop; \
                        uint64_t *nloc = ctx->locals_base + new_lb; \
                        int64_t supplied = n_argc < (int64_t)nf->params ? n_argc : (int64_t)nf->params; \
                        int64_t i = 0; \
                        for (; i < supplied; i++) nloc[i] = stack_base[first + i]; \
                        for (; i < (int64_t)nf->locals; i++) { \
                            nloc[i] = BBP_UNDEF_WORD; \
                            BBP_NO_IDIOM(i); \
                        } \
                        uint64_t *nargs = nloc + nf->locals; \
                        for (int64_t j = 0; j < n_argc; j++) nargs[j] = stack_base[first + j]; \
                        ctx->ltop = new_lb + cost; \
                        sp = stack_base + base; \
                        ctx->top++; \
                        BbpFrame *fr = &ctx->frames[ctx->top]; \
                        fr->function = callee_fid; \
                        fr->pc = (int64_t)nf->start; \
                        fr->local_base = new_lb; \
                        fr->operand_base = base; \
                        fr->callee = target; \
                        fr->receiver = receiver; \
                        fr->argument_count = n_argc; \
                        fr->input = BBP_UNDEF_WORD; \
                        fr->output = BBP_UNDEF_WORD; \
                        fr->index = 0; \
                        fr->native[0] = 0; fr->native[1] = 0; fr->native[2] = 0; fr->native[3] = 0; fr->native[4] = 0; \
                        ctx->fast_depth++; \
                        locals = nloc; \
                        ctx->ob = base; \
                        ctx->fid = callee_fid; \
                        ctx->f_consts = (int64_t)nf->constants; \
                        consts = ctx->consts_base + ctx->f_consts; \
                        ctx->f_strict = nf->strict; \
                        int64_t npc = (int64_t)nf->start; \
                        ctx->captures = new_cap; ctx->named_miss = 0; \
                        if (ctx->fragments_enabled && rem >= ctx->frag_min_steps) { \
                            if (ctx->jit_sites_len < BBP_FRAG_SITES) { bbp_mt_exit(npc, pc - 1, sp, locals, rem, BBP_EXIT_FRAGMENT, ctx); return; } \
                            int64_t site = (npc ^ (npc >> 14)) & (BBP_FRAG_SITES - 1); \
                            uint16_t route = ctx->jit_sites[site]; \
                            if (route != BBP_CALL_DISABLED) { \
                                if ((int64_t)route < ctx->frag_warmup) ctx->jit_sites[site] = (uint16_t)(route + 1); \
                                else { bbp_mt_exit(npc, pc - 1, sp, locals, rem, BBP_EXIT_FRAGMENT, ctx); return; } \
                            } \
                        } \
                        MT_NEXT(npc, sp, locals, consts, rem); \
                    } \
                } \
            } \
        } \
    } \
    MT_BAIL(); \
} while (0)
static void bbp_mt_call(BBP_MT_ARGS) { BBP_MT_CALL_BODY(0); }
static void bbp_mt_call_method(BBP_MT_ARGS) { BBP_MT_CALL_BODY(1); }
static void bbp_mt_args_store(BBP_MT_ARGS) {
    if (rem > 0) { locals[(w >> 8) & 65535u] = BBP_EMPTY_WORD; MT_NEXT(pc + 1, sp, locals, consts, rem - 1); }
    MT_BAIL();
}
static void bbp_mt_callee(BBP_MT_ARGS) {
    (void)w;
    *sp++ = ctx->frames[ctx->top].callee;
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_capture(BBP_MT_ARGS) {
    int64_t row = ctx->captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) MT_BAIL();
    *sp++ = ctx->values[row];
    MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_capture_read(BBP_MT_ARGS) {
    int64_t row = ctx->captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) MT_BAIL();
    uint64_t v = ctx->values[row];
    if (rem > 0 && (v >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)v;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *b = &ctx->nodes[nid];
            if (b->kind == BBP_NODE_BINDING && (b->flags & BBP_FLAG_INIT)) {
                *sp++ = b->value; MT_NEXT(pc + 1, sp, locals, consts, rem - 1);
            }
        }
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_capture_read_load(BBP_MT_ARGS) {
    int64_t row = ctx->captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) MT_BAIL();
    uint64_t v = ctx->values[row];
    if (rem > 0 && (v >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)v;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *b = &ctx->nodes[nid];
            if (b->kind == BBP_NODE_BINDING && (b->flags & BBP_FLAG_INIT)) {
                uint64_t x = b->value; pc++; rem--;
                if (rem > 0) {
                    uint64_t y = locals[(w >> 24) & 65535u];
                    if (y != BBP_EMPTY_WORD) { sp[0] = x; sp[1] = y; MT_NEXT(pc + 1, sp + 2, locals, consts, rem - 1); }
                }
                *sp++ = x; MT_NEXT(pc, sp, locals, consts, rem);
            }
        }
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_capture_read_const(BBP_MT_ARGS) {
    int64_t row = ctx->captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row >= (uint64_t)ctx->values_len) MT_BAIL();
    uint64_t v = ctx->values[row];
    if (rem > 0 && (v >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)v;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *b = &ctx->nodes[nid];
            if (b->kind == BBP_NODE_BINDING && (b->flags & BBP_FLAG_INIT)) {
                uint64_t x = b->value; pc++; rem--;
                if (rem > 0) {
                    int64_t k = (int64_t)((w >> 24) & 65535u);
                    if (ctx->f_consts + k < ctx->consts_len) {
                        sp[0] = x; sp[1] = consts[k]; MT_NEXT(pc + 1, sp + 2, locals, consts, rem - 1);
                    }
                }
                *sp++ = x; MT_NEXT(pc, sp, locals, consts, rem);
            }
        }
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_capture_pair(BBP_MT_ARGS) {
    int64_t row_a = ctx->captures + (int64_t)((w >> 8) & 65535u);
    if ((uint64_t)row_a >= (uint64_t)ctx->values_len) MT_BAIL();
    uint64_t v = ctx->values[row_a];
    if (rem > 0) {
        int64_t row_b = ctx->captures + (int64_t)((w >> 24) & 65535u);
        if ((uint64_t)row_b < (uint64_t)ctx->values_len) {
            sp[0] = v; sp[1] = ctx->values[row_b]; MT_NEXT(pc + 1, sp + 2, locals, consts, rem - 1);
        }
    }
    *sp++ = v; MT_NEXT(pc, sp, locals, consts, rem);
}
static void bbp_mt_read_cell(BBP_MT_ARGS) {
    (void)w;
    uint64_t c = sp[-1];
    if ((c >> 32) == BBP_OBJECT_HI) {
        uint32_t nid = (uint32_t)c;
        if ((int64_t)nid < ctx->nodes_len) {
            const BbpNode *row = &ctx->nodes[nid];
            if (row->kind == BBP_NODE_BINDING && (row->flags & BBP_FLAG_INIT)) {
                sp[-1] = row->value; MT_NEXT(pc, sp, locals, consts, rem);
            }
        }
    }
    MT_BAIL();
}
static void bbp_mt_get_named(BBP_MT_ARGS) {
    if (!ctx->named_miss) {
        BbpIcRes ic = bbp_read_ic(ctx, pc - 1, sp[-1], (w & BBP_PACK_LAZY_FN_KEY) != 0);
        if (__builtin_expect(ic.val != BBP_EMPTY_WORD, 1)) {
            MT_APPLY_IC_CHARGE(ic);
            sp[-1] = ic.val; MT_NEXT(pc, sp, locals, consts, rem);
        }
    }
    MT_BAIL();
}
static void bbp_mt_this(BBP_MT_ARGS) {
    uint64_t receiver = ctx->frames[ctx->top].receiver;
    if ((receiver >> 32) == BBP_OBJECT_HI || !((w >> 8) & 1u) || ctx->f_strict) { *sp++ = receiver; MT_NEXT(pc, sp, locals, consts, rem); }
    if (receiver == BBP_UNDEF_WORD || receiver == BBP_NULL_WORD) { *sp++ = ctx->global_val; MT_NEXT(pc, sp, locals, consts, rem); }
    MT_BAIL();
}
static void bbp_mt_global(BBP_MT_ARGS) {
    (void)w;
    *sp++ = ctx->global_val;
    MT_NEXT(pc, sp, locals, consts, rem);
}

static const BbpMtHandler bbp_mt_table[48] = {
    bbp_mt_cold, bbp_mt_const, bbp_mt_const_test, bbp_mt_undef,
    bbp_mt_load, bbp_mt_load_get_named, bbp_mt_load_get_named_store, bbp_mt_load_ju,
    bbp_mt_load_load, bbp_mt_load_const, bbp_mt_store, bbp_mt_pop,
    bbp_mt_dup, bbp_mt_dup_get_named, bbp_mt_dup_get_named_load, bbp_mt_dup_store_pop,
    bbp_mt_dup_and, bbp_mt_dup_or, bbp_mt_dup_present, bbp_mt_dup_nullish,
    bbp_mt_dup2, bbp_mt_dup3, bbp_mt_strict_eq, bbp_mt_strict_eq_ju,
    bbp_mt_strict_eq_not, bbp_mt_strict_eq_not_br, bbp_mt_binary, bbp_mt_unary,
    bbp_mt_numeric2, bbp_mt_not, bbp_mt_not_branch, bbp_mt_jump,
    bbp_mt_jump_unless, bbp_mt_return, bbp_mt_call, bbp_mt_call_method,
    bbp_mt_args_store, bbp_mt_callee, bbp_mt_capture, bbp_mt_capture_read,
    bbp_mt_capture_read_load, bbp_mt_capture_read_const, bbp_mt_capture_pair, bbp_mt_read_cell,
    bbp_mt_get_named, bbp_mt_this, bbp_mt_global, bbp_mt_cold
};

static __attribute__((noinline)) void bbp_run_musttail(BbpCtx *ctx) {
    int64_t *st = ctx->out;
    ctx->ob = st[4];
    ctx->top = st[5];
    ctx->ltop = st[6];
    ctx->fast_depth = st[7];
    ctx->left = st[9];
    ctx->work_added = st[10];
    ctx->work_rem = st[11];
    ctx->captures = st[12];
    ctx->fid = st[13];
    ctx->f_consts = st[14];
    ctx->f_strict = (uint8_t)st[15];
    ctx->named_miss = (uint8_t)st[16];
    int64_t pc = st[0];
    int64_t rem = st[9] - st[8];
    if ((uint64_t)pc >= (uint64_t)ctx->prog_len) { st[17] = BBP_EXIT_STEP; return; }
    if (rem <= 0) { st[17] = BBP_EXIT_FUEL; return; }
    uint64_t w = ctx->prog[pc];
    bbp_mt_table[w & 0xffu](pc + 1, ctx->stack_base + st[2], ctx->locals_base + st[3],
                            ctx->consts_base + st[14], ctx->prog, rem - 1, w, ctx);
}

/* Zero-copy entry point called from Goose.
   Operates directly on Goose's pre-sized job.locals, job.operands, and job.frames.
   mode: 2 = computed-goto direct-threaded, 3 = Clang musttail handler table. */
static __attribute__((noinline)) void bbp_dispatch_c(
    gs_i64 mode,
    sl_u64 prog,
    r_u64 locals,
    gs_i64 local_cap,
    r_u64 stack,
    gs_i64 stack_cap,
    r_i64 frames_raw,
    gs_i64 frame_cap,
    sl_u8 consts_bytes,
    gs_i64 consts_len,
    sl_u8 functions_bytes,
    gs_i64 functions_len,
    sl_u32 heights,
    sl_u32 cold,
    sl_u8 nodes_bytes,
    gs_i64 nodes_len,
    sl_u8 values_bytes,
    gs_i64 values_len,
    sl_u8 strings_bytes,
    gs_i64 strings_len,
    sl_u8 properties_bytes,
    gs_i64 properties_len,
    sl_u8 field_cache_bytes,
    sl_u8 intrinsics_bytes,
    gs_i64 intrinsics_len,
    sl_i64 loops_entries,
    sl_u16 jit_sites,
    sl_u16 jit_route,
    r_i64 sw
) {
    if (prog.len <= 0 || field_cache_bytes.len < (int64_t)(BBP_FIELD_SITES * sizeof(BbpFieldSite)) ||
        loops_entries.len < 64 || frame_cap <= sw[5] || local_cap < sw[6] || stack_cap < sw[2] ||
        sw[13] < 0 || sw[13] >= heights.len || sw[4] + (int64_t)((const uint32_t *)heights.data)[sw[13]] > stack_cap) {
        sw[17] = BBP_EXIT_STEP;
        return;
    }
    BbpCtx ctx;
    ctx.prog = (const uint64_t *)prog.data;
    ctx.prog_len = prog.len;
    ctx.locals_base = (uint64_t *)locals;
    ctx.local_cap = local_cap;
    ctx.stack_base = (uint64_t *)stack;
    ctx.stack_cap = stack_cap;
    ctx.frames = (BbpFrame *)(void *)frames_raw;
    ctx.frame_cap = frame_cap;
    ctx.consts_base = (const uint64_t *)consts_bytes.data;
    ctx.consts_len = consts_len;
    ctx.functions = (const BbpFunction *)functions_bytes.data;
    ctx.functions_len = functions_len;
    ctx.heights = (const uint32_t *)heights.data;
    ctx.heights_len = heights.len;
    ctx.cold = (const uint32_t *)cold.data;
    ctx.cold_len = cold.len;
    ctx.nodes = (const BbpNode *)nodes_bytes.data;
    ctx.nodes_len = nodes_len;
    ctx.values = (const uint64_t *)values_bytes.data;
    ctx.values_len = values_len;
    ctx.strings = (const BbpStr *)strings_bytes.data;
    ctx.strings_len = strings_len;
    ctx.properties = (const BbpProperty *)properties_bytes.data;
    ctx.properties_len = properties_len;
    ctx.field_cache = (const BbpFieldSite *)field_cache_bytes.data;
    ctx.intrinsics = (const uint8_t *)intrinsics_bytes.data;
    ctx.intrinsics_len = intrinsics_len;
    ctx.loops_entries = (const int64_t *)loops_entries.data;
    ctx.jit_sites = (uint16_t *)jit_sites.data;
    ctx.jit_sites_len = jit_sites.len;
    ctx.jit_route = (uint16_t *)jit_route.data;
    ctx.jit_route_len = jit_route.len;
    ctx.proto_epoch = (uint32_t)sw[18];
    ctx.call_builtin_code = (uint32_t)sw[19];
    ctx.global_val = (uint64_t)sw[20];
    ctx.handler_top = sw[21];
    ctx.memo_blocked = sw[22];
    ctx.max_frames = sw[23];
    ctx.max_stack = sw[24];
    ctx.loop_header = sw[25];
    ctx.loop_base = sw[26];
    int64_t flags = sw[27];
    ctx.loop_rejected = (uint8_t)(flags & 1);
    ctx.fragments_enabled = (uint8_t)((flags >> 1) & 1);
    ctx.calls_jit_enabled = (uint8_t)((flags >> 2) & 1);
    ctx.frag_min_steps = sw[28];
    ctx.frag_warmup = sw[29];
    ctx.call_hot = sw[30];
    ctx.call_max_args = sw[31];
    ctx.out = (int64_t *)sw;

    if (mode == 3) bbp_run_musttail(&ctx);
    else bbp_run_threaded(&ctx);
}

#endif
