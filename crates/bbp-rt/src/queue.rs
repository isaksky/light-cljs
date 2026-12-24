//! Minimal typed queue stubs (only referenced by `cell_owner.goose` multi-worker paths).

pub fn qput<T>(_v: T) -> bool {
    crate::ops::goose_abort(b"qput not wired in single-isolate mode")
}

pub fn qget<T>() -> T {
    crate::ops::goose_abort(b"qget not wired in single-isolate mode")
}

pub fn qget_timeout<T: Default>(_ms: i64) -> (T, bool) {
    (T::default(), false)
}

pub fn qpoll<T: Default>() -> (T, bool) {
    (T::default(), false)
}

pub fn qlimit<T>(_n: i64) {}
