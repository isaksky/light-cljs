use bbp_host::IsolateArena;

fn main() {
    // 512 MiB virtual reservation (demand-paged via mmap; zero RSS until touched).
    let mut arena = IsolateArena::new(512 * 1024 * 1024)
        .expect("bbp_conformance: failed to reserve isolate mmap arena");
    arena.with(|| {
        bbp_vm::conformance::main();
        bbp_rt::os::flush_stdout();
    });
    if std::env::var_os("BBP_ARENA_STATS").is_some() {
        eprintln!("bbp_arena_stats: {:?}", arena.stats());
    }
}
