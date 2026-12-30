#!/usr/bin/env node
// Steady-state runtime benchmark harness for Calva (:calva-lib).
// Invocation:
//   node benchmarks/oss-apps/calva/bench.mjs --target light|shadow --bundle <path-to-release-js>
// Options via OSS_BENCH_OPTS JSON env var and/or CLI overrides:
//   --warmup N --rounds N --scale X --scenarios s1,s2

import crypto from "node:crypto";
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";

// ---- Realistic, deterministic workload inputs ----

const PRETTY_PRINT_OPTS = { width: 80, "map-commas?": true };

const PRETTY_PRINT_SOURCE = `(ns calva.bench.pipeline
  (:require [clojure.string :as str]
            [clojure.set :as set]))

;!zprint {:width 72 :map {:comma? false}}
(defn normalize-event
  "Normalizes an incoming telemetry record and enriches routing metadata."
  [{:keys [id, kind, payload, tags, metrics, timestamp] :or {tags #{:default}, kind :event}}]
  (let [clean-tags (->> tags (remove nil?) (map (comp keyword str/lower-case name)) (into #{}))
        latency-ms (get metrics :latency-ms 0)
        retries    (get metrics :retries 0)
        severity   (cond (>= latency-ms 2500) :critical (>= latency-ms 800) :warn (> retries 2) :degraded :else :ok)
        enriched   {:id id, :kind kind, :severity severity, :tags clean-tags, :payload (select-keys payload [:source :target :status :bytes]), :summary {:latency-ms latency-ms, :retries retries, :timestamp timestamp}}]
    (if (= severity :ok)
      (assoc enriched :route :archive)
      (assoc enriched :route :alerts :escalate? (= severity :critical)))))

;!zprint {:width 72 :map {:comma? false}}
(defn aggregate-window
  "Groups normalized events by route and computes percentile buckets."
  [events {:keys [bucket-size, max-items, include-raw?] :or {bucket-size 50, max-items 250, include-raw? false}}]
  (loop [remaining (take max-items events)
         acc       {:archive [], :alerts [], :counts {:ok 0, :warn 0, :degraded 0, :critical 0}}]
    (if-let [ev (first remaining)]
      (let [route    (:route ev)
            severity (:severity ev)
            bucket   (quot (get-in ev [:summary :latency-ms] 0) bucket-size)
            entry    (cond-> {:id (:id ev), :bucket bucket, :tags (:tags ev)}
                       include-raw? (assoc :payload (:payload ev)))]
        (recur (rest remaining)
               (-> acc
                   (update route conj entry)
                   (update-in [:counts severity] (fnil inc 0)))))
      (assoc acc :total (+ (count (:archive acc)) (count (:alerts acc)))
                 :alert-ratio (if (pos? (+ (count (:archive acc)) (count (:alerts acc))))
                                (/ (count (:alerts acc)) (+ (count (:archive acc)) (count (:alerts acc))))
                                0)))))

(defn merge-snapshots
  [left right]
  (let [shared (set/intersection (set (keys left)) (set (keys right)))]
    (reduce (fn [m k]
              (let [lv (get left k)
                    rv (get right k)]
                (assoc m k (cond (and (map? lv) (map? rv)) (merge-with + lv rv)
                                 (and (vector? lv) (vector? rv)) (into lv rv)
                                 :else rv))))
            (merge left right)
            shared)))
`;

const FORMAT_TEXT_CONFIG_STRING =
  "{:align-associative? true :remove-multiple-non-indenting-spaces? true}";

