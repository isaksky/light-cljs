//! `light-cljs deps`: inspect resolved source dependencies, overrides,
//! exclusions, skipped platform coordinates, repeated nodes, and effective
//! source root origins without compiling.

use std::{
    env,
    error::Error,
    ffi::OsString,
    io::{self, Write},
    path::{Path, PathBuf},
};

use light_cljs::{
    config_file::{
        BuildId, BuildMode, ConfigFile, ConfigMerge, FILE_NAME, Setting, Value, ValueKind,
    },
    deps_tree::{ConfigContext, DepsInspectionReport},
    library_manifest::FILE_NAME as DEPS_FILE_NAME,
    source_deps::{
        Activation, DepsConfig, DepsFlag, DepsSourceFlag, ResolveOptions, SourceRootOrigin,
        merge_source_roots_with_origins, resolve_manifest_with_options, select_activation,
    },
};

pub(crate) const USAGE: &str =
    "light-cljs deps [ID] [--mode dev|release] [--config-merge DATA ...] [--source-paths DIR ...] [--deps | --deps-file PATH | --deps-alias ALIAS ... | --no-deps]

Inspect resolved source dependencies, selected coordinates, overrides,
exclusions, skipped platform coordinates, repeated nodes, and effective source
root origins without compiling.

  ID                   Optional build id from light-cljs.edn (with or without
                       leading ':'); inspects that build's effective :deps and
                       :source-paths
  --mode dev|release   Build mode when inspecting a build ID (default: dev)
  --config-merge DATA  Deep-merge an EDN map or file over build ID (repeatable)
  --source-paths DIR   Project source root, repeatable; without ID, skips
                       light-cljs.edn discovery and resolves against cwd
  --deps               Resolve deps.edn (next to light-cljs.edn when configured,
                       or in the current directory otherwise)
  --deps-file PATH     Resolve PATH instead of deps.edn
  --deps-alias ALIAS   Apply root alias ALIAS (:extra-paths, :extra-deps,
                       :override-deps) from deps.edn (repeatable, in order)
  --no-deps            Disable :deps resolution and print only project roots

When light-cljs.edn is present and :deps is not enabled (nor activated on the
CLI), deps.edn is not read. When no light-cljs.edn is found, deps.edn in the
current directory (or --deps-file PATH) is inspected unless --no-deps is given.";

struct DepsCliFlags {
    build_id: Option<String>,
    mode: Option<BuildMode>,
    merges: Vec<String>,
    source_paths: Vec<PathBuf>,
    deps: DepsFlag,
}

fn parse_flags(
    args: impl Iterator<Item = OsString>,
) -> Result<Option<DepsCliFlags>, Box<dyn Error>> {
    let args: Vec<OsString> = args.collect();
    if args
        .iter()
        .take_while(|arg| *arg != "--")
        .any(|arg| matches!(arg.to_str(), Some("--help" | "-h")))
    {
        println!("{USAGE}");
        return Ok(None);
    }

    let mut flags = DepsCliFlags {
        build_id: None,
        mode: None,
        merges: Vec::new(),
        source_paths: Vec::new(),
        deps: DepsFlag::default(),
    };
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let text = arg
            .into_string()
            .map_err(|_| "deps arguments must be valid UTF-8")?;
        match text.as_str() {
            "--mode" => {
                if flags.mode.is_some() {
                    return Err("--mode may only be given once".into());
                }
                let value = iter
                    .next()
                    .ok_or("--mode requires dev or release")?
                    .into_string()
                    .map_err(|_| "--mode must be valid UTF-8")?;
                flags.mode = Some(match value.as_str() {
                    "dev" => BuildMode::Dev,
                    "release" => BuildMode::Release,
                    _ => return Err(format!("--mode expects dev or release, got {value:?}").into()),
                });
            }
            "--config-merge" => {
                let data = iter
                    .next()
                    .ok_or("--config-merge requires EDN text or a file path")?
                    .into_string()
                    .map_err(|_| "--config-merge must be valid UTF-8")?;
                flags.merges.push(data);
            }
            "--source-paths" => {
                let dir = iter.next().ok_or("--source-paths requires a directory")?;
                flags.source_paths.push(PathBuf::from(dir));
            }
            flag if flags.deps.accept(flag, &mut iter)? => {}
            flag if flag.starts_with('-') => {
                if let Some(hint) = crate::removed_flag_replacement(flag) {
                    return Err(format!("{flag} is not a flag of deps ({hint})").into());
                }
                return Err(
                    format!("{flag} is not a flag of deps (see light-cljs deps --help)").into(),
                );
            }
            _ => {
                if flags.build_id.is_some() {
                    return Err(format!(
                        "deps accepts at most one build id, got unexpected argument {text:?}"
                    )
                    .into());
                }
                flags.build_id = Some(text);
            }
        }
    }

    Ok(Some(flags))
}

