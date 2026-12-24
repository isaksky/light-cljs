// Emitted from crates/big-boy-pants-js/src/cell_owner.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[derive(Clone, PartialEq)]
pub struct Flat {
    pub kind: i64,
    pub number: f64,
    pub identity: i64,
    pub data: bbp_rt::ArenaVec<u8>,
    pub root: i64,
    pub nodes: bbp_rt::ArenaVec<i64>,
}
impl Default for Flat {
    fn default() -> Self {
        Self {
            kind: ((flat_kind__Undefined) as i64),
            number: 0.0f64,
            identity: 0i64,
            data: bbp_rt::ArenaVec::new(),
            root: 0i64,
            nodes: bbp_rt::ArenaVec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Request {
    pub slot: i64,
    pub op: i64,
    pub cell: i64,
    pub flavor: i64,
    pub expected: Flat,
    pub value: Flat,
    pub holder: i64,
    pub failed: bool,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            slot: (((-(1i64))) as i64),
            op: ((cell_op__None) as i64),
            cell: (((-(1i64))) as i64),
            flavor: ((cell_flavor__Atom) as i64),
            expected: Flat { kind: ((flat_kind__Undefined) as i64), number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), },
            value: Flat { kind: ((flat_kind__Undefined) as i64), number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), },
            holder: 0i64,
            failed: false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Answer {
    pub ok: bool,
    pub error: i64,
    pub cell: i64,
    pub value: Flat,
    pub state: i64,
    pub epoch: i64,
}
impl Default for Answer {
    fn default() -> Self {
        Self {
            ok: true,
            error: ((cell_error__None) as i64),
            cell: (((-(1i64))) as i64),
            value: Flat { kind: ((flat_kind__Undefined) as i64), number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), },
            state: ((delay_state__Pending) as i64),
            epoch: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Settled {
    pub cell: i64,
    pub epoch: i64,
}
unsafe impl bbp_rt::Pod for Settled {}
impl Default for Settled {
    fn default() -> Self {
        Self {
            cell: 0i64,
            epoch: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S0 {
}
unsafe impl bbp_rt::Pod for S0 {}
impl Default for S0 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S1 {
}
unsafe impl bbp_rt::Pod for S1 {}
impl Default for S1 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S2 {
}
unsafe impl bbp_rt::Pod for S2 {}
impl Default for S2 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S3 {
}
unsafe impl bbp_rt::Pod for S3 {}
impl Default for S3 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S4 {
}
unsafe impl bbp_rt::Pod for S4 {}
impl Default for S4 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S5 {
}
unsafe impl bbp_rt::Pod for S5 {}
impl Default for S5 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S6 {
}
unsafe impl bbp_rt::Pod for S6 {}
impl Default for S6 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct S7 {
}
unsafe impl bbp_rt::Pod for S7 {}
impl Default for S7 {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Slot {
    pub slot: i64,
}
unsafe impl bbp_rt::Pod for Slot {}
impl Default for Slot {
    fn default() -> Self {
        Self {
            slot: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Halt {
}
unsafe impl bbp_rt::Pod for Halt {}
impl Default for Halt {
    fn default() -> Self {
        Self {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Stats {
    pub cells: i64,
    pub identities: i64,
    pub operations: i64,
    pub conflicts: i64,
    pub waits: i64,
    pub owner_ns: i64,
    pub bytes: i64,
}
unsafe impl bbp_rt::Pod for Stats {}
impl Default for Stats {
    fn default() -> Self {
        Self {
            cells: 0i64,
            identities: 0i64,
            operations: 0i64,
            conflicts: 0i64,
            waits: 0i64,
            owner_ns: 0i64,
            bytes: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Entry {
    pub flavor: i64,
    pub kind: i64,
    pub number: f64,
    pub identity: i64,
    pub start: i64,
    pub len: i64,
    pub ids_start: i64,
    pub ids_len: i64,
    pub root: i64,
    pub state: i64,
    pub holder: i64,
    pub epoch: i64,
    pub waiters: i64,
}
unsafe impl bbp_rt::Pod for Entry {}
impl Default for Entry {
    fn default() -> Self {
        Self {
            flavor: ((cell_flavor__Atom) as i64),
            kind: ((flat_kind__Undefined) as i64),
            number: 0.0f64,
            identity: 0i64,
            start: 0i64,
            len: 0i64,
            ids_start: 0i64,
            ids_len: 0i64,
            root: 0i64,
            state: ((delay_state__Pending) as i64),
            holder: 0i64,
            epoch: 0i64,
            waiters: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct WaitEdge {
    pub holder: i64,
    pub cell: i64,
}
unsafe impl bbp_rt::Pod for WaitEdge {}
impl Default for WaitEdge {
    fn default() -> Self {
        Self {
            holder: 0i64,
            cell: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Store {
    pub entries: bbp_rt::ArenaVec<Entry>,
    pub edges: bbp_rt::ArenaVec<WaitEdge>,
    pub stats: Stats,
    pub held: i64,
    pub next: i64,
    pub limit: i64,
}
impl Default for Store {
    fn default() -> Self {
        Self {
            entries: bbp_rt::ArenaVec::new(),
            edges: bbp_rt::ArenaVec::new(),
            stats: Stats { cells: 0i64, identities: 0i64, operations: 0i64, conflicts: 0i64, waits: 0i64, owner_ns: 0i64, bytes: 0i64, },
            held: 0i64,
            next: 1i64,
            limit: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S0 {
    pub answer: Answer,
    pub marker: S0,
}
impl Default for Reply__S0 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S0::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S1 {
    pub answer: Answer,
    pub marker: S1,
}
impl Default for Reply__S1 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S1::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S2 {
    pub answer: Answer,
    pub marker: S2,
}
impl Default for Reply__S2 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S2::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S3 {
    pub answer: Answer,
    pub marker: S3,
}
impl Default for Reply__S3 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S3::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S4 {
    pub answer: Answer,
    pub marker: S4,
}
impl Default for Reply__S4 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S4::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S5 {
    pub answer: Answer,
    pub marker: S5,
}
impl Default for Reply__S5 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S5::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S6 {
    pub answer: Answer,
    pub marker: S6,
}
impl Default for Reply__S6 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S6::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Reply__S7 {
    pub answer: Answer,
    pub marker: S7,
}
impl Default for Reply__S7 {
    fn default() -> Self {
        Self {
            answer: Answer::default(),
            marker: S7::default(),
        }
    }
}

pub const flat_kind__Undefined: i64 = 0i64;
pub const flat_kind__Null: i64 = 1i64;
pub const flat_kind__Bool: i64 = 2i64;
pub const flat_kind__Number: i64 = 3i64;
pub const flat_kind__String: i64 = 4i64;
pub const flat_kind__Graph: i64 = 5i64;
pub const flat_kind__Thrown: i64 = 6i64;
pub const flat_kind__Callable: i64 = 7i64;
pub const flat_kind__Function: i64 = 8i64;
pub const flat_kind__Keyword: i64 = 9i64;
pub const cell_flavor__Atom: i64 = 0i64;
pub const cell_flavor__Volatile: i64 = 1i64;
pub const cell_flavor__Delay: i64 = 2i64;
pub const cell_op__None: i64 = 0i64;
pub const cell_op__New: i64 = 1i64;
pub const cell_op__Load: i64 = 2i64;
pub const cell_op__Store: i64 = 3i64;
pub const cell_op__CompareAndSet: i64 = 4i64;
pub const cell_op__Force: i64 = 5i64;
pub const cell_op__Settle: i64 = 6i64;
pub const cell_op__Release: i64 = 7i64;
pub const cell_op__Stop: i64 = 9i64;
pub const cell_error__None: i64 = 0i64;
pub const cell_error__Budget: i64 = 1i64;
pub const cell_error__NoCell: i64 = 2i64;
pub const cell_error__Halting: i64 = 3i64;
pub const cell_error__NoOwner: i64 = 4i64;
pub const cell_error__Encode: i64 = 5i64;
pub const cell_error__Cycle: i64 = 6i64;
pub const cell_error__NotClaim: i64 = 7i64;
pub const delay_state__Pending: i64 = 0i64;
pub const delay_state__Claimed: i64 = 1i64;
pub const delay_state__Realized: i64 = 2i64;
pub const delay_state__Failed: i64 = 3i64;
pub const delay_state__Waiting: i64 = 4i64;
pub static enabled: bbp_rt::GlobalCell<bool> = bbp_rt::GlobalCell::new(false);

pub fn exchange(mut r: Request) -> Answer {
    {
        return Answer { ok: false, error: 4i64, cell: -1i64, value: Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, state: 0i64, epoch: 0i64, };
    }
    let mut slot: i64 = -1i64;
    loop {
        let (mut token, mut present) = bbp_rt::queue::qget_timeout::<Slot>(5i64);
        if present {
            slot = token.slot;
            break;
        }
        if halted() {
            return Answer { ok: false, error: 3i64, cell: -1i64, value: Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, state: 0i64, epoch: 0i64, };
        }
    }
    let mut request: Request = bbp_rt::goose_copy(&(r));
    request.slot = slot;
    bbp_rt::goose_assert(bbp_rt::queue::qput(request), 319);
    loop {
        let (mut a, mut present) = receive(slot);
        if present {
            bbp_rt::goose_assert(bbp_rt::queue::qput(Slot { slot: slot, }), 322);
            return a;
        }
        if halted() {
            return Answer { ok: false, error: 3i64, cell: -1i64, value: Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, state: 0i64, epoch: 0i64, };
        }
    }
}

pub fn halted() -> bool {
    let (mut h, mut present) = bbp_rt::queue::qpoll::<Halt>();
    if present {
        bbp_rt::goose_assert(bbp_rt::queue::qput(h), 171);
    }
    return present;
}

pub fn receive(slot: i64) -> (Answer, bool) {
    match slot {
        0i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        1i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        2i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        3i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        4i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        5i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        6i64 => {
            let (mut a, mut p) = take();
            return (a, p);
        },
        _ => {
            let (mut a, mut p) = take();
            return (a, p);
        },
    }
}

pub fn take() -> (Answer, bool) {
    let (mut r, mut present) = bbp_rt::queue::qget_timeout::<Reply__S0>(5i64);
    return (bbp_rt::goose_copy(&(r.answer)), present);
}

