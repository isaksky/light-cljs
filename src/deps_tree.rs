//! Deterministic rendering of resolved dependency trees, selected coordinates,
//! and source root origins for CLI inspection (`light-cljs deps`).

use std::{
    collections::BTreeSet,
    fmt::{self, Write as _},
    path::PathBuf,
};

use crate::{
    config_file::BuildMode,
    dependency_graph::{DependencyTreeNode, SelectedLibrary, SelectionReason},
    library_manifest::MavenCoordinate,
    source_deps::{LibrarySourceNote, ResolvedDependencies, SourceRootEntry},
};

/// Optional `light-cljs.edn` context when inspecting a configured project or build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigContext {
    pub path: PathBuf,
    pub build: Option<(String, BuildMode)>,
}

/// Structured report rendered by `light-cljs deps`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DepsInspectionReport {
    /// `light-cljs.edn` context when configuration was consulted.
    pub config: Option<ConfigContext>,
    /// Resolved `deps.edn` graph and coordinates, or `None` when `:deps` is inactive.
    pub resolved: Option<ResolvedDependencies>,
    /// Effective source roots in compiler lookup order together with their origins.
    pub source_roots: Vec<SourceRootEntry>,
    /// Optional explanation when `resolved` is `None`.
    pub inactive_hint: Option<String>,
}

impl DepsInspectionReport {
    /// Render the inspection report as deterministic UTF-8 text.
    pub fn render(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for DepsInspectionReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(config) = &self.config {
            match &config.build {
                Some((id, mode)) => writeln!(
                    f,
                    "Config: {} (build :{id}, {} mode)",
                    config.path.display(),
                    mode.name()
                )?,
                None => writeln!(f, "Config: {}", config.path.display())?,
            }
        }

        if let Some(resolved) = &self.resolved {
            writeln!(f, "Manifest: {}", resolved.root_manifest.display())?;
            if !resolved.active_aliases.is_empty() {
                let aliases: Vec<String> = resolved
                    .active_aliases
                    .iter()
                    .map(|alias| format!(":{alias}"))
                    .collect();
                writeln!(f, "Aliases: {}", aliases.join(", "))?;
            }

            writeln!(f)?;
            writeln!(f, "Dependency tree:")?;
            if resolved.graph.tree.is_empty() {
                writeln!(f, "project (no dependencies)")?;
            } else {
                writeln!(f, "project")?;
                render_tree_children(f, &resolved.graph.tree, "", 0)?;
            }

            if !resolved.graph.unused_overrides.is_empty() {
                writeln!(f)?;
                writeln!(
                    f,
                    "Unused overrides ({}):",
                    resolved.graph.unused_overrides.len()
                )?;
                for (library, coordinate) in &resolved.graph.unused_overrides {
                    writeln!(f, "  {library} {coordinate}")?;
                }
            }

            writeln!(f)?;
            if resolved.graph.libraries.is_empty() {
                writeln!(f, "Selected coordinates: none")?;
            } else {
                let mut sorted: Vec<&SelectedLibrary> = resolved.graph.libraries.iter().collect();
                sorted.sort_by(|left, right| left.library.cmp(&right.library));
                writeln!(f, "Selected coordinates ({}):", sorted.len())?;
                for selected in sorted {
                    let note = resolved.library_notes.get(&selected.library).copied();
                    render_selected_summary(f, selected, note)?;
                }
            }
        } else {
            write!(f, "Deps: inactive")?;
            if let Some(hint) = &self.inactive_hint {
                write!(f, " ({hint})")?;
            }
            writeln!(f)?;
        }

        writeln!(f)?;
        if self.source_roots.is_empty() {
            writeln!(f, "Source roots: none")?;
        } else {
            writeln!(f, "Source roots ({}):", self.source_roots.len())?;
            for (index, entry) in self.source_roots.iter().enumerate() {
                write!(
                    f,
                    "  {}. {} <- {}",
                    index + 1,
                    entry.path.display(),
                    entry.origin
                )?;
                if !entry.also_from.is_empty() {
                    let extras: Vec<String> =
                        entry.also_from.iter().map(ToString::to_string).collect();
                    write!(f, " (also: {})", extras.join(", "))?;
                }
                writeln!(f)?;
            }
        }

        Ok(())
    }
}