fn find_build(file: &ConfigFile, path: &Path, typed: &str) -> Result<BuildId, Box<dyn Error>> {
    let name = typed.strip_prefix(':').unwrap_or(typed);
    if let Some(build_id) = file.find_build(name) {
        return Ok(build_id);
    }
    let defined = file
        .builds()
        .iter()
        .map(|build| format!(":{}", build.name()))
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "no build :{name} in {} (defined: {defined})",
        path.display()
    )
    .into())
}

fn config_source_paths(
    file: &ConfigFile,
    config_path: &Path,
    build: Option<String>,
) -> Vec<(PathBuf, SourceRootOrigin)> {
    let values = match file
        .setting(Setting::SourcePaths)
        .map(|value: &Value| &value.kind)
    {
        Some(ValueKind::Vector(values) | ValueKind::Set(values)) => values.as_slice(),
        _ => &[],
    };
    let origin = SourceRootOrigin::ConfigFile {
        path: config_path.to_path_buf(),
        build,
    };
    values
        .iter()
        .filter_map(Value::as_str)
        .map(|root| (file.resolve(Path::new(root)), origin.clone()))
        .collect()
}

fn resolve_report(
    config: Option<ConfigContext>,
    project_roots: Vec<(PathBuf, SourceRootOrigin)>,
    activation: &Activation,
    inactive_hint: Option<String>,
    missing_default_manifest_hint: bool,
) -> Result<DepsInspectionReport, Box<dyn Error>> {
    let (resolved, resolved_entries) = match activation {
        Activation::Off => (None, Vec::new()),
        Activation::Manifest { manifest, aliases } => {
            if missing_default_manifest_hint && !manifest.exists() {
                return Err(format!(
                    "no {DEPS_FILE_NAME} found at {}; create a {DEPS_FILE_NAME} or pass \
                     --deps-file PATH",
                    manifest.display()
                )
                .into());
            }
            let options = ResolveOptions::new().with_aliases(aliases.iter().cloned());
            let resolved = resolve_manifest_with_options(manifest, &options)?;
            let entries = resolved.source_root_entries.clone();
            (Some(resolved), entries)
        }
    };

    let source_roots = merge_source_roots_with_origins(project_roots, resolved_entries);

    Ok(DepsInspectionReport {
        config,
        resolved,
        source_roots,
        inactive_hint,
    })
}

