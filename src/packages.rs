//! Optional package loading for CLI builds. Package resolution stays in
//! Node or the project's browser bundler, outside the compiler and its cache.
use light_cljs::dev_build::PackageLoader;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Default)]
pub(crate) enum Packages {
    #[default]
    Host,
    Node,
    Browser(Bundler),
}

#[derive(Clone)]
pub(crate) enum Bundler {
    Esbuild(PathBuf),
}

impl Packages {
    pub fn from_flag(value: std::ffi::OsString) -> Result<Self, String> {
        Self::browser(
            value.to_str().ok_or("--bundler must be valid UTF-8")?,
            Path::new("."),
        )
    }

    pub fn browser(name: &str, project: &Path) -> Result<Self, String> {
        match name {
            "esbuild" => Ok(Self::Browser(Bundler::esbuild(project))),
            _ => Err(format!("unknown bundler {name:?}, expected esbuild")),
        }
    }

    pub fn bundler_name(&self) -> Option<&'static str> {
        match self {
            Self::Browser(Bundler::Esbuild(_)) => Some("esbuild"),
            Self::Host | Self::Node => None,
        }
    }

    /// Called at startup and only on a changed package entry during watch.
    pub fn dev(&self, out: &Path, has_packages: bool) -> io::Result<PackageLoader> {
        if !has_packages {
            return Ok(PackageLoader::Host);
        }
        match self {
            Self::Host => Ok(PackageLoader::Host),
            Self::Node => Ok(PackageLoader::Node),
            Self::Browser(bundler) => {
                // Stage both outputs so a resolution error leaves the running
                // page's vendor script and stylesheet available.
                let staged_css = out.join("light-packages.next.css");
                if staged_css.is_file() {
                    fs::remove_file(&staged_css)?;
                }
                bundler.dev(out)?;
                let css = staged_css.is_file();
                if css {
                    fs::rename(staged_css, out.join("light-packages.css"))?;
                }
                fs::rename(
                    out.join("light-packages.next.mjs"),
                    out.join("light-packages.mjs"),
                )?;
                Ok(PackageLoader::Browser { css })
            }
        }
    }

    pub fn release(&self, out: &Path, entry: &str) -> io::Result<()> {
        match self {
            Self::Browser(bundler) => bundler.release(out, entry),
            Self::Host | Self::Node => Ok(()),
        }
    }
}

impl Bundler {
    fn esbuild(project: &Path) -> Self {
        let executable = env::var_os("ESBUILD")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let local = project.join(if cfg!(windows) {
                    "node_modules/.bin/esbuild.cmd"
                } else {
                    "node_modules/.bin/esbuild"
                });
                if local.is_file() {
                    local
                } else {
                    PathBuf::from("esbuild")
                }
            });
        Self::Esbuild(executable)
    }

    fn dev(&self, out: &Path) -> io::Result<()> {
        match self {
            Self::Esbuild(tool) => run_esbuild(
                tool,
                out,
                "packages.mjs",
                &[
                    "--outfile=light-packages.next.mjs",
                    "--define:process.env.NODE_ENV=\"development\"",
                ],
            ),
        }
    }

    fn release(&self, out: &Path, entry: &str) -> io::Result<()> {
        match self {
            Self::Esbuild(tool) => run_esbuild(
                tool,
                out,
                &format!("{entry}.js"),
                &[
                    "--outdir=bundle",
                    "--splitting",
                    "--minify",
                    "--define:process.env.NODE_ENV=\"production\"",
                ],
            ),
        }
    }
}

fn run_esbuild(tool: &Path, out: &Path, entry: &str, args: &[&str]) -> io::Result<()> {
    let tool = if tool.is_relative() && tool.components().count() > 1 {
        env::current_dir()?.join(tool)
    } else {
        tool.to_owned()
    };
    let result = Command::new(&tool).current_dir(out)
        .arg(format!("./{entry}"))
        .args(["--bundle", "--format=esm", "--platform=browser", "--log-level=warning"])
        .args(args).output().map_err(|e| io::Error::new(e.kind(), format!(
            "cannot run {}: {e}. Install esbuild with npm install -D esbuild or set ESBUILD", tool.display()
        )))?;
    let diagnostics = String::from_utf8_lossy(&result.stderr);
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "esbuild failed for {entry} ({}): {}",
            result.status,
            diagnostics.trim()
        )));
    }
    eprint!("{diagnostics}");
    Ok(())
}
