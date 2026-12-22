//! Tests of source library manifests (`deps.edn`) and source dependency
//! resolution: one module per concern, linked into a single test binary
//! (`--test source_deps`).

#[path = "../support/temp_dir.rs"]
#[allow(dead_code)]
mod temp_dir;

#[path = "../support/node.rs"]
#[allow(dead_code)]
mod node;

mod aliases;
mod cache_and_watch;
mod cli_activation;
mod compatibility_patch;
mod dependency_graph;
mod deps_tree;
mod documented_examples;
mod git_resolver;
mod jar_extractor;
mod local_resolver;
mod manifest;
mod maven_pom;
mod maven_resolver;
