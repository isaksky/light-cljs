//! Deterministic test-only work accounting for collection edit analysis and
//! whole-program preparation passes (`light-cljs-1265`).
//!
//! Ordinary release builds compile every recording hook to an inline no-op with
//! zero runtime cost. Under `#[cfg(test)]` or `--features edit-analysis-accounting`,
//! [`measure`] captures deterministic counts of expression visits, use lookups,
//! and copied or traversed elements on the calling thread, and
//! [`check_near_linear`] / [`assert_near_linear_counts`] verify that doubled
//! inputs scale near-linearly rather than quadratically.
//!
//! Future collection-edit analysis and fusion passes (`light-cljs-1269`–`1275`)
//! record into `edit_analysis` via [`record_edit_visit`],
//! [`record_edit_use_lookup`], and [`record_edit_copied_or_traversed`], and are
//! automatically checked by the doubling-size scaling suite once non-zero.

#[cfg(any(test, feature = "edit-analysis-accounting"))]
mod enabled {
    use std::cell::{Cell, RefCell};
    use std::ops::{Add, AddAssign};

    /// Deterministic counts of analysis work in one category.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct WorkCounts {
        /// AST/IR expression node visits.
        pub visits: u64,
        /// Local or global use-table lookups and def-use queries.
        pub use_lookups: u64,
        /// Copied or traversed collection, binding, argument, key, or path elements.
        pub copied_or_traversed: u64,
    }

    impl WorkCounts {
        pub fn total(self) -> u64 {
            self.visits
                .saturating_add(self.use_lookups)
                .saturating_add(self.copied_or_traversed)
        }

        pub fn is_zero(self) -> bool {
            self.visits == 0 && self.use_lookups == 0 && self.copied_or_traversed == 0
        }
    }

    impl Add for WorkCounts {
        type Output = Self;

        fn add(self, rhs: Self) -> Self::Output {
            Self {
                visits: self.visits.saturating_add(rhs.visits),
                use_lookups: self.use_lookups.saturating_add(rhs.use_lookups),
                copied_or_traversed: self
                    .copied_or_traversed
                    .saturating_add(rhs.copied_or_traversed),
            }
        }
    }

    impl AddAssign for WorkCounts {
        fn add_assign(&mut self, rhs: Self) {
            *self = *self + rhs;
        }
    }

    /// Work recorded during a [`measure`] scope, split between existing
    /// whole-program preparation passes and dedicated edit-analysis passes.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct AnalysisWorkReport {
        /// Work in existing whole-program preparation passes (`retain`,
        /// `folding`, `call_shapes`, `Inference`).
        pub preparation: WorkCounts,
        /// Work in dedicated collection-edit analysis and fusion passes
        /// (`light-cljs-1269`–`1275`).
        pub edit_analysis: WorkCounts,
    }

    impl AnalysisWorkReport {
        pub fn total(self) -> WorkCounts {
            self.preparation + self.edit_analysis
        }
    }

    /// Bounds for verifying near-linear scaling across doubled input sizes.
    ///
    /// For strictly linear work `W(N) = c0 + c1 * N`, consecutive doubling ratios
    /// `W(2N)/W(N)` stay at or below `2.0`, consecutive delta ratios
    /// `(W(4N) - W(2N)) / (W(2N) - W(N))` equal `2.0`, and the log-log slope is
    /// `1.0`. For `O(N log N)` work at `N >= 32`, these stay near `2.2` and `1.12`.
    /// Quadratic `O(N^2)` work produces doubling/delta ratios near `4.0` and a
    /// log-log slope near `2.0`.
    #[derive(Clone, Copy, Debug)]
    pub struct NearLinearBound {
        /// Upper bound on any consecutive doubling step ratio `W(2N) / W(N)`.
        pub max_doubling_ratio: f64,
        /// Upper bound on consecutive delta ratios `(W(4N) - W(2N)) / (W(2N) - W(N))`
        /// (cancels constant per-module setup work).
        pub max_delta_ratio: f64,
        /// Upper bound on the least-squares log-log slope across the samples.
        pub max_log_log_slope: f64,
    }

    impl Default for NearLinearBound {
        fn default() -> Self {
            Self {
                max_doubling_ratio: 2.45,
                max_delta_ratio: 2.55,
                max_log_log_slope: 1.20,
            }
        }
    }

    /// Computed scaling statistics for a series of `(size, work)` observations.
    #[derive(Clone, Copy, Debug)]
    pub struct ScalingSummary {
        pub log_log_slope: f64,
        pub max_doubling_ratio: f64,
        pub max_delta_ratio: Option<f64>,
    }

    thread_local! {
        static ACTIVE: Cell<bool> = const { Cell::new(false) };
        static REPORT: RefCell<AnalysisWorkReport> = RefCell::new(AnalysisWorkReport::default());
    }

    struct ScopeGuard {
        prev_active: bool,
        prev_report: AnalysisWorkReport,
    }

    impl Drop for ScopeGuard {
        fn drop(&mut self) {
            ACTIVE.with(|active| active.set(self.prev_active));
            REPORT.with(|report| *report.borrow_mut() = self.prev_report);
        }
    }

    /// Run `f` on the current thread while recording deterministic work counts.
    ///
    /// Nested calls isolate their own counts and restore outer counts on exit
    /// (including unwind). Single-threaded `prepare_application` uses `Slots::ONE`,
    /// so parallel Rust tests running in separate threads never interfere.
    pub fn measure<T>(f: impl FnOnce() -> T) -> (T, AnalysisWorkReport) {
        let prev_active = ACTIVE.with(|active| active.replace(true));
        let prev_report = REPORT.with(|report| std::mem::take(&mut *report.borrow_mut()));
        let _guard = ScopeGuard {
            prev_active,
            prev_report,
        };
        let value = f();
        let measured = REPORT.with(|report| *report.borrow());
        (value, measured)
    }

    #[inline]
    pub fn record_prep_visit(n: usize) {
        if n == 0 {
            return;
        }
        ACTIVE.with(|active| {
            if active.get() {
                REPORT.with(|report| {
                    let mut r = report.borrow_mut();
                    r.preparation.visits = r.preparation.visits.saturating_add(n as u64);
                });
            }
        });
    }

    #[inline]
    pub fn record_prep_use_lookup(n: usize) {
        if n == 0 {
            return;
        }
        ACTIVE.with(|active| {
            if active.get() {
                REPORT.with(|report| {
                    let mut r = report.borrow_mut();
                    r.preparation.use_lookups = r.preparation.use_lookups.saturating_add(n as u64);
                });
            }
        });
    }

    #[inline]
    pub fn record_prep_copied_or_traversed(n: usize) {
        if n == 0 {
            return;
        }
        ACTIVE.with(|active| {
            if active.get() {
                REPORT.with(|report| {
                    let mut r = report.borrow_mut();
                    r.preparation.copied_or_traversed =
                        r.preparation.copied_or_traversed.saturating_add(n as u64);
                });
            }
        });
    }

    #[inline]
    pub fn record_edit_visit(n: usize) {
        if n == 0 {
            return;
        }
        ACTIVE.with(|active| {
            if active.get() {
                REPORT.with(|report| {
                    let mut r = report.borrow_mut();
                    r.edit_analysis.visits = r.edit_analysis.visits.saturating_add(n as u64);
                });
            }
        });
    }

    #[inline]
    pub fn record_edit_use_lookup(n: usize) {
        if n == 0 {
            return;
        }
        ACTIVE.with(|active| {
            if active.get() {
                REPORT.with(|report| {
                    let mut r = report.borrow_mut();
                    r.edit_analysis.use_lookups =
                        r.edit_analysis.use_lookups.saturating_add(n as u64);
                });
            }
        });
    }

    #[inline]
    pub fn record_edit_copied_or_traversed(n: usize) {
        if n == 0 {
            return;
        }
        ACTIVE.with(|active| {
            if active.get() {
                REPORT.with(|report| {
                    let mut r = report.borrow_mut();
                    r.edit_analysis.copied_or_traversed =
                        r.edit_analysis.copied_or_traversed.saturating_add(n as u64);
                });
            }
        });
    }

    /// Least-squares slope of `ln(work)` vs `ln(size)` over positive samples.
    pub fn log_log_slope(samples: &[(usize, u64)]) -> Option<f64> {
        if samples.len() < 2 || samples.iter().any(|&(x, y)| x == 0 || y == 0) {
            return None;
        }
        let n = samples.len() as f64;
        let lx: Vec<f64> = samples.iter().map(|&(x, _)| (x as f64).ln()).collect();
        let ly: Vec<f64> = samples.iter().map(|&(_, y)| (y as f64).ln()).collect();
        let mx = lx.iter().sum::<f64>() / n;
        let my = ly.iter().sum::<f64>() / n;
        let denom: f64 = lx.iter().map(|x| (x - mx).powi(2)).sum();
        if denom == 0.0 {
            return None;
        }
        let numer: f64 = lx
            .iter()
            .zip(ly.iter())
            .map(|(x, y)| (x - mx) * (y - my))
            .sum();
        Some(numer / denom)
    }

    /// Verify that a series of `(size, work)` pairs with doubled sizes (`size[i+1] == 2 * size[i]`)
    /// stays within `bound`.
    pub fn check_near_linear(
        label: &str,
        samples: &[(usize, u64)],
        bound: NearLinearBound,
    ) -> Result<ScalingSummary, String> {
        if samples.len() < 3 {
            return Err(format!(
                "{label}: need at least 3 doubling samples, got {}",
                samples.len()
            ));
        }
        for pair in samples.windows(2) {
            let (n0, w0) = pair[0];
            let (n1, w1) = pair[1];
            if n0 == 0 || n1 != n0 * 2 {
                return Err(format!("{label}: expected doubled sizes, got {n0} -> {n1}"));
            }
            if w0 == 0 || w1 == 0 {
                return Err(format!(
                    "{label}: expected positive work counts, got {samples:?}"
                ));
            }
        }

        let mut max_doubling_ratio = 0.0_f64;
        for pair in samples.windows(2) {
            let ratio = pair[1].1 as f64 / pair[0].1 as f64;
            if ratio > max_doubling_ratio {
                max_doubling_ratio = ratio;
            }
            if ratio > bound.max_doubling_ratio {
                return Err(format!(
                    "{label}: doubling step {} -> {} grew by {ratio:.3}x (limit {:.3}x); samples={samples:?}",
                    pair[0].0, pair[1].0, bound.max_doubling_ratio
                ));
            }
        }

        // Consecutive incremental deltas cancel fixed per-module overhead:
        // for W(N) = c0 + c1*N, delta(2N->4N) / delta(N->2N) == 2.0,
        // whereas for W(N) = c0 + c2*N^2, delta(2N->4N) / delta(N->2N) == 4.0.
        let mut max_delta_ratio: Option<f64> = None;
        for triple in samples.windows(3) {
            let d0 = triple[1].1.saturating_sub(triple[0].1);
            let d1 = triple[2].1.saturating_sub(triple[1].1);
            if d0 > 0 {
                let ratio = d1 as f64 / d0 as f64;
                max_delta_ratio = Some(max_delta_ratio.map_or(ratio, |m| m.max(ratio)));
                if ratio > bound.max_delta_ratio {
                    return Err(format!(
                        "{label}: delta ratio ({}->{} vs {}->{}) is {ratio:.3}x (limit {:.3}x); samples={samples:?}",
                        triple[1].0, triple[2].0, triple[0].0, triple[1].0, bound.max_delta_ratio
                    ));
                }
            }
        }

        let slope = log_log_slope(samples)
            .ok_or_else(|| format!("{label}: failed to fit log-log slope for {samples:?}"))?;
        if slope > bound.max_log_log_slope {
            return Err(format!(
                "{label}: log-log slope {slope:.3} exceeds limit {:.3}; samples={samples:?}",
                bound.max_log_log_slope
            ));
        }

        Ok(ScalingSummary {
            log_log_slope: slope,
            max_doubling_ratio,
            max_delta_ratio,
        })
    }

    /// Assert near-linear scaling for every counter in a `WorkCounts` doubling series.
    pub fn assert_near_linear_counts(
        label: &str,
        samples: &[(usize, WorkCounts)],
        bound: NearLinearBound,
    ) {
        let visits: Vec<(usize, u64)> = samples.iter().map(|&(n, c)| (n, c.visits)).collect();
        let lookups: Vec<(usize, u64)> = samples.iter().map(|&(n, c)| (n, c.use_lookups)).collect();
        let elems: Vec<(usize, u64)> = samples
            .iter()
            .map(|&(n, c)| (n, c.copied_or_traversed))
            .collect();

        for (metric, series) in [
            ("visits", &visits),
            ("use_lookups", &lookups),
            ("copied_or_traversed", &elems),
        ] {
            let full_label = format!("{label}.{metric}");
            if let Err(msg) = check_near_linear(&full_label, series, bound) {
                panic!("{msg}");
            }
        }
    }
}

