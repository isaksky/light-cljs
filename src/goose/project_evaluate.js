// Installed inside the BBP evaluator, before application code. Keep this
// off the public __lightEvaluator object. Use the same private save, error
// state and runtime as evaluate, including on a replaced indirect eval.
globalThis.__lightSessionHost.intrinsics.evaluateProject = (source, entry) => {
  lastError = null;
  try {
    const evaluate = eval;
    const hit = evaluate === compilerEval && rt === entry.runtime;
    const result = save(hit
      ? rt.core.macroReaderFunction(entry.finish())
      : evaluate(source)(rt));
    hostDiagnostic = null;
    return [result, hit ? 1 : 0];
  } catch (error) {
    lastError = error;
    const message = exceptionMessage(error);
    if (message !== undefined) throw new Error(message);
    throw error;
  }
};
