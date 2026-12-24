//! Entry point for a fresh BBP child of the native CLI. The Rust compiler
//! never initializes the VM in its own process. The native executable and
//! the library's standalone helper link the same Goose object.
use std::process::ExitCode;

#[cfg(light_rust_bbp)]
pub(super) fn enter() -> Option<ExitCode> {
    None
}

#[cfg(not(light_rust_bbp))]
mod goose_child {
    use std::{
        ffi::{CString, c_char},
        os::unix::ffi::OsStrExt,
        process::ExitCode,
    };

    // `sl_u8` in the header emitted by `goose --standalone --header`.
    // The exported function takes a const slice and never mutates the image.
    #[repr(C, packed)]
    struct Bytes {
        data: *const u8,
        len: i64,
    }
    unsafe extern "C" {
        fn goose_init(argc: i32, argv: *mut *mut c_char);
        fn goose_exit();
        fn bbp_open(image: Bytes, limit: i64, stack: i64);
    }
    const IMAGE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bbp-services.img"));

    pub(super) fn enter() -> Option<ExitCode> {
        let mut args = std::env::args_os();
        let name = args.next()?;
        if args.next().as_deref() != Some(std::ffi::OsStr::new("--bbp-session")) {
            light_cljs::goose_evaluator::enable_native_cli();
            return None;
        }
        let mut args: Vec<_> = args.collect();
        let limits = match args.as_slice() {
            [mode, memory, stack] if mode == "--application" => {
                let parse = |x: &std::ffi::OsString| x.to_str()?.parse::<i64>().ok();
                match (parse(memory), parse(stack)) {
                    (Some(limit), Some(stack)) => Some((limit, stack)),
                    _ => return Some(ExitCode::FAILURE),
                }
            }
            [_, workers]
                if matches!(
                    workers.to_str().and_then(|n| n.parse::<u8>().ok()),
                    Some(1..=8)
                ) =>
            {
                None
            }
            _ => return Some(ExitCode::FAILURE),
        };
        if limits.is_some() {
            args.clear()
        }
        let words: Vec<_> = std::iter::once(name)
            .chain(args)
            .map(|word| CString::new(word.as_bytes()).expect("arguments contain no NUL"))
            .collect();
        let mut argv: Vec<_> = words.iter().map(|s| s.as_ptr().cast_mut()).collect();
        argv.push(std::ptr::null_mut());
        // SAFETY: this path starts in main on the only thread of a new child
        // process. Goose reads argv during initialization. The strings and their
        // pointer table stay alive until goose_exit. The application image is the
        // validated output of this exact build, with static storage.
        unsafe {
            goose_init(words.len() as i32, argv.as_mut_ptr());
            if let Some((limit, stack)) = limits {
                bbp_open(
                    Bytes {
                        data: IMAGE.as_ptr(),
                        len: IMAGE.len() as i64,
                    },
                    limit,
                    stack,
                );
            }
            goose_exit();
        }
        Some(ExitCode::SUCCESS)
    }
}

#[cfg(not(light_rust_bbp))]
pub(super) fn enter() -> Option<ExitCode> {
    goose_child::enter()
}