const FORMAT_TEXT_SOURCE = `(ns calva.bench.scheduler
  (:require [clojure.string   :as str]
      [clojure.set :as   set]))

(def   default-limits
  {:max-concurrency 16
   :queue-depth   512
   :timeout-ms 15000
   :retry-backoff-ms   250
   :circuit-breaker-threshold 5})

(defn  build-job-spec
[id    payload   opts]
(let   [merged (merge   default-limits   opts)
        priority   (get   merged   :priority   :normal)
        deadline (+   (or (:now-ms opts) 0)   (:timeout-ms merged))
        tags   (into #{}   (map keyword)   (:tags   opts))]
  {:id id
   :priority   priority
   :deadline-ms deadline
   :tags   tags
   :payload   payload
   :attempts 0
   :state   :queued}))

(defn   partition-ready-jobs
  "Splits pending jobs into runnable, delayed, and expired buckets."
[jobs   now-ms   active-count   max-concurrency]
(let [slots   (max 0   (- max-concurrency   active-count))]
  (loop   [xs   jobs
           runnable []
           delayed   []
           expired []]
    (if   (empty? xs)
      {:runnable   runnable
       :delayed delayed
       :expired   expired
       :remaining-slots (-   slots   (count runnable))}
      (let   [[job   & more]   xs
              overdue?   (>=   now-ms   (:deadline-ms job))
              ready?   (<=   (or (:not-before-ms job)   0)   now-ms)]
        (cond
          overdue?
          (recur   more   runnable   delayed   (conj expired   (assoc job   :state :expired)))

          (and   ready?   (<   (count runnable)   slots))
          (recur   more   (conj runnable   (assoc job   :state :running))   delayed   expired)

          :else
          (recur   more   runnable   (conj delayed   job)   expired)))))))

(defn   summarize-queue
[state]
  (let   [by-priority   (group-by   :priority   (:jobs state))
          counts {:high   (count   (:high by-priority))
                  :normal (count   (:normal by-priority))
                  :low    (count   (:low by-priority))}]
    {:queue-name   (:name state)
     :total (count   (:jobs state))
     :counts   counts
     :saturated? (>=   (count (:jobs state))   (:queue-depth default-limits))}))
`;

const DART_WIDGET_SOURCE = `
(context, index) {
  if (index == 0) {
    return const Padding(
      padding: EdgeInsets.only(left: 16, top: 12, bottom: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Workspace Overview',
            style: TextStyle(
              fontSize: 18,
              fontWeight: FontWeight.w600,
              color: Colors.black,
            ),
          ),
          SizedBox(height: 8),
          Card(
            child: ListTile(
              leading: Icon(Icons.bolt),
              title: Text('Calva Compiler Pipeline'),
              subtitle: Text('Release bundle verified'),
            ),
          ),
        ],
      ),
    );
  }
  return ElevatedButton(
    onPressed: () => refreshBuilds(context, index),
    child: const Text('Refresh'),
  );
};
`;

