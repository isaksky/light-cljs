//! Engine-independent services used by compiler macro sessions.
#[cfg(not(any(light_v8, light_bbp)))]
use crate::evaluator::Evaluator;
use crate::evaluator::{EvalError, MacroEvaluator, ValueId};
use std::rc::Rc;

pub(crate) type UnitService = Rc<dyn Fn(&dyn MacroEvaluator, u64) -> Result<String, String>>;
/// A string-to-string service: its answers, errors included, are ordinary
/// strings, so only a panic poisons the session.
pub(crate) type StringService = Rc<dyn Fn(&str) -> String>;
#[cfg(light_bbp)]
pub(crate) type NamespaceProbe = Rc<dyn Fn() -> bool>;
pub(crate) trait CompilerEvaluator: MacroEvaluator {
    /// A data reader exports finite data without a macro call's provenance.
    fn export_data(
        &self,
        _id: ValueId,
        _limits: crate::form_bridge::ConversionLimits,
    ) -> Result<crate::compiler_data::Datum, EvalError> {
        Err(EvalError("this engine does not export reader data".into()))
    }
    fn evaluate_js(&self, expression: &str) -> Result<ValueId, EvalError>;
    /// Create an independent registry of roots in this evaluator's realm.
    fn install_registry(&self) -> Result<(), EvalError> {
        let registry = self.evaluate_js(include_str!("compiler_roots.js"))?;
        self.release(registry)
    }
    fn install_compiler_service(
        self: Rc<Self>,
        name: &str,
        callback: UnitService,
    ) -> Result<(), EvalError>;
    /// Install the global function `name`, which takes one string.
    fn install_string_service(&self, name: &str, callback: StringService) -> Result<(), EvalError>;
    fn install_root_service(
        &self,
        callback: StringService,
        #[cfg(light_bbp)] _empty: NamespaceProbe,
    ) -> Result<(), EvalError> {
        self.install_string_service("__lightRootService", callback)
    }
    /// Install the shared build object with this heap's caller description.
    fn install_build_object(&self, caller: &str) -> Result<(), EvalError> {
        let value = self.evaluate_js(&format!(
            "(globalThis.lightCljsBuild = ({})(globalThis.__lightBuildService, {caller}), null)",
            crate::build_services::BUILD_OBJECT
        ))?;
        self.release(value)
    }
    #[cfg(all(test, light_native))]
    fn number(&self, id: ValueId) -> Result<f64, EvalError>;
    #[cfg(all(test, light_v8))]
    fn v8_heap_limit(&self) -> usize {
        0
    }
    /// The memory the engine took from its build's shared budget beyond
    /// its base ([`crate::evaluator::MemoryPool`]), which it gives back
    /// only when it is destroyed.
    fn headroom_held(&self) -> usize {
        0
    }
    /// Request a full collection between operations (`watch --stats`).
    fn collect_garbage(&self) {}
    /// The values the engine's private registry roots for their `ValueId`s
    /// until they are released: bridge roots the process-wide
    /// [`crate::compile_stats::LiveCounts`] does not see, since they live in
    /// the engine and go with it.
    fn value_roots(&self) -> Result<usize, EvalError> {
        Ok(0)
    }
}
#[cfg(not(any(light_v8, light_bbp)))]
impl CompilerEvaluator for Evaluator {
    fn evaluate_js(&self, _: &str) -> Result<ValueId, EvalError> {
        match *self {}
    }
    fn install_compiler_service(self: Rc<Self>, _: &str, _: UnitService) -> Result<(), EvalError> {
        match *self {}
    }
    fn install_string_service(&self, _: &str, _: StringService) -> Result<(), EvalError> {
        match *self {}
    }
}
