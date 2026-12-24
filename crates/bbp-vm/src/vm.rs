// Emitted from crates/big-boy-pants-js/src/vm.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Value {
    Undefined,
    Null,
    Bool {
        value: bool,
    },
    Number {
        value: f64,
    },
    Object {
        id: i64,
    },
}
unsafe impl bbp_rt::Pod for Value {}
impl bbp_rt::GooseDisplay for Value {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Value::Undefined => b"Value.Undefined",
            Value::Null => b"Value.Null",
            Value::Bool { .. } => b"Value.Bool",
            Value::Number { .. } => b"Value.Number",
            Value::Object { .. } => b"Value.Object",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum LoadError {
    None,
    Limits,
    Empty,
    Unknown,
    Truncated,
    Constant,
    Local,
    Branch,
    Underflow,
    Join,
    Fallthrough,
    ConstantType,
    Version,
}
unsafe impl bbp_rt::Pod for LoadError {}
impl bbp_rt::GooseDisplay for LoadError {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            LoadError::None => b"LoadError.None",
            LoadError::Limits => b"LoadError.Limits",
            LoadError::Empty => b"LoadError.Empty",
            LoadError::Unknown => b"LoadError.Unknown",
            LoadError::Truncated => b"LoadError.Truncated",
            LoadError::Constant => b"LoadError.Constant",
            LoadError::Local => b"LoadError.Local",
            LoadError::Branch => b"LoadError.Branch",
            LoadError::Underflow => b"LoadError.Underflow",
            LoadError::Join => b"LoadError.Join",
            LoadError::Fallthrough => b"LoadError.Fallthrough",
            LoadError::ConstantType => b"LoadError.ConstantType",
            LoadError::Version => b"LoadError.Version",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Status {
    Ready,
    Complete,
    Failed,
}
unsafe impl bbp_rt::Pod for Status {}
impl bbp_rt::GooseDisplay for Status {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Status::Ready => b"Status.Ready",
            Status::Complete => b"Status.Complete",
            Status::Failed => b"Status.Failed",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Fault {
    None,
    UnsupportedOperand,
    ObjectLimit,
    InvalidState,
}
unsafe impl bbp_rt::Pod for Fault {}
impl bbp_rt::GooseDisplay for Fault {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Fault::None => b"Fault.None",
            Fault::UnsupportedOperand => b"Fault.UnsupportedOperand",
            Fault::ObjectLimit => b"Fault.ObjectLimit",
            Fault::InvalidState => b"Fault.InvalidState",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Outcome {
    Yielded,
    Complete,
    Failed,
    Busy,
}
unsafe impl bbp_rt::Pod for Outcome {}
impl bbp_rt::GooseDisplay for Outcome {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Outcome::Yielded => b"Outcome.Yielded",
            Outcome::Complete => b"Outcome.Complete",
            Outcome::Failed => b"Outcome.Failed",
            Outcome::Busy => b"Outcome.Busy",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Instruction {
    pub op: u8,
    pub arg: i64,
    pub offset: i64,
    pub depth: i64,
}
unsafe impl bbp_rt::Pod for Instruction {}
impl Default for Instruction {
    fn default() -> Self {
        Self {
            op: 0u8,
            arg: 0i64,
            offset: 0i64,
            depth: (((-(1i64))) as i64),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Program {
    pub instructions: bbp_rt::ArenaVec<Instruction>,
    pub constants: bbp_rt::ArenaVec<Value>,
    pub locals: i64,
    pub max_stack: i64,
    pub valid: bool,
    pub error: LoadError,
    pub error_offset: i64,
}
impl Default for Program {
    fn default() -> Self {
        Self {
            instructions: bbp_rt::ArenaVec::new(),
            constants: bbp_rt::ArenaVec::new(),
            locals: 0i64,
            max_stack: 0i64,
            valid: false,
            error: LoadError::None,
            error_offset: 0i64,
        }
    }
}

pub struct Job<'a> {
    pub program: &'a Program,
    pub locals: bbp_rt::ArenaVec<Value>,
    pub operands: bbp_rt::ArenaVec<Value>,
    pub effects: bbp_rt::ArenaVec<f64>,
    pub pc: i64,
    pub status: Status,
    pub result: Value,
    pub fault: Fault,
    pub fault_pc: i64,
    pub claimed: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub next_object: i64,
}
unsafe impl bbp_rt::Pod for Session {}
impl Default for Session {
    fn default() -> Self {
        Self {
            next_object: 1i64,
        }
    }
}

pub fn number_binary(op: i64, x: f64, y: f64) -> Value {
    return match op {
        7i64 | 73i64 => Value::Number { value: (x + y), },
        8i64 => Value::Number { value: (x - y), },
        9i64 => Value::Number { value: (x * y), },
        33i64 => Value::Number { value: (x / y), },
        34i64 => Value::Number { value: (x % y), },
        38i64 | 75i64 => Value::Bool { value: (x > y), },
        39i64 | 76i64 => Value::Bool { value: (x <= y), },
        40i64 | 77i64 => Value::Bool { value: (x >= y), },
        _ => Value::Bool { value: (x < y), },
    };
}