const PARSE_FORMS_SOURCE = `(ns calva.bench.forms-fixture
  (:require [clojure.string :as str]
            [clojure.walk :as walk]))

(def ^:private version-info
  {:major 2
   :minor 14
   :patch 3
   :label "stable"
   :flags [:fast :strict :deterministic]})

(defprotocol IIndex
  (lookup [this k] [this k not-found])
  (insert [this k v])
  (remove-key [this k]))

(defrecord MemoryIndex [entries stats]
  IIndex
  (lookup [_ k] (get entries k))
  (lookup [_ k not-found] (get entries k not-found))
  (insert [_ k v]
    (->MemoryIndex (assoc entries k v)
                   (update stats :writes (fnil inc 0))))
  (remove-key [_ k]
    (->MemoryIndex (dissoc entries k)
                   (update stats :deletes (fnil inc 0)))))

(defmulti dispatch-command :op)

(defmethod dispatch-command :query
  [{:keys [index key default]}]
  {:status :ok
   :value (lookup index key default)})

(defmethod dispatch-command :upsert
  [{:keys [index key value]}]
  {:status :updated
   :index (insert index key value)})

(defmethod dispatch-command :delete
  [{:keys [index key]}]
  {:status :deleted
   :index (remove-key index key)})

(defn parse-header-line
  "Splits a colon-delimited header into a normalized [key val] pair."
  [line]
  (let [idx (.indexOf line ":")]
    (when (pos? idx)
      [(-> (subs line 0 idx) str/trim str/lower-case keyword)
       (-> (subs line (inc idx)) str/trim)])))

(defn normalize-config
  [{:keys [host port tls? retries headers]
    :or {host "localhost" port 8080 tls? false retries 3 headers []}}]
  (let [parsed-headers (into {} (keep parse-header-line) headers)
        scheme (if tls? "https" "http")
        endpoint (str scheme "://" host ":" port)]
    {:endpoint endpoint
     :retries (max 0 (min 10 retries))
     :headers parsed-headers
     :platform #?(:clj :jvm :cljs :js)}))

(defn transform-ast
  [node opts]
  (let [rename-map (:renames opts)
        skip? (fn [x] (and (map? x) (:skip x)))]
    (walk/postwalk
      (fn [form]
        (cond
          (skip? form) nil
          (and (keyword? form) (contains? rename-map form)) (get rename-map form)
          (vector? form) (into [] (remove nil?) form)
          :else form))
      node)))

(defn batch-reduce
  [f init coll batch-size]
  (loop [remaining coll
         acc init
         batches 0]
    (if (seq remaining)
      (let [chunk (take batch-size remaining)
            next-acc (reduce f acc chunk)]
        (recur (drop batch-size remaining) next-acc (inc batches)))
      {:result acc
       :batches batches
       :status :done})))

(comment
  #_(:ignored-form 1 2 3)
  (let [idx (->MemoryIndex {:alpha 1 :beta 2 :gamma 3} {:writes 0 :deletes 0})]
    (-> idx
        (insert :delta 4)
        (insert :epsilon 5)
        (lookup :delta :missing)))
  (map (fn [a b] (+ a b)) [1 2 3 4 5] [10 20 30 40 50])
  (quote (defn sample [a b] {:sum (+ a b) :diff (- a b)})))
`;

const HTML2HICCUP_OPTS = {
  "mapify-style?": true,
  "kebab-attrs?": true,
  "add-classes-to-tag-keyword?": true,
};

const HTML2HICCUP_DOC = `<!---->
<div id="app-root" class="shell layout-grid min-h-screen" data_testid="workspace_shell" style="display: flex; flex-direction: column; margin: 0; background: white">
  <!-- Primary top navigation -->
  <header id="top-bar" class="topbar sticky bg-slate-900 text-white" role="banner" style="padding: 12px 20px; border-bottom: 1px solid #334155">
    <nav class="nav-list flex items-center" ariaLabel="Primary Navigation">
      <a href="/dashboard" class="nav-link active hover:text-sky-300" tabIndex="0">Dashboard</a>
      <a href="/builds" class="nav-link hover:text-sky-300" tabIndex="0">Builds</a>
      <a href="/benchmarks" class="nav-link hover:text-sky-300" tabIndex="0">Benchmarks</a>
      <svg width="24" height="24" viewBox="0 0 24 24" baseProfile="full" xmlns="http://www.w3.org/2000/svg">
        <circle cx="12" cy="12" r="10" fill="#38bdf8" />
        <rect x="8" y="8" width="8" height="8" fill="#0f172a" />
      </svg>
    </nav>
  </header>

  <main id="content" class="container mx-auto w-1/2" style="padding: 24px; line-height: 1.5; max-width: 960px">
    <section id="summary-cards" class="cards-grid" data_section="metrics">
      <article class="metric-card elevated" style="border-width: 1; padding: 16px; color: navy">
        <h2 class="card-title">Release Bundle</h2>
        <p class="card-value" style="font-size: 24px; opacity: 0.95">396 KB gzip</p>
      </article>
      <article class="metric-card elevated" style="border-width: 1; padding: 16px; color: green">
        <h2 class="card-title">Test Suite</h2>
        <p class="card-value" style="font-size: 24px; opacity: 1">509 passing</p>
      </article>
    </section>

    <!-- Build comparison table -->
    <section id="comparison-table" class="panel" style="margin-top: 20px; background: none">
      <table class="data-table striped" cellPadding="8" cellSpacing="0">
        <thead>
          <tr>
            <th scope="col">Scenario</th>
            <th scope="col">Iterations</th>
            <th scope="col">Status</th>
          </tr>
        </thead>
        <tbody>
          <tr data_row="1">
            <td>pretty-print</td>
            <td>25</td>
            <td><span class="badge ok" style="color: green; padding: 2px 6px">verified</span></td>
          </tr>
          <tr data_row="2">
            <td>format-text</td>
            <td>20</td>
            <td><span class="badge ok" style="color: green; padding: 2px 6px">verified</span></td>
          </tr>
        </tbody>
      </table>
    </section>

    <form id="filter-form" class="filter-bar" autoComplete="off" noValidate>
      <label htmlFor="search-input" class="field-label">Filter scenarios</label>
      <input id="search-input" type="text" maxLength="64" readOnly value="calva" placeholder="Search..." />
      <button type="submit" class="btn primary focus:ring-2" disabled>Apply</button>
    </form>
  </main>

  <footer id="page-footer" class="footer muted" style="padding: 12px 20px; color: gray">
    <span>Calva runtime harness fixture</span>
  </footer>
</div>
`;