#[cfg(any(test, feature = "edit-analysis-accounting"))]
pub use enabled::*;

#[cfg(not(any(test, feature = "edit-analysis-accounting")))]
#[inline(always)]
pub(crate) fn record_prep_visit(_n: usize) {}

#[cfg(not(any(test, feature = "edit-analysis-accounting")))]
#[inline(always)]
pub(crate) fn record_prep_use_lookup(_n: usize) {}

#[cfg(not(any(test, feature = "edit-analysis-accounting")))]
#[inline(always)]
pub(crate) fn record_prep_copied_or_traversed(_n: usize) {}

#[cfg(not(any(test, feature = "edit-analysis-accounting")))]
#[allow(dead_code)]
#[inline(always)]
pub(crate) fn record_edit_visit(_n: usize) {}

#[cfg(not(any(test, feature = "edit-analysis-accounting")))]
#[allow(dead_code)]
#[inline(always)]
pub(crate) fn record_edit_use_lookup(_n: usize) {}

#[cfg(not(any(test, feature = "edit-analysis-accounting")))]
#[allow(dead_code)]
#[inline(always)]
pub(crate) fn record_edit_copied_or_traversed(_n: usize) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ApplicationOptions, OptimizationLevel, analyze, parse, prepare_application};
    use std::fmt::Write as _;

    fn measure_advanced_preparation(source: &str) -> AnalysisWorkReport {
        let tree = parse(source).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        let program = analyze(source, &tree).unwrap_or_else(|e| panic!("analyze failed: {e:?}"));
        let (_prepared, report) = measure(|| {
            prepare_application(
                &program,
                ApplicationOptions::new(OptimizationLevel::Advanced),
            )
        });
        report
    }

    fn verify_shape_doubling(
        label: &str,
        sizes: &[usize],
        generator: impl Fn(usize) -> String,
        bound: NearLinearBound,
    ) {
        let mut prep_samples = Vec::with_capacity(sizes.len());
        let mut edit_samples = Vec::with_capacity(sizes.len());

        for &n in sizes {
            let source = generator(n);
            let first = measure_advanced_preparation(&source);
            // Determinism check on the first two sizes so tests stay fast while
            // guaranteeing exact repeatability across runs.
            if n <= sizes[1] {
                let second = measure_advanced_preparation(&source);
                assert_eq!(
                    first, second,
                    "{label} (N={n}): work accounting must be deterministic"
                );
            }
            assert!(
                !first.preparation.is_zero(),
                "{label} (N={n}): expected non-zero preparation work"
            );
            prep_samples.push((n, first.preparation));
            edit_samples.push((n, first.edit_analysis));
        }

        assert_near_linear_counts(&format!("{label}[prep]"), &prep_samples, bound);

        // Once collection-edit analysis hooks in (light-cljs-1269+), assert the
        // exact same near-linear bound on its dedicated counters.
        if edit_samples.iter().any(|&(_, c)| !c.is_zero()) {
            let active_metrics = [
                (
                    "visits",
                    edit_samples
                        .iter()
                        .map(|&(n, c)| (n, c.visits))
                        .collect::<Vec<_>>(),
                ),
                (
                    "use_lookups",
                    edit_samples
                        .iter()
                        .map(|&(n, c)| (n, c.use_lookups))
                        .collect::<Vec<_>>(),
                ),
                (
                    "copied_or_traversed",
                    edit_samples
                        .iter()
                        .map(|&(n, c)| (n, c.copied_or_traversed))
                        .collect::<Vec<_>>(),
                ),
            ];
            for (metric, series) in active_metrics {
                if series.iter().any(|&(_, v)| v > 0) {
                    let full_label = format!("{label}[edit_analysis].{metric}");
                    if let Err(msg) = check_near_linear(&full_label, &series, bound) {
                        panic!("{msg}");
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Fixture generators for all 7 required shapes (success + late-failure)
    // -------------------------------------------------------------------------

    /// 1a. Nested calls: pure depth doubling `(assoc (assoc ... (assoc m :k0 0) ...) :k{N-1} N-1)`.
    /// Caller keeps `n <= 64` to stay below the 128-level parser/analysis nesting limit.
    fn gen_nested_calls_depth(depth: usize, late_effect_failure: bool) -> String {
        let mut s = String::from(
            "(def sink (atom 0))\n(defn opaque [x] (swap! sink + x))\n(defn run [m x]\n  ",
        );
        for _ in 0..depth {
            s.push_str("(assoc ");
        }
        s.push('m');
        for i in 0..depth {
            if late_effect_failure && i + 1 == depth {
                let _ = write!(s, " :k{i} (opaque (+ x {i})))");
            } else {
                let _ = write!(s, " :k{i} (+ x {i}))");
            }
        }
        s.push_str(")\n[(run {:seed 1} 7) (run {:seed 2} 13)]\n");
        s
    }

    /// 1b. Nested calls scaled beyond parser depth 64 by chaining depth-32 nested blocks.
    fn gen_nested_calls_wide(total_edits: usize, late_effect_failure: bool) -> String {
        let chunk = 32;
        let blocks = total_edits / chunk;
        let mut s = String::from(
            "(def sink (atom 0))\n(defn opaque [x] (swap! sink + x))\n(defn run [base x]\n  (let [m0 base\n",
        );
        for b in 0..blocks {
            let _ = write!(s, "        m{} ", b + 1);
            for _ in 0..chunk {
                s.push_str("(assoc ");
            }
            let _ = write!(s, "m{b}");
            for j in 0..chunk {
                let idx = b * chunk + j;
                if late_effect_failure && b + 1 == blocks && j + 1 == chunk {
                    let _ = write!(s, " :k{idx} (opaque (+ x {idx})))");
                } else {
                    let _ = write!(s, " :k{idx} (+ x {idx}))");
                }
            }
            s.push('\n');
        }
        let _ = writeln!(
            s,
            "        ] m{blocks}))\n[(run {{:seed 1}} 3) (run {{:seed 2}} 9)]"
        );
        s
    }

    /// 2. Long `let` chains interleaved with unrelated bindings and uses.
    fn gen_let_chain_unrelated_uses(n: usize, late_escape: bool) -> String {
        let mut s = String::from("(defn run [base x]\n  (let [m0 base\n        u0 (+ x 1)\n");
        for i in 0..n {
            let _ = writeln!(
                s,
                "        m{} (assoc m{} :k{} (+ u{} {}))",
                i + 1,
                i,
                i,
                i,
                i
            );
            let _ = writeln!(s, "        u{} (+ u{} {})", i + 1, i, (i % 7) + 1);
        }
        if late_escape {
            // Early intermediate `m1` escapes at the very end after N steps.
            let _ = writeln!(
                s,
                "        ] [m1 m{n} u{n}]))\n[(run {{:seed 0}} 5) (run {{:seed 1}} 11)]"
            );
        } else {
            let _ = writeln!(
                s,
                "        ] [m{n} u{n}]))\n[(run {{:seed 0}} 5) (run {{:seed 1}} 11)]"
            );
        }
        s
    }

    /// 3. Late escapes: long edit chain where an intermediate escapes at the very end
    ///    (either into the return value or captured by a closure + atom).
    fn gen_late_escapes(n: usize, capture_in_closure: bool) -> String {
        let mut s = String::from("(def box (atom nil))\n(defn run [base x]\n  (let [m0 base\n");
        for i in 0..n {
            let _ = writeln!(s, "        m{} (assoc m{} :k{} (+ x {}))", i + 1, i, i, i);
        }
        let mid = n / 2;
        if capture_in_closure {
            let _ = writeln!(
                s,
                "        _ (reset! box (fn [] (get m{mid} :k0)))\n        ] m{n}))\n[(run {{:seed 1}} 2) (run {{:seed 2}} 6)]"
            );
        } else {
            let _ = writeln!(
                s,
                "        ] [m0 m{mid} m{n}]))\n[(run {{:seed 1}} 2) (run {{:seed 2}} 6)]"
            );
        }
        s
    }

    /// 4. Repeated keys: long chain repeatedly updating/associng/dissocing a small key set.
    fn gen_repeated_keys(n: usize, late_dynamic_key: bool) -> String {
        let keys = [":a", ":b", ":c", ":d"];
        let mut s = String::from(
            "(defn dyn-key [x] (if (pos? x) :a :b))\n(defn run [base x]\n  (let [m0 base\n",
        );
        for i in 0..n {
            let k = keys[i % keys.len()];
            if late_dynamic_key && i + 1 == n {
                let _ = writeln!(
                    s,
                    "        m{} (assoc m{} (dyn-key x) (+ x {}))",
                    i + 1,
                    i,
                    i
                );
            } else if i % 5 == 4 {
                let _ = writeln!(s, "        m{} (update m{} {k} inc)", i + 1, i);
            } else if i % 7 == 6 {
                let _ = writeln!(s, "        m{} (dissoc m{} {k})", i + 1, i);
            } else {
                let _ = writeln!(s, "        m{} (assoc m{} {k} (+ x {}))", i + 1, i, i);
            }
        }
        let _ = writeln!(
            s,
            "        ] m{n}))\n[(run {{:a 0 :b 1 :c 2 :d 3}} 4) (run {{:a 9 :b 8 :c 7 :d 6}} -2)]"
        );
        s
    }

    /// 5. Shared path prefixes: `assoc-in` / `update-in` sharing deep common prefixes.
    fn gen_shared_path_prefixes(n: usize, late_dynamic_path: bool) -> String {
        let mut s = String::from(
            "(defn dyn-path [x] [:root :sec :grp (if (pos? x) :a :b)])\n(defn run [base x]\n  (let [m0 base\n",
        );
        for i in 0..n {
            let grp = i % 4;
            if late_dynamic_path && i + 1 == n {
                let _ = writeln!(
                    s,
                    "        m{} (assoc-in m{} (dyn-path x) (+ x {}))",
                    i + 1,
                    i,
                    i
                );
            } else if i % 6 == 5 {
                let _ = writeln!(
                    s,
                    "        m{} (update-in m{} [:root :sec :g{grp} :leaf{}] (fnil inc 0))",
                    i + 1,
                    i,
                    i / 2
                );
            } else {
                let _ = writeln!(
                    s,
                    "        m{} (assoc-in m{} [:root :sec :g{grp} :sub :leaf{}] (+ x {}))",
                    i + 1,
                    i,
                    i,
                    i
                );
            }
        }
        let _ = writeln!(
            s,
            "        ] m{n}))\n[(run {{}} 9) (run {{:root {{}}}} -3)]"
        );
        s
    }

    /// 6. Many independent short chains inside one function.
    fn gen_many_independent_chains(chains: usize, late_failure_each: bool) -> String {
        let mut s = String::from(
            "(def sink (atom 0))\n(defn opaque [x] (swap! sink + x))\n(defn run [x]\n  (let [acc0 0\n",
        );
        for c in 0..chains {
            let _ = writeln!(s, "        c{c}_0 {{:seed {c}}}");
            let _ = writeln!(s, "        c{c}_1 (assoc c{c}_0 :a (+ x {c}))");
            let _ = writeln!(s, "        c{c}_2 (assoc c{c}_1 :b (+ x {}))", c + 1);
            if late_failure_each {
                let _ = writeln!(s, "        c{c}_3 (assoc c{c}_2 :c (opaque {c}))");
                let _ = writeln!(
                    s,
                    "        acc{} (+ acc{c} (get c{c}_1 :a 0) (get c{c}_3 :c 0))",
                    c + 1
                );
            } else {
                let _ = writeln!(s, "        c{c}_3 (assoc c{c}_2 :c (+ x {}))", c + 2);
                let _ = writeln!(s, "        c{c}_4 (dissoc c{c}_3 :b)");
                let _ = writeln!(s, "        acc{} (+ acc{c} (get c{c}_4 :a 0))", c + 1);
            }
        }
        let _ = writeln!(s, "        ] acc{chains}))\n[(run 11) (run 23)]");
        s
    }

    /// 7. Large function with zero eligible collection edits (no-match workload).
    fn gen_large_no_match(n: usize) -> String {
        let mut s = String::from(
            "(defn helper [a b] (if (> a b) (- a b) (+ a b)))\n(defn run [x y]\n  (let [v0 (+ x y)\n",
        );
        for i in 0..n {
            if i % 4 == 0 {
                let _ = writeln!(s, "        v{} (helper v{} {})", i + 1, i, (i % 13) + 1);
            } else if i % 4 == 1 {
                let _ = writeln!(
                    s,
                    "        v{} (if (pos? v{}) (+ v{} 3) (- v{} 1))",
                    i + 1,
                    i,
                    i,
                    i
                );
            } else if i % 4 == 2 {
                let _ = writeln!(s, "        v{} (+ v{} (* {} 2))", i + 1, i, (i % 11) + 1);
            } else {
                let _ = writeln!(s, "        v{} (count (str \"s\" v{}))", i + 1, i);
            }
        }
        let _ = writeln!(s, "        ] v{n}))\n[(run 5 7) (run 13 -4)]");
        s
    }

    #[test]
    fn near_linear_bound_accepts_linear_and_nlogn_and_rejects_quadratic() {
        let bound = NearLinearBound::default();

        // Strictly linear with constant startup offset: W(N) = 200 + 15*N
        let linear: Vec<(usize, u64)> = [32, 64, 128, 256]
            .into_iter()
            .map(|n| (n, 200 + 15 * n as u64))
            .collect();
        let lin_summary = check_near_linear("linear", &linear, bound).expect("linear passes");
        assert!(lin_summary.log_log_slope <= 1.05);

        // O(N log2 N) with constant offset
        let nlogn: Vec<(usize, u64)> = [32, 64, 128, 256]
            .into_iter()
            .map(|n| {
                let lg = (n as f64).log2();
                (n, 100 + (8.0 * n as f64 * lg) as u64)
            })
            .collect();
        check_near_linear("nlogn", &nlogn, bound).expect("nlogn passes");

        // Quadratic O(N^2): must fail!
        let quadratic: Vec<(usize, u64)> = [32, 64, 128, 256]
            .into_iter()
            .map(|n| (n, 200 + (n as u64) * (n as u64)))
            .collect();
        let err = check_near_linear("quadratic", &quadratic, bound)
            .expect_err("quadratic must be rejected");
        assert!(
            err.contains("quadratic"),
            "error should identify failing label: {err}"
        );

        // Mild hidden quadratic: 10*N + N^2/16 (small quadratic term still caught by delta ratio!)
        let mild_quad: Vec<(usize, u64)> = [32, 64, 128, 256]
            .into_iter()
            .map(|n| (n, 500 + 10 * n as u64 + ((n * n) / 16) as u64))
            .collect();
        check_near_linear("mild_quadratic", &mild_quad, bound)
            .expect_err("mild quadratic must be rejected");
    }

    #[test]
    fn edit_analysis_hooks_record_independently_and_isolate_nested_scopes() {
        let (_, outer) = measure(|| {
            record_prep_visit(3);
            record_edit_visit(5);
            record_edit_use_lookup(7);
            record_edit_copied_or_traversed(11);

            let (_, inner) = measure(|| {
                record_edit_visit(2);
                record_edit_use_lookup(4);
                record_edit_copied_or_traversed(6);
            });
            assert_eq!(inner.preparation, WorkCounts::default());
            assert_eq!(
                inner.edit_analysis,
                WorkCounts {
                    visits: 2,
                    use_lookups: 4,
                    copied_or_traversed: 6,
                }
            );
            record_prep_use_lookup(1);
        });

        assert_eq!(
            outer.preparation,
            WorkCounts {
                visits: 3,
                use_lookups: 1,
                copied_or_traversed: 0,
            }
        );
        assert_eq!(
            outer.edit_analysis,
            WorkCounts {
                visits: 5,
                use_lookups: 7,
                copied_or_traversed: 11,
            }
        );
    }

    #[test]
    fn nested_calls_scale_near_linearly_for_successes_and_late_failures() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "nested_calls_depth_success",
            &[8, 16, 32, 64],
            |n| gen_nested_calls_depth(n, false),
            bound,
        );
        verify_shape_doubling(
            "nested_calls_depth_late_failure",
            &[8, 16, 32, 64],
            |n| gen_nested_calls_depth(n, true),
            bound,
        );
        verify_shape_doubling(
            "nested_calls_wide_success",
            &[32, 64, 128, 256],
            |n| gen_nested_calls_wide(n, false),
            bound,
        );
        verify_shape_doubling(
            "nested_calls_wide_late_failure",
            &[32, 64, 128, 256],
            |n| gen_nested_calls_wide(n, true),
            bound,
        );
    }

    #[test]
    fn let_chains_with_unrelated_uses_scale_near_linearly() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "let_chain_unrelated_success",
            &[32, 64, 128, 256],
            |n| gen_let_chain_unrelated_uses(n, false),
            bound,
        );
        verify_shape_doubling(
            "let_chain_unrelated_late_escape",
            &[32, 64, 128, 256],
            |n| gen_let_chain_unrelated_uses(n, true),
            bound,
        );
    }

    #[test]
    fn late_escapes_scale_near_linearly() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "late_escape_return_tuple",
            &[32, 64, 128, 256],
            |n| gen_late_escapes(n, false),
            bound,
        );
        verify_shape_doubling(
            "late_escape_closure_atom",
            &[32, 64, 128, 256],
            |n| gen_late_escapes(n, true),
            bound,
        );
    }

    #[test]
    fn single_key_updates_scale_on_private_and_shared_literals() {
        for shared in [false, true] {
            verify_shape_doubling(
                if shared {
                    "single_key_shared"
                } else {
                    "single_key_private"
                },
                &[64, 128, 256, 512],
                |n| {
                    let mut source = String::from("(defn run [x]\n  (let [m0 ");
                    source.push_str(if shared { "{:a 0}\n" } else { "{:a x}\n" });
                    for i in 0..n {
                        writeln!(source, "m{} (update m{i} :a inc)", i + 1).unwrap();
                    }
                    writeln!(source, "] m{n}))").unwrap();
                    // Expose the matching literal only after the entire chain.
                    if shared {
                        source.push_str("(set! (.-shared js/globalThis) {:a 0})\n");
                    }
                    source.push_str("(set! (.-run js/globalThis) run)");
                    source
                },
                NearLinearBound::default(),
            );
        }
    }

    #[test]
    fn repeated_keys_scale_near_linearly_for_successes_and_late_failures() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "repeated_keys_success",
            &[32, 64, 128, 256],
            |n| gen_repeated_keys(n, false),
            bound,
        );
        verify_shape_doubling(
            "repeated_keys_late_dynamic_key",
            &[32, 64, 128, 256],
            |n| gen_repeated_keys(n, true),
            bound,
        );
    }

    #[test]
    fn shared_path_prefixes_scale_near_linearly_for_successes_and_late_failures() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "shared_path_prefixes_success",
            &[32, 64, 128, 256],
            |n| gen_shared_path_prefixes(n, false),
            bound,
        );
        verify_shape_doubling(
            "shared_path_prefixes_late_dynamic_path",
            &[32, 64, 128, 256],
            |n| gen_shared_path_prefixes(n, true),
            bound,
        );
    }

    /// 5b. Long common prefix depth: fixed K=8 sibling leaves on a fresh `nil`
    /// root, doubling prefix depth D so the prefix trie builds, proves, and
    /// rewrites in `O(total path components)` work.
    fn gen_long_common_prefix_depth(depth: usize, late_overlap: bool) -> String {
        let siblings = 8usize;
        let mut prefix = String::new();
        for d in 0..depth {
            let _ = write!(prefix, ":p{d} ");
        }
        let mut s = String::from("(defn run [x]\n  (let [m0 nil\n");
        for i in 0..siblings {
            if late_overlap && i + 1 == siblings {
                // Descendant-then-ancestor overlap at the very last step
                let _ = writeln!(
                    s,
                    "        m{} (assoc-in m{} [{prefix}] (+ x {i}))",
                    i + 1,
                    i
                );
            } else {
                let _ = writeln!(
                    s,
                    "        m{} (assoc-in m{} [{prefix}:leaf{i}] (+ x {i}))",
                    i + 1,
                    i
                );
            }
        }
        let _ = writeln!(s, "        ] m{siblings}))\n[(run 5) (run 9)]");
        s
    }

    /// 5c. Long common prefix width: fixed deep prefix depth D=12 on a fresh
    /// `nil` root, doubling sibling count K.
    fn gen_long_common_prefix_width(siblings: usize, late_dynamic: bool) -> String {
        let depth = 12usize;
        let mut prefix = String::new();
        for d in 0..depth {
            let _ = write!(prefix, ":p{d} ");
        }
        let mut s = String::from(
            "(defn dyn-k [x] (if (pos? x) :leaf0 :other))\n(defn run [x]\n  (let [m0 nil\n",
        );
        for i in 0..siblings {
            if late_dynamic && i + 1 == siblings {
                let _ = writeln!(
                    s,
                    "        m{} (assoc-in m{} [{prefix}(dyn-k x)] (+ x {i}))",
                    i + 1,
                    i
                );
            } else {
                let _ = writeln!(
                    s,
                    "        m{} (assoc-in m{} [{prefix}:leaf{i}] (+ x {i}))",
                    i + 1,
                    i
                );
            }
        }
        let _ = writeln!(s, "        ] m{siblings}))\n[(run 5) (run -2)]");
        s
    }

    #[test]
    fn long_common_prefixes_scale_proportionally_to_total_path_components() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "long_common_prefix_depth_success",
            &[4, 8, 16, 32],
            |d| gen_long_common_prefix_depth(d, false),
            bound,
        );
        verify_shape_doubling(
            "long_common_prefix_depth_late_overlap",
            &[4, 8, 16, 32],
            |d| gen_long_common_prefix_depth(d, true),
            bound,
        );
        verify_shape_doubling(
            "long_common_prefix_width_success",
            &[16, 32, 64, 128],
            |k| gen_long_common_prefix_width(k, false),
            bound,
        );
        verify_shape_doubling(
            "long_common_prefix_width_late_dynamic",
            &[16, 32, 64, 128],
            |k| gen_long_common_prefix_width(k, true),
            bound,
        );
    }

    #[test]
    fn many_independent_chains_scale_near_linearly_for_successes_and_late_failures() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "many_independent_chains_success",
            &[16, 32, 64, 128],
            |n| gen_many_independent_chains(n, false),
            bound,
        );
        verify_shape_doubling(
            "many_independent_chains_late_failure",
            &[16, 32, 64, 128],
            |n| gen_many_independent_chains(n, true),
            bound,
        );
    }

    #[test]
    fn large_no_match_functions_scale_near_linearly() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "large_no_match",
            &[32, 64, 128, 256],
            gen_large_no_match,
            bound,
        );
    }

    /// 8a. Single-use `let` `assoc-in` chain interleaved with unrelated bindings
    /// on a fresh `nil` root (exercises `visit_let` chain linking, split-group
    /// lowering, and late-escape rejection without per-binding suffix scans).
    fn gen_let_assoc_in_intervening(n: usize, late_escape: bool) -> String {
        let mut s = String::from("(defn run [x]\n  (let [m0 nil\n        u0 (+ x 1)\n");
        for i in 0..n {
            let _ = writeln!(
                s,
                "        m{} (assoc-in m{} [:a :b :k{}] u{i})",
                i + 1,
                i,
                i
            );
            let _ = writeln!(s, "        u{} (+ u{i} {})", i + 1, (i % 7) + 1);
        }
        if late_escape {
            let _ = writeln!(s, "        ] [m1 m{n} u{n}]))\n[(run 5) (run 11)]");
        } else {
            let _ = writeln!(s, "        ] [m{n} u{n}]))\n[(run 5) (run 11)]");
        }
        s
    }

    /// 8b. Many interleaved `assoc-in` chains inside one `let` (each on its own
    /// fresh map literal, exercising Phase 1 `LocalId` linking and Phase 3
    /// bounded intervening-purity prefix sums).
    fn gen_let_assoc_in_many_interleaved_chains(chains: usize, late_impure: bool) -> String {
        let mut s = String::from(
            "(def sink (atom 0))\n(defn opaque [v] (swap! sink + v))\n(defn run [x]\n  (let [\n",
        );
        // Interleave chains in windows of 4 so groups overlap and span
        // intervening bindings.
        let mut c = 0usize;
        while c < chains {
            let end = (c + 4).min(chains);
            for k in c..end {
                let _ = writeln!(s, "        a{k}_0 {{:r{k} {{:s{k} {{:w {k}}}}}}}");
            }
            for k in c..end {
                let _ = writeln!(s, "        a{k}_1 (assoc-in a{k}_0 [:r{k} :s{k} :x] x)");
                let _ = writeln!(s, "        u{k} [x {k}]");
            }
            if late_impure && end == chains {
                s.push_str("        _ (opaque x)\n");
            }
            for k in c..end {
                let _ = writeln!(s, "        a{k}_2 (assoc-in a{k}_1 [:r{k} :s{k} :y] u{k})");
            }
            c = end;
        }
        s.push_str("        ] [");
        for k in 0..chains {
            let _ = write!(s, "a{k}_2 ");
        }
        s.push_str("]))\n[(run 3) (run 7)]\n");
        s
    }

    /// 8c. Single-use `let` `assoc-in` chain with an implicit `reify` capture in
    /// the middle, verifying O(N) capture-table indexing and rejection work.
    fn gen_let_assoc_in_reify_capture_rejection(n: usize) -> String {
        let mut s = String::from("(defn run [x]\n  (let [m0 nil\n");
        let mid = n / 2;
        for i in 0..n {
            if i == mid {
                s.push_str("        r (reify IDeref (-deref [_] 0))\n");
            }
            let _ = writeln!(
                s,
                "        m{} (assoc-in m{i} [:a :b :k{i}] (+ x {i}))",
                i + 1
            );
        }
        let _ = writeln!(s, "        ] [r m{n}]))\n[(run 5) (run 11)]");
        s
    }

    /// 9a. Many independent eligible mixed `assoc`/`dissoc`/`update` chains on
    /// fresh private literal maps in one `let` block.
    fn gen_many_mixed_literal_chains(chains: usize, late_failure: bool) -> String {
        let mut s =
            String::from("(defn dyn-k [x] (if (pos? x) :d :e))\n(defn run [x]\n  (let [acc0 0\n");
        for c in 0..chains {
            let _ = writeln!(s, "        m{c}_0 {{:seed {c} :drop 1 :cnt 2}}");
            let _ = writeln!(s, "        m{c}_1 (assoc m{c}_0 :a (+ x {c}))");
            let _ = writeln!(s, "        m{c}_2 (dissoc m{c}_1 :drop)");
            if late_failure {
                let _ = writeln!(s, "        m{c}_3 (update m{c}_2 (dyn-k x) (fnil inc 0))");
            } else {
                let _ = writeln!(s, "        m{c}_3 (update m{c}_2 :cnt + x)");
            }
            let _ = writeln!(s, "        acc{} (+ acc{c} (get m{c}_3 :cnt 0))", c + 1);
        }
        let _ = writeln!(s, "        ] acc{chains}))\n[(run 5) (run -3)]");
        s
    }

    /// 9b. Single long mixed chain with many distinct missing-key `dissoc`s
    /// (guards against quadratic `seen_keys` scans).
    fn gen_long_mixed_dissoc_chain(n: usize) -> String {
        let mut s = String::from(
            "(defn run [x]\n  (let [m0 {:a x :b 1 :c 2}\n        m1 (update m0 :a + 1)\n",
        );
        for i in 0..n {
            let _ = writeln!(s, "        m{} (dissoc m{} :miss{i})", i + 2, i + 1);
        }
        let _ = writeln!(
            s,
            "        m{} (assoc m{} :z (+ x 2))\n        ] m{}))\n[(run 7) (run 13)]",
            n + 2,
            n + 1,
            n + 2
        );
        s
    }

    #[test]
    fn let_assoc_in_intervening_and_interleaved_chains_scale_near_linearly() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "let_assoc_in_intervening_success",
            &[16, 32, 64, 128],
            |n| gen_let_assoc_in_intervening(n, false),
            bound,
        );
        verify_shape_doubling(
            "let_assoc_in_intervening_late_escape",
            &[16, 32, 64, 128],
            |n| gen_let_assoc_in_intervening(n, true),
            bound,
        );
        verify_shape_doubling(
            "let_assoc_in_many_interleaved_success",
            &[16, 32, 64, 128],
            |n| gen_let_assoc_in_many_interleaved_chains(n, false),
            bound,
        );
        verify_shape_doubling(
            "let_assoc_in_many_interleaved_late_impure",
            &[16, 32, 64, 128],
            |n| gen_let_assoc_in_many_interleaved_chains(n, true),
            bound,
        );
        verify_shape_doubling(
            "let_assoc_in_reify_capture_rejection",
            &[16, 32, 64, 128],
            gen_let_assoc_in_reify_capture_rejection,
            bound,
        );
    }

    #[test]
    fn mixed_edit_fusion_scales_near_linearly() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "mixed_literal_chains_success",
            &[16, 32, 64, 128],
            |n| gen_many_mixed_literal_chains(n, false),
            bound,
        );
        verify_shape_doubling(
            "mixed_literal_chains_late_failure",
            &[16, 32, 64, 128],
            |n| gen_many_mixed_literal_chains(n, true),
            bound,
        );
        verify_shape_doubling(
            "long_mixed_dissoc_chain",
            &[32, 64, 128, 256],
            gen_long_mixed_dissoc_chain,
            bound,
        );
    }

    /// 9a. `cond->` mixed flat map edits (`assoc`, `dissoc`, `update`), plus a
    /// late-escape variant where a mid-chain binding escapes into a closure.
    fn gen_cond_thread_flat(n: usize, late_escape: bool) -> String {
        let mut s = String::from("(defn run [m flags x]\n");
        if late_escape {
            s.push_str("  (let [t0 (array-map :seed m)\n");
            let mid = n / 2;
            for i in 0..n {
                let op = match i % 3 {
                    0 => format!("(assoc t{i} :k{} (+ x {i}))", i % 6),
                    1 => format!("(dissoc t{i} :k{})", (i + 2) % 6),
                    _ => format!(
                        "(update t{i} :k{} (fn [v] (if (nil? v) {i} (+ v 1))))",
                        i % 6
                    ),
                };
                let _ = writeln!(s, "        t{} (if (aget flags {i}) {op} t{i})", i + 1);
                if i == mid {
                    let _ = writeln!(s, "        snap (fn [] t{})", i + 1);
                }
            }
            let _ = writeln!(
                s,
                "        ] [snap t{n}]))\n(run {{:k0 1}} #js [true false] 3)"
            );
        } else {
            s.push_str("  (cond-> (array-map :seed m)\n");
            for i in 0..n {
                let op = match i % 3 {
                    0 => format!("(assoc :k{} (+ x {i}))", i % 6),
                    1 => format!("(dissoc :k{})", (i + 2) % 6),
                    _ => format!("(update :k{} (fn [v] (if (nil? v) {i} (+ v 1))))", i % 6),
                };
                let _ = writeln!(s, "    (aget flags {i}) {op}");
            }
            s.push_str("  ))\n(run {:k0 1} #js [true false] 3)\n");
        }
        s
    }

    /// 9b. `cond->` sibling `assoc-in` edits on a private literal map.
    fn gen_cond_thread_assoc_in(n: usize) -> String {
        let mut s = String::from(
            "(defn run [flags x]\n  (cond-> (array-map :root (array-map :row (array-map :seed 0)))\n",
        );
        for i in 0..n {
            let _ = writeln!(
                s,
                "    (aget flags {i}) (assoc-in [:root :row :k{}] (+ x {i}))",
                i % 6
            );
        }
        s.push_str("  ))\n[(run #js [true false] 3) (run #js [false false] 5)]\n");
        s
    }

    #[test]
    fn cond_thread_edits_scale_near_linearly() {
        let bound = NearLinearBound::default();
        verify_shape_doubling(
            "cond_thread_flat_success",
            &[16, 32, 64, 128],
            |n| gen_cond_thread_flat(n, false),
            bound,
        );
        verify_shape_doubling(
            "cond_thread_flat_late_escape",
            &[16, 32, 64, 128],
            |n| gen_cond_thread_flat(n, true),
            bound,
        );
        verify_shape_doubling(
            "cond_thread_assoc_in_success",
            &[16, 32, 64, 128],
            gen_cond_thread_assoc_in,
            bound,
        );
    }
}
