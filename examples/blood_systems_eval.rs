use std::env;
use std::ffi::c_void;
use std::hint::black_box;
use std::ptr;
use std::time::Instant;

const TAG_BASE: u64 = 0xfff0_0001_0000_0000;
const CANON_NAN: u64 = 0x7ff8_0000_0000_0000;
const VAL_UNDEFINED: u64 = 0xfff0_0003_0000_0000;
const VAL_NULL: u64 = 0xfff0_0004_0000_0000;
const TAG_ARRAY: u64 = 0xfff0_0008_0000_0000;
const VAL_FALSE: u64 = 0xfff0_0005_0000_0000;
const VAL_TRUE: u64 = 0xfff0_0005_0000_0001;

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
struct Value {
    word: u64,
}

#[inline(always)]
fn val_number(n: f64) -> Value {
    let bits = n.to_bits();
    Value {
        word: if bits >= TAG_BASE { CANON_NAN } else { bits },
    }
}

#[inline(always)]
fn val_bool(b: bool) -> Value {
    Value {
        word: if b { VAL_TRUE } else { VAL_FALSE },
    }
}

#[inline(always)]
fn val_array(handle: u32) -> Value {
    Value {
        word: TAG_ARRAY | handle as u64,
    }
}

#[inline(always)]
fn val_as_f64(v: Value) -> f64 {
    f64::from_bits(v.word)
}

#[inline(always)]
fn val_is_truthy(v: Value) -> bool {
    if v.word < TAG_BASE {
        let f = f64::from_bits(v.word);
        f != 0.0 && !f.is_nan()
    } else {
        v.word != VAL_FALSE && v.word != VAL_UNDEFINED && v.word != VAL_NULL
    }
}

#[inline(always)]
fn val_array_handle(v: Value) -> usize {
    (v.word & 0xffff_ffff) as usize
}

const OP_HALT: u8 = 0;
const OP_LOAD_CONST: u8 = 1;
const OP_MOV: u8 = 2;
const OP_ADD: u8 = 3;
const OP_SUB: u8 = 4;
const OP_MUL: u8 = 5;
const OP_DIV: u8 = 6;
const OP_LT: u8 = 7;
const OP_LE: u8 = 8;
const OP_EQ: u8 = 9;
const OP_JMP: u8 = 10;
const OP_JMP_IF_FALSE: u8 = 11;
const OP_CALL: u8 = 12;
const OP_RET: u8 = 13;
const OP_NEW_ARRAY: u8 = 14;
const OP_GET_ELEM: u8 = 15;
const OP_SET_ELEM: u8 = 16;
const OP_ADD_IMM: u8 = 17;

#[derive(Clone, Copy)]
struct Ins {
    op: u8,
    dst: u8,
    a: u16,
    b: u16,
    _pad: u16,
}

#[derive(Clone, Copy)]
struct FuncMeta {
    entry_pc: usize,
    _frame_size: usize,
}

struct Program {
    code: Vec<Ins>,
    consts: Vec<Value>,
    funcs: Vec<FuncMeta>,
}

#[derive(Clone, Copy)]
struct CallFrame {
    ret_pc: usize,
    base: usize,
    ret_dst: usize,
}

struct VmResult {
    value: Value,
    ops: u64,
}

#[inline(always)]
fn ins(op: u8, dst: u8, a: u16, b: u16) -> Ins {
    Ins {
        op,
        dst,
        a,
        b,
        _pad: 0,
    }
}