// ---- Scenario definitions ----

const SCENARIOS = [
  {
    name: "pretty-print",
    baseIters: 3,
    run(mod) {
      const res = mod.prettyPrint(PRETTY_PRINT_SOURCE, PRETTY_PRINT_OPTS);
      if (!res || res.error || typeof res.value !== "string" || res.value.length === 0) {
        throw new Error(`prettyPrint failed: ${JSON.stringify(res)}`);
      }
      return res.value;
    },
  },
  {
    name: "format-text",
    baseIters: 4,
    run(mod) {
      const raw = mod.formatText({
        "range-text": FORMAT_TEXT_SOURCE,
        eol: "\n",
        config: { "cljfmt-options-string": FORMAT_TEXT_CONFIG_STRING },
      });
      const res = mod.jsify(raw);
      if (
        !res ||
        res.error ||
        typeof res["range-text"] !== "string" ||
        res["range-text"].length === 0
      ) {
        throw new Error(`formatText failed: ${JSON.stringify(res)}`);
      }
      return res["range-text"];
    },
  },
  {
    name: "dart2clj",
    baseIters: 2,
    run(mod) {
      const res = mod.dart2clj(DART_WIDGET_SOURCE);
      if (
        !res ||
        res.error ||
        typeof res.result !== "string" ||
        res.result.length === 0 ||
        res.result.startsWith("Can't convert the code:")
      ) {
        throw new Error(`dart2clj failed: ${JSON.stringify(res)}`);
      }
      return res.result;
    },
  },
  {
    name: "parse-forms",
    baseIters: 100,
    run(mod) {
      const res = mod.parseForms(PARSE_FORMS_SOURCE);
      if (!Array.isArray(res) || res.length === 0) {
        throw new Error(`parseForms returned unexpected result: ${typeof res}`);
      }
      return JSON.stringify(res);
    },
  },
  {
    name: "html2hiccup",
    baseIters: 6,
    run(mod) {
      const res = mod.html2hiccup(HTML2HICCUP_DOC, HTML2HICCUP_OPTS);
      if (!res || res.error || typeof res.result !== "string" || res.result.length === 0) {
        throw new Error(`html2hiccup failed: ${JSON.stringify(res)}`);
      }
      return res.result;
    },
  },
];

const SCENARIO_BY_NAME = new Map(SCENARIOS.map((s) => [s.name, s]));

// ---- CLI & OSS_BENCH_OPTS parsing ----

function parseCliArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i++) {
    const tok = argv[i];
    if (!tok.startsWith("--")) {
      throw new Error(`Unexpected positional argument: ${tok}`);
    }
    const eqIdx = tok.indexOf("=");
    let key;
    let val;
    if (eqIdx !== -1) {
      key = tok.slice(2, eqIdx);
      val = tok.slice(eqIdx + 1);
    } else {
      key = tok.slice(2);
      if (i + 1 >= argv.length) {
        throw new Error(`Missing value for --${key}`);
      }
      val = argv[++i];
    }
    switch (key) {
      case "target":
      case "bundle":
      case "warmup":
      case "rounds":
      case "scale":
      case "scenarios":
        args[key] = val;
        break;
      default:
        throw new Error(`Unknown CLI flag: --${key}`);
    }
  }
  return args;
}

function parseNonNegativeInt(raw, label) {
  const n = Number(raw);
  if (!Number.isInteger(n) || n < 0) {
    throw new Error(`${label} must be an integer >= 0 (got ${JSON.stringify(raw)})`);
  }
  return n;
}

function parsePositiveInt(raw, label) {
  const n = Number(raw);
  if (!Number.isInteger(n) || n < 1) {
    throw new Error(`${label} must be an integer >= 1 (got ${JSON.stringify(raw)})`);
  }
  return n;
}

function parsePositiveFloat(raw, label) {
  const n = Number(raw);
  if (!Number.isFinite(n) || n <= 0) {
    throw new Error(`${label} must be a positive number (got ${JSON.stringify(raw)})`);
  }
  return n;
}

function resolveOptions(cliArgs) {
  let envOpts = {};
  const envRaw = process.env.OSS_BENCH_OPTS;
  if (envRaw && envRaw.trim().length > 0) {
    try {
      const parsed = JSON.parse(envRaw);
      if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
        throw new Error("OSS_BENCH_OPTS must be a JSON object");
      }
      envOpts = parsed;
    } catch (err) {
      throw new Error(`Failed to parse OSS_BENCH_OPTS: ${err.message}`);
    }
  }

  const target = cliArgs.target;
  if (target !== "light" && target !== "shadow") {
    throw new Error(`--target must be 'light' or 'shadow' (got ${JSON.stringify(target)})`);
  }

  const bundle = cliArgs.bundle;
  if (!bundle) {
    throw new Error("--bundle <path-to-release-js> is required");
  }
  const bundlePath = path.resolve(bundle);
  if (!fs.existsSync(bundlePath)) {
    throw new Error(`Bundle file does not exist: ${bundlePath}`);
  }

  const warmup = parseNonNegativeInt(
    cliArgs.warmup !== undefined ? cliArgs.warmup : envOpts.warmup ?? 2,
    "warmup"
  );
  const rounds = parsePositiveInt(
    cliArgs.rounds !== undefined ? cliArgs.rounds : envOpts.rounds ?? 5,
    "rounds"
  );
  const scale = parsePositiveFloat(
    cliArgs.scale !== undefined ? cliArgs.scale : envOpts.scale ?? 1.0,
    "scale"
  );

  let selectedNames = null;
  if (cliArgs.scenarios !== undefined) {
    selectedNames = cliArgs.scenarios
      .split(",")
      .map((s) => s.trim())
      .filter((s) => s.length > 0);
  } else if (envOpts.scenarios !== undefined && envOpts.scenarios !== null) {
    if (!Array.isArray(envOpts.scenarios)) {
      throw new Error("OSS_BENCH_OPTS.scenarios must be an array of scenario names or null");
    }
    selectedNames = envOpts.scenarios;
  }

  let scenarios;
  if (selectedNames === null) {
    scenarios = SCENARIOS;
  } else {
    if (selectedNames.length === 0) {
      throw new Error("scenarios filter must not be empty");
    }
    scenarios = selectedNames.map((name) => {
      const s = SCENARIO_BY_NAME.get(name);
      if (!s) {
        const valid = SCENARIOS.map((x) => x.name).join(", ");
        throw new Error(`Unknown scenario '${name}'. Valid scenarios: ${valid}`);
      }
      return s;
    });
  }

  return { target, bundlePath, warmup, rounds, scale, scenarios };
}

