//! Embedded first-party libraries enter the ordinary namespace compiler.
//! Explicit source roots may override a library, exactly like other sources.
pub(crate) fn source(namespace: &str) -> Option<&'static str> {
    Some(match namespace {
        "clojure.string" => include_str!("compiler_libraries/clojure/string.cljs"),
        "clojure.set" => include_str!("compiler_libraries/clojure/set.cljs"),
        "clojure.data" => include_str!("compiler_libraries/clojure/data.cljs"),
        "clojure.walk" => include_str!("compiler_libraries/clojure/walk.cljs"),
        "clojure.zip" => include_str!("compiler_libraries/clojure/zip.cljs"),
        "clojure.template" => include_str!("compiler_libraries/clojure/template.cljs"),
        "cljs.reader" => include_str!("compiler_libraries/cljs/reader.cljs"),
        "cljs.test" => include_str!("compiler_libraries/cljs/test.cljs"),
        "cljs.pprint" => include_str!("compiler_libraries/cljs/pprint.cljs"),
        "clojure.edn" => include_str!("compiler_libraries/clojure/edn.cljs"),
        "light.lazy" => include_str!("compiler_libraries/light/lazy.cljs"),
        "light.build" => include_str!("compiler_libraries/light/build.cljs"),
        "clojure.core.protocols" => include_str!("compiler_libraries/clojure/core/protocols.cljs"),
        "clojure.datafy" => include_str!("compiler_libraries/clojure/datafy.cljs"),
        "cljs.math" => include_str!("compiler_libraries/cljs/math.cljs"),
        _ => return None,
    })
}