#[inline(never)]
fn run_vm(prog: &Program) -> VmResult {
    let code = prog.code.as_slice();
    let consts = prog.consts.as_slice();
    let funcs = prog.funcs.as_slice();

    let mut regs = vec![Value { word: VAL_UNDEFINED }; 65536];
    let mut frames: Vec<CallFrame> = Vec::with_capacity(4096);
    let mut heap_arrays: Vec<Vec<Value>> = Vec::new();

    let mut pc = funcs[0].entry_pc;
    let mut base = 0usize;
    let mut ops = 0u64;

    loop {
        let inst = code[pc];
        pc += 1;
        ops += 1;
        match inst.op {
            OP_ADD => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_number(val_as_f64(va) + val_as_f64(vb));
            }
            OP_SUB => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_number(val_as_f64(va) - val_as_f64(vb));
            }
            OP_ADD_IMM => {
                let va = regs[base + inst.a as usize];
                let imm = (inst.b as i16) as f64;
                regs[base + inst.dst as usize] = val_number(val_as_f64(va) + imm);
            }
            OP_LT => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_bool(val_as_f64(va) < val_as_f64(vb));
            }
            OP_LE => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_bool(val_as_f64(va) <= val_as_f64(vb));
            }
            OP_JMP_IF_FALSE => {
                if !val_is_truthy(regs[base + inst.dst as usize]) {
                    pc = inst.a as usize;
                }
            }
            OP_JMP => {
                pc = inst.a as usize;
            }
            OP_LOAD_CONST => {
                regs[base + inst.dst as usize] = consts[inst.a as usize];
            }
            OP_MOV => {
                regs[base + inst.dst as usize] = regs[base + inst.a as usize];
            }
            OP_MUL => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_number(val_as_f64(va) * val_as_f64(vb));
            }
            OP_DIV => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_number(val_as_f64(va) / val_as_f64(vb));
            }
            OP_EQ => {
                let va = regs[base + inst.a as usize];
                let vb = regs[base + inst.b as usize];
                regs[base + inst.dst as usize] = val_bool(va.word == vb.word);
            }
            OP_CALL => {
                let callee = funcs[inst.a as usize];
                let new_base = base + inst.b as usize;
                frames.push(CallFrame {
                    ret_pc: pc,
                    base,
                    ret_dst: base + inst.dst as usize,
                });
                base = new_base;
                pc = callee.entry_pc;
            }
            OP_RET => {
                let ret_val = regs[base + inst.dst as usize];
                let Some(frame) = frames.pop() else {
                    return VmResult {
                        value: ret_val,
                        ops,
                    };
                };
                regs[frame.ret_dst] = ret_val;
                base = frame.base;
                pc = frame.ret_pc;
            }
            OP_NEW_ARRAY => {
                let len = val_as_f64(regs[base + inst.a as usize]) as usize;
                let fill = regs[base + inst.b as usize];
                let handle = heap_arrays.len() as u32;
                heap_arrays.push(vec![fill; len]);
                regs[base + inst.dst as usize] = val_array(handle);
            }
            OP_GET_ELEM => {
                let h = val_array_handle(regs[base + inst.a as usize]);
                let idx = val_as_f64(regs[base + inst.b as usize]) as usize;
                regs[base + inst.dst as usize] = heap_arrays[h][idx];
            }
            OP_SET_ELEM => {
                let h = val_array_handle(regs[base + inst.dst as usize]);
                let idx = val_as_f64(regs[base + inst.a as usize]) as usize;
                let v = regs[base + inst.b as usize];
                heap_arrays[h][idx] = v;
            }
            OP_HALT => {
                return VmResult {
                    value: regs[base + inst.dst as usize],
                    ops,
                };
            }
            _ => unreachable!(),
        }
    }
}

fn build_fib_program(n: f64) -> Program {
    Program {
        consts: vec![val_number(n), val_number(2.0)],
        code: vec![
            ins(OP_LOAD_CONST, 1, 0, 0),
            ins(OP_CALL, 0, 1, 1),
            ins(OP_HALT, 0, 0, 0),
            ins(OP_LOAD_CONST, 1, 1, 0),
            ins(OP_LT, 2, 0, 1),
            ins(OP_JMP_IF_FALSE, 2, 7, 0),
            ins(OP_RET, 0, 0, 0),
            ins(OP_ADD_IMM, 2, 0, 0xffff),
            ins(OP_CALL, 1, 1, 2),
            ins(OP_ADD_IMM, 3, 0, 0xfffe),
            ins(OP_CALL, 2, 1, 3),
            ins(OP_ADD, 0, 1, 2),
            ins(OP_RET, 0, 0, 0),
        ],
        funcs: vec![
            FuncMeta {
                entry_pc: 0,
                _frame_size: 4,
            },
            FuncMeta {
                entry_pc: 3,
                _frame_size: 4,
            },
        ],
    }
}

