use light_cljs::config_file::FILE_NAME;
use std::{
    error::Error,
    ffi::OsString,
    fs,
    io::{self, Write},
    path::Path,
};

const HELP: &str = "Usage: light-cljs init

Create light-cljs.edn and src/hello/core.cljs in the current directory.
An existing light-cljs.edn leaves the project unchanged. An existing source
file is kept. Run light-cljs watch app to start the development server.";

const CONFIG: &str = r#"{:source-paths ["src"]
 :builds
 {:app
	{:target :esm
	 :modules {:main {:init-fn hello.core/init}}
	 :output-dir "out/release"
	 :dev {:output-dir "out/dev"}}}}
"#;

const SOURCE: &str = r#"(ns hello.core)

(defn greet [name]
	(str "Hello, " name "!"))

(defn init []
	(js/console.log (greet "world")))
"#;

fn create(path: &Path, contents: &str) -> io::Result<bool> {
    match fs::File::create_new(path) {
        Ok(mut file) => {
            file.write_all(contents.as_bytes())?;
            println!("Created {}", path.display());
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && path.is_file() => {
            println!("Kept existing {}", path.display());
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

pub fn run(args: &[OsString]) -> Result<(), Box<dyn Error>> {
    match args {
        [] => {}
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        _ => return Err("init takes no arguments (see init --help)".into()),
    }

    let config = Path::new(FILE_NAME);
    if config.is_file() {
        println!("Kept existing {FILE_NAME}. No files changed.");
        return Ok(());
    }
    if config.symlink_metadata().is_ok() {
        return Err(format!("{FILE_NAME} exists but is not a regular file").into());
    }

    // Write the config last so a blocked source path does not prevent retrying init.
    let source = Path::new("src/hello/core.cljs");
    let created = fs::create_dir_all(source.parent().unwrap())
        .and_then(|()| create(source, SOURCE))
        .map_err(|e| format!("cannot create {}: {e}", source.display()))?;
    create(config, CONFIG).map_err(|e| format!("cannot create {FILE_NAME}: {e}"))?;
    if created {
        println!("Run light-cljs watch app to start the development server.");
    } else {
        println!("Check that :init-fn hello.core/init in {FILE_NAME} matches your entry point.");
    }
    Ok(())
}