// ---- Bundle loading & measurement ----

async function loadBundle(target, bundlePath) {
  let mod;
  if (target === "light") {
    mod = await import(pathToFileURL(bundlePath).href);
  } else {
    const require = createRequire(import.meta.url);
    mod = require(bundlePath);
  }

  for (const fnName of [
    "prettyPrint",
    "formatText",
    "jsify",
    "dart2clj",
    "parseForms",
    "html2hiccup",
  ]) {
    if (typeof mod[fnName] !== "function") {
      throw new Error(
        `Bundle (${target}) is missing expected export '${fnName}' at ${bundlePath}`
      );
    }
  }
  return mod;
}

function sha256Prefix16(text) {
  return crypto.createHash("sha256").update(text, "utf8").digest("hex").slice(0, 16);
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function runRound(mod, scenario, iters) {
  let firstCanonical = null;
  for (let i = 0; i < iters; i++) {
    const canonical = scenario.run(mod);
    if (i === 0) {
      firstCanonical = canonical;
    } else if (canonical !== firstCanonical) {
      throw new Error(
        `Non-deterministic output in scenario '${scenario.name}' at iteration ${i}`
      );
    }
  }
  return firstCanonical;
}

function measureScenario(mod, scenario, { warmup, rounds, scale }) {
  const iters = Math.max(1, Math.round(scenario.baseIters * scale));

  // Warmup rounds (untimed)
  let warmupChecksum = null;
  for (let w = 0; w < warmup; w++) {
    const canonical = runRound(mod, scenario, iters);
    const cs = sha256Prefix16(canonical);
    if (warmupChecksum === null) {
      warmupChecksum = cs;
    } else if (cs !== warmupChecksum) {
      throw new Error(
        `Checksum mismatch during warmup in scenario '${scenario.name}' (round ${w}): expected ${warmupChecksum}, got ${cs}`
      );
    }
  }

  // Timed rounds
  const roundsMs = [];
  let expectedChecksum = null;
  for (let r = 0; r < rounds; r++) {
    const t0 = process.hrtime.bigint();
    const canonical = runRound(mod, scenario, iters);
    const t1 = process.hrtime.bigint();
    const ms = Number(t1 - t0) / 1e6;
    const cs = sha256Prefix16(canonical);

    if (expectedChecksum === null) {
      expectedChecksum = cs;
      if (warmupChecksum !== null && warmupChecksum !== expectedChecksum) {
        throw new Error(
          `Checksum mismatch between warmup (${warmupChecksum}) and round 0 (${expectedChecksum}) in scenario '${scenario.name}'`
        );
      }
    } else if (cs !== expectedChecksum) {
      throw new Error(
        `Checksum mismatch in scenario '${scenario.name}' round ${r}: expected ${expectedChecksum}, got ${cs}`
      );
    }
    roundsMs.push(ms);
  }

  return {
    name: scenario.name,
    iters,
    warmup,
    rounds_ms: roundsMs,
    median_ms: median(roundsMs),
    checksum: expectedChecksum,
  };
}

async function main() {
  const cliArgs = parseCliArgs(process.argv.slice(2));
  const opts = resolveOptions(cliArgs);
  const mod = await loadBundle(opts.target, opts.bundlePath);

  const scenarios = opts.scenarios.map((scenario) =>
    measureScenario(mod, scenario, opts)
  );

  const payload = {
    app: "calva",
    scenarios,
  };
  process.stdout.write(`__OSS_BENCH_JSON__ ${JSON.stringify(payload)}\n`);
}

main().catch((err) => {
  process.stderr.write(`calva bench error: ${err?.stack || err}\n`);
  process.exit(1);
});