fn build_loop_program(n: f64) -> Program {
    Program {
        consts: vec![val_number(0.0), val_number(n), val_number(3.0)],
        code: vec![
            ins(OP_LOAD_CONST, 0, 0, 0),
            ins(OP_LOAD_CONST, 1, 0, 0),
            ins(OP_LOAD_CONST, 2, 1, 0),
            ins(OP_LOAD_CONST, 3, 2, 0),
            ins(OP_LT, 4, 1, 2),
            ins(OP_JMP_IF_FALSE, 4, 11, 0),
            ins(OP_MUL, 5, 1, 3),
            ins(OP_ADD_IMM, 5, 5, 0xffff),
            ins(OP_ADD, 0, 0, 5),
            ins(OP_ADD_IMM, 1, 1, 1),
            ins(OP_JMP, 0, 4, 0),
            ins(OP_HALT, 0, 0, 0),
        ],
        funcs: vec![FuncMeta {
            entry_pc: 0,
            _frame_size: 8,
        }],
    }
}

fn build_sieve_program(limit: f64) -> Program {
    Program {
        consts: vec![
            val_number(limit),
            val_number(1.0),
            val_number(0.0),
            val_number(2.0),
        ],
        code: vec![
            ins(OP_LOAD_CONST, 0, 0, 0),
            ins(OP_LOAD_CONST, 1, 1, 0),
            ins(OP_LOAD_CONST, 2, 2, 0),
            ins(OP_NEW_ARRAY, 3, 0, 1),
            ins(OP_LOAD_CONST, 4, 3, 0),
            ins(OP_MUL, 5, 4, 4),
            ins(OP_LT, 6, 5, 0),
            ins(OP_JMP_IF_FALSE, 6, 18, 0),
            ins(OP_GET_ELEM, 7, 3, 4),
            ins(OP_JMP_IF_FALSE, 7, 16, 0),
            ins(OP_MOV, 8, 5, 0),
            ins(OP_LT, 6, 8, 0),
            ins(OP_JMP_IF_FALSE, 6, 16, 0),
            ins(OP_SET_ELEM, 3, 8, 2),
            ins(OP_ADD, 8, 8, 4),
            ins(OP_JMP, 0, 11, 0),
            ins(OP_ADD_IMM, 4, 4, 1),
            ins(OP_JMP, 0, 5, 0),
            ins(OP_LOAD_CONST, 9, 2, 0),
            ins(OP_LOAD_CONST, 4, 3, 0),
            ins(OP_LT, 6, 4, 0),
            ins(OP_JMP_IF_FALSE, 6, 26, 0),
            ins(OP_GET_ELEM, 7, 3, 4),
            ins(OP_ADD, 9, 9, 7),
            ins(OP_ADD_IMM, 4, 4, 1),
            ins(OP_JMP, 0, 20, 0),
            ins(OP_HALT, 9, 0, 0),
        ],
        funcs: vec![FuncMeta {
            entry_pc: 0,
            _frame_size: 12,
        }],
    }
}

