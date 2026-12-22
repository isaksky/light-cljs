import std;
import os;
import .js_cli;

fn main() {
    let argv = args();
    let sloppy = argv.len == 4 && argv[1] == "--sloppy";
    if argv.len == 4 && argv[1] == "--module" { js_cli::fail(3, "unsupported:module: expected a script"); return; }
    if argv.len != 3 && !sloppy { js_cli::fail(1, "error:usage: js-export [--sloppy | --module] IN.js OUT.gsp"); return; }
    let input = argv[argv.len - 2]; let output = argv[argv.len - 1];
    js_cli::export_image(input, output, sloppy);
}