fn render_tree_children(
    f: &mut fmt::Formatter<'_>,
    nodes: &[DependencyTreeNode],
    prefix: &str,
    depth: usize,
) -> fmt::Result {
    let last_index = nodes.len().saturating_sub(1);
    for (index, node) in nodes.iter().enumerate() {
        let is_last = index == last_index;
        let connector = if is_last { "└── " } else { "├── " };
        let child_prefix = if is_last {
            format!("{prefix}    ")
        } else {
            format!("{prefix}│   ")
        };

        match node {
            DependencyTreeNode::Selected {
                library,
                declared_coordinate,
                selected_coordinate,
                selection,
                repeated,
                overridden,
                children,
            } => {
                let mut tags: Vec<String> = Vec::new();
                if depth == 0 {
                    match selection {
                        SelectionReason::RootPin => tags.push("root".to_owned()),
                        SelectionReason::OverridePin => {
                            tags.push("root".to_owned());
                            if *overridden {
                                tags.push(format!("override; replaced {declared_coordinate}"));
                            } else {
                                tags.push("override".to_owned());
                            }
                        }
                        SelectionReason::Transitive => {}
                    }
                } else {
                    match selection {
                        SelectionReason::OverridePin => {
                            if *overridden {
                                tags.push(format!("override; replaced {declared_coordinate}"));
                            } else {
                                tags.push("override".to_owned());
                            }
                        }
                        SelectionReason::RootPin => {
                            if *overridden {
                                tags.push(format!("root override; replaced {declared_coordinate}"));
                            }
                        }
                        SelectionReason::Transitive => {}
                    }
                }
                if *repeated {
                    tags.push("repeated".to_owned());
                }

                write!(f, "{prefix}{connector}{library} {selected_coordinate}")?;
                if !tags.is_empty() {
                    write!(f, " [{}]", tags.join("; "))?;
                }
                writeln!(f)?;
                if !children.is_empty() {
                    render_tree_children(f, children, &child_prefix, depth + 1)?;
                }
            }
            DependencyTreeNode::Excluded {
                library,
                coordinate,
                pattern,
                excluded_by,
            } => {
                if pattern == library {
                    writeln!(
                        f,
                        "{prefix}{connector}{library} {coordinate} [excluded by {excluded_by}]"
                    )?;
                } else {
                    writeln!(
                        f,
                        "{prefix}{connector}{library} {coordinate} [excluded ({pattern}) by {excluded_by}]"
                    )?;
                }
            }
            DependencyTreeNode::SkippedPlatform {
                library,
                version,
                scope,
            } => {
                write!(f, "{prefix}{connector}{library}")?;
                if let Some(version) = version {
                    let coord = MavenCoordinate {
                        version: version.clone(),
                    };
                    write!(f, " {coord}")?;
                }
                match scope {
                    Some(scope) => writeln!(f, " [skipped platform ({scope})]")?,
                    None => writeln!(f, " [skipped platform]")?,
                }
            }
        }
    }
    Ok(())
}

fn render_selected_summary(
    f: &mut fmt::Formatter<'_>,
    selected: &SelectedLibrary,
    note: Option<LibrarySourceNote>,
) -> fmt::Result {
    let mut tags: Vec<String> = Vec::new();
    match selected.selection {
        SelectionReason::RootPin => tags.push("root".to_owned()),
        SelectionReason::OverridePin => tags.push("override".to_owned()),
        SelectionReason::Transitive => tags.push("transitive".to_owned()),
    }
    if !selected.displaced.is_empty() {
        let mut displaced_coords: BTreeSet<String> = BTreeSet::new();
        for request in &selected.displaced {
            displaced_coords.insert(request.coordinate.to_string());
        }
        let mut text = String::from("replaced ");
        for (idx, coord) in displaced_coords.iter().enumerate() {
            if idx > 0 {
                text.push_str(", ");
            }
            let _ = write!(text, "{coord}");
        }
        tags.push(text);
    }
    if let Some(note) = note {
        tags.push(note.to_string());
    }
    writeln!(
        f,
        "  {} {} [{}]",
        selected.library,
        selected.coordinate,
        tags.join("; ")
    )
}