fn bench_vm_workload(name: &str, prog: &Program, rounds: usize) {
    let expected = run_vm(prog);
    let mut times_ns = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t0 = Instant::now();
        let r = run_vm(black_box(prog));
        let dt = t0.elapsed().as_nanos() as u64;
        assert_eq!(r.value, expected.value);
        assert_eq!(r.ops, expected.ops);
        times_ns.push(dt);
    }
    times_ns.sort();
    let med_ns = times_ns[times_ns.len() / 2];
    let med_ms = med_ns as f64 / 1e6;
    let mops_s = expected.ops as f64 / (med_ns as f64 / 1e3);
    println!(
        "rust_vm workload={name} result={} ops={} median_ms={med_ms:.2} mops_s={mops_s:.1}",
        val_as_f64(expected.value) as i64,
        expected.ops
    );
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod jit {
    use super::*;

    unsafe extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: isize,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        fn pthread_jit_write_protect_np(enabled: i32);
        fn sys_icache_invalidate(start: *mut c_void, len: usize);
    }

    #[inline(never)]
    fn rust_f64_dot(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        let mut acc = 0.0f64;
        for i in 0..n {
            acc += a[i] * b[i];
        }
        acc
    }

    pub fn run_jit_demo(n_sum: i64, dot_len: usize, rounds: usize) {
        let page = unsafe {
            mmap(
                ptr::null_mut(),
                16384,
                1 | 2 | 4,
                2 | 0x1000 | 0x0800,
                -1,
                0,
            )
        };
        assert!(!page.is_null() && page as usize != usize::MAX);
        let write_code = |offset: usize, code: &[u32]| -> usize {
            let dst = (page as usize + offset) as *mut u32;
            unsafe {
                pthread_jit_write_protect_np(0);
                ptr::copy_nonoverlapping(code.as_ptr(), dst, code.len());
                pthread_jit_write_protect_np(1);
                sys_icache_invalidate(dst as *mut c_void, code.len() * 4);
            }
            dst as usize
        };

        let add_mul_addr = write_code(0, &[0x9b01_0400, 0xd65f_03c0]);
        let sum_addr = write_code(
            64,
            &[
                0xd280_0001,
                0xd280_0002,
                0xeb00_005f,
                0x5400_008a,
                0x8b02_0021,
                0x9100_0442,
                0x17ff_fffc,
                0xaa01_03e0,
                0xd65f_03c0,
            ],
        );
        let dot_addr = write_code(
            128,
            &[
                0x9e67_03e0,
                0xd280_0003,
                0xeb02_007f,
                0x5400_00ca,
                0xfc63_7801,
                0xfc63_7822,
                0x1f42_0020,
                0x9100_0463,
                0x17ff_fffa,
                0xd65f_03c0,
            ],
        );

        let f_add_mul: extern "C" fn(i64, i64) -> i64 = unsafe { std::mem::transmute(add_mul_addr) };
        let f_sum: extern "C" fn(i64) -> i64 = unsafe { std::mem::transmute(sum_addr) };
        let f_dot: extern "C" fn(*const f64, *const f64, i64) -> f64 =
            unsafe { std::mem::transmute(dot_addr) };

        assert_eq!(f_add_mul(6, 7), 49);
        assert_eq!(f_sum(100), 4950);

        let mut a = Vec::with_capacity(dot_len);
        let mut b = Vec::with_capacity(dot_len);
        for i in 0..dot_len {
            a.push(((i % 17) + 1) as f64 * 0.5);
            b.push(((i % 13) + 1) as f64 * 0.25);
        }
        let expected_dot = rust_f64_dot(&a, &b);
        let jit_dot = f_dot(a.as_ptr(), b.as_ptr(), dot_len as i64);
        assert!((jit_dot - expected_dot).abs() < 1e-4);

        let t0 = Instant::now();
        let mut acc = 0i64;
        for i in 0..10_000_000i64 {
            acc = acc.wrapping_add(black_box(f_add_mul)(i, 3));
        }
        let call_ns = t0.elapsed().as_nanos() as u64;
        black_box(acc);

        let mut sum_times = Vec::with_capacity(rounds);
        let mut sum_val = 0i64;
        for _ in 0..rounds {
            let ts = Instant::now();
            sum_val = black_box(f_sum(black_box(n_sum)));
            sum_times.push(ts.elapsed().as_nanos() as u64);
        }
        sum_times.sort();
        let sum_med_ns = sum_times[sum_times.len() / 2];

        let mut dot_jit_times = Vec::with_capacity(rounds);
        let mut dot_rust_times = Vec::with_capacity(rounds);
        for _ in 0..rounds {
            let tj = Instant::now();
            black_box(f_dot(a.as_ptr(), b.as_ptr(), dot_len as i64));
            dot_jit_times.push(tj.elapsed().as_nanos() as u64);

            let tr = Instant::now();
            black_box(rust_f64_dot(black_box(&a), black_box(&b)));
            dot_rust_times.push(tr.elapsed().as_nanos() as u64);
        }
        dot_jit_times.sort();
        dot_rust_times.sort();

        unsafe {
            munmap(page, 16384);
        }
        println!(
            "rust_jit add_mul_10M_ns={call_ns} sum_val={sum_val} sum_ns={sum_med_ns} dot_val={jit_dot} dot_jit_ns={} dot_rust_ns={}",
            dot_jit_times[dot_jit_times.len() / 2],
            dot_rust_times[dot_rust_times.len() / 2]
        );
    }
}

fn main() {
    let mode = env::args().nth(1).unwrap_or_else(|| "all".to_string());
    if mode == "vm" || mode == "all" {
        bench_vm_workload("fib32", &build_fib_program(32.0), 5);
        bench_vm_workload("loop20m", &build_loop_program(20_000_000.0), 5);
        bench_vm_workload("sieve500k", &build_sieve_program(500_000.0), 5);
    }
    if mode == "jit" || mode == "all" {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        jit::run_jit_demo(100_000_000, 1_000_000, 7);
    }
}