pub(crate) fn run(args: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
    let Some(flags) = parse_flags(args)? else {
        return Ok(());
    };
    let cwd = env::current_dir()?;
    let environment = |name: &str| env::var(name).ok();

    let report = if let Some(typed_id) = &flags.build_id {
        let mode = flags.mode.unwrap_or(BuildMode::Dev);
        let config_path = ConfigFile::discover(&cwd).ok_or_else(|| {
            format!(
                "no {FILE_NAME} in {} or any parent directory; omit the build id to inspect \
                 {DEPS_FILE_NAME} directly",
                cwd.display()
            )
        })?;
        let file = ConfigFile::read(&config_path, &environment).map_err(|err| err.to_string())?;
        let build = find_build(&file, &config_path, typed_id)?;
        let merges = flags
            .merges
            .iter()
            .enumerate()
            .map(|(index, data)| {
                ConfigMerge::parse(index + 1, data, file.project_dir(), &environment)
                    .map_err(|err| err.to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let settings = file
            .settings_before_flags(build, mode, &merges)
            .map_err(|err| err.to_string())?;
        let build_name = settings.name().to_owned();
        let project_roots = if flags.source_paths.is_empty() {
            config_source_paths(&file, &config_path, Some(build_name.clone()))
        } else {
            flags
                .source_paths
                .iter()
                .map(|root| (file.resolve(root), SourceRootOrigin::CliFlag))
                .collect()
        };
        let activation =
            select_activation(&settings.deps_config(), &flags.deps, file.project_dir());
        let inactive_hint = if activation.is_active() {
            None
        } else if flags.deps.is_disabled() {
            Some("disabled by --no-deps".to_owned())
        } else {
            Some(format!(
                "enable :deps for build :{build_name} in {FILE_NAME} or pass --deps, \
                 --deps-file, or --deps-alias"
            ))
        };
        resolve_report(
            Some(ConfigContext {
                path: config_path,
                build: Some((build_name, mode)),
            }),
            project_roots,
            &activation,
            inactive_hint,
            false,
        )?
    } else {
        if flags.mode.is_some() {
            return Err("--mode requires a build id from light-cljs.edn".into());
        }
        if !flags.merges.is_empty() {
            return Err("--config-merge requires a build id from light-cljs.edn".into());
        }

        if !flags.source_paths.is_empty() {
            let project_roots: Vec<(PathBuf, SourceRootOrigin)> = flags
                .source_paths
                .iter()
                .cloned()
                .map(|root| (root, SourceRootOrigin::CliFlag))
                .collect();
            let base_config = if flags.deps.is_disabled() {
                DepsConfig::disabled()
            } else {
                DepsConfig::enabled()
            };
            let activation = select_activation(&base_config, &flags.deps, &cwd);
            let inactive_hint = if activation.is_active() {
                None
            } else {
                Some("disabled by --no-deps".to_owned())
            };
            let missing_default_hint = matches!(flags.deps.source, DepsSourceFlag::Unset);
            resolve_report(
                None,
                project_roots,
                &activation,
                inactive_hint,
                missing_default_hint,
            )?
        } else if let Some(config_path) = ConfigFile::discover(&cwd) {
            let file =
                ConfigFile::read(&config_path, &environment).map_err(|err| err.to_string())?;
            let project_roots = config_source_paths(&file, &config_path, None);
            let activation =
                select_activation(&file.deps_config(), &flags.deps, file.project_dir());
            let inactive_hint = if activation.is_active() {
                None
            } else if flags.deps.is_disabled() {
                Some("disabled by --no-deps".to_owned())
            } else {
                let builds_with_deps: Vec<String> = file
                    .builds()
                    .iter()
                    .filter(|build| {
                        let Some(build_id) = file.find_build(build.name()) else {
                            return false;
                        };
                        file.settings_before_flags(build_id, BuildMode::Dev, &[])
                            .is_ok_and(|settings| settings.deps_config().enabled)
                            || file
                                .settings_before_flags(build_id, BuildMode::Release, &[])
                                .is_ok_and(|settings| settings.deps_config().enabled)
                    })
                    .map(|build| format!(":{}", build.name()))
                    .collect();
                if builds_with_deps.is_empty() {
                    Some(format!(
                        "enable :deps in {FILE_NAME} or pass --deps, --deps-file, or --deps-alias"
                    ))
                } else {
                    Some(format!(
                        "pass a build id ({}) or pass --deps, --deps-file, or --deps-alias",
                        builds_with_deps.join(", ")
                    ))
                }
            };
            resolve_report(
                Some(ConfigContext {
                    path: config_path,
                    build: None,
                }),
                project_roots,
                &activation,
                inactive_hint,
                false,
            )?
        } else {
            let base_config = if flags.deps.is_disabled() {
                DepsConfig::disabled()
            } else {
                DepsConfig::enabled()
            };
            let activation = select_activation(&base_config, &flags.deps, &cwd);
            let inactive_hint = if activation.is_active() {
                None
            } else {
                Some("disabled by --no-deps".to_owned())
            };
            let missing_default_hint = matches!(flags.deps.source, DepsSourceFlag::Unset);
            resolve_report(
                None,
                Vec::new(),
                &activation,
                inactive_hint,
                missing_default_hint,
            )?
        }
    };

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    write!(out, "{report}")?;
    out.flush()?;
    Ok(())
}
