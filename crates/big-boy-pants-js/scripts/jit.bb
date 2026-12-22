#!/usr/bin/env bb
;; Reuse the caller's standalone runner or interactive compiler session.
(require '[cheshire.core :as json] '[babashka.fs :as fs] '[babashka.process :as process] '[clojure.string :as str])

(def cases
  [["sum" "let s = 0; for (let i = 0; i < 10001; i++) s += i; return s;" 50005000]
   ["parallel assignments"
    "let x=1, y=2, t, saved, i=0;
     for (; i<12000; i++) { t=x; x=y; y=t; saved=i+x; if (i>=8050) break; }
     return x===2 && y===1 && t===1 && saved===8052 && i===8050 ? 1 : 0;" 1]
   ["unordered equality"
    "let i=0; while (i<10000) { if (0/(i-7421) === 0) i++; else break; } return i;" 7421]
   ["unordered less"
    "let i=0; while (i<10000) { if (0/(i-8333) < 1) i++; else break; } return i;" 8333]
   ["negative zero"
    "let x=0; for (let i=10001; i>0; i--) x=-x; return 1/x<0 ? 1 : 0;" 1]
   ["integer operators"
    "let a=-12.625,b=13,c=-1;
     for(let i=0;i<12999;i++){
       a=((a^b)+(i&1023))|0;
       b=((b<<i)^(a>>i))>>>0;
       c=c^((i*3.9+549755813887)>>>i);
     }
     return a===-1571395889 && b===4152494875 && c===13633 ? 1 : 0;" 1]
   ["signed integer recurrence"
    "let s=0;
     for(let i=0;i<8000;i++) s=((s<<5)-s+(i&255))|0;
     return s===1195167648 ? 1 : 0;" 1]
   ["unsigned shift by zero"
    "let s=4200000000;
     for(let i=0;i<6200;i++) s=(s-1234567890)>>>0;
     return s===3510803472 ? 1 : 0;" 1]
   ["widening sum"
    "let i=0, s=562949952421312;
     for (; !(i>=15000); i++) s+=i;
     return i===15000 && s===562950064913812 ? 1 : 0;" 1]
   ["fractional induction"
    "let s=0;
     for(let i=-4000.5;i<4410.5;i++) s=(s^i)|0;
     return s;" 1]
   ["integer guard exit"
    "let a=-3,b=1,i=0;
     for(;i<15555;i++){
       let saved=a; a=(b^i)>>(32+i); b=saved;
       if(i===9817) break;
     }
     return i===9817 && a===-1 && b===0 ? 1 : 0;" 1]
   ["unsigned conversion becomes nonfinite"
    "let a=1, x=0;
     for(let i=0;i<9400;i++){ x=a>>>i; a=a*1.125; }
     return x;" 0]
   ["remainder negative zero"
    "let x=0, s=0;
     for(let i=0;i<9900;i++){x=(i-9906)%7; s+=x;}
     return 1/x<0 ? s : 0;" -29695]
   ["remainder overflow"
    "let x=0; for(let i=0;i<9500;i++) x=(-2147474149-i)%-1;
     return 1/x<0 ? 1 : 0;" 1]
   ["remainder guard"
    "let s=0; for(let i=0;i<8832;i++) s+=i%(i-8211);
     return s===s ? 0 : 1;" 1]
   ["instruction limit"
    "let s=0; for (let i=0; i<1000000; i++) s+=i; return s;" :limit]])

(defn run-case [runner file mode]
  (process/shell {:extra-env {"BBP_JIT" mode} :continue true :out :string :err :string}
                 runner (str file)))

(defn check-loops [[runner flag & extra]]
  (assert (and runner (nil? extra) (or (nil? flag) (= flag "--require-native")))
          "Usage: bb jit.bb EXECUTE [--require-native]")
  (fs/with-temp-dir [dir {}]
    (let [file (fs/path dir "case.js")
          iterations
          (for [[label body answer] cases]
            (do (spit (str file) (str "(() => {" body "})()"))
                (let [expected (run-case runner file "off")
                      checked (run-case runner file "verify")
                      result (str/trim (:out expected))]
                  (assert (if (= :limit answer)
                            (and (= 1 (:exit expected)) (str/starts-with? result "exception:Fault.InstructionLimit:"))
                            (and (zero? (:exit expected)) (= result (str "number:" answer ".0"))))
                          (str label " interpreter " result " " (:err expected)))
                  (assert (= (select-keys checked [:exit :out]) (select-keys expected [:exit :out]))
                          (str label " " (:out checked) " " (:err checked)))
                  (when (and flag (= label "signed integer recurrence"))
                    (assert (re-find #"integer=[1-9]\d*" (:err checked))
                            (str "Expected a native integer plan. " (:err checked))))
                  (or (some-> (re-find #"iterations=(\d+)" (:err checked)) second parse-long) 0))))
          total (reduce + iterations)]
      (when flag (assert (pos? total) "This runner executed no native loop iterations"))
      (println (count cases) "matched cases," total "verified native iterations"))))

;; A fragment crosses convert, leaves a live operand at callback, and
;; resumes after it. Switch the exit from a builtin to inlineable JS,
;; then to a throwing callback. Move captured values during collection,
;; and change both the nested function and shape.
(def fragment-probe
  "rt => {
  \"use strict\";
  // An empty array can share the old prototype's shape. Its virtual
  // length shadows both a deeper property and a cached absence.
  for (const base of [Object.prototype,{length:42}]) {
    const obj=Object.create(Object.create(base)), a=[];
    a.length=9;
    Object.setPrototypeOf(a,base);
    const readProps=(o,k)=>[o.length,o[k],o.marker];
    for (let i=0;i<12;i++) {
      if (i===4) Object.setPrototypeOf(obj,a);
      obj.marker=i;
      if (i===8) globalThis.collectNow();
      const values=readProps(obj,'length'), expected=i<4?base.length:9;
      if (values[0]!==expected || values[1]!==expected || values[2]!==i) throw Error('cached property');
    }
  }
  let calls=0, gets=0, caught=0, sum=0;
  function bump(n) { return n+1; }
  function other(n) { return n-1; }
  function effect(n) {
    ++calls;
    if (calls%79===0) throw n;
    return n+5;
  }
  function make(offset) {
    return function run(p, n, convert, callback) {
      let x=p.x+n, y=p.y+x;
      const saved=x;
      x=y; y=saved;
      const value=convert(x)+offset;
      return y+callback(value)+x+p.x+offset;
    };
  }
  const a=make(2), b=make(11);
  const p={x:3,y:7};
  for (let i=0;i<2800;i++) {
    if (i===850 || i===1830) globalThis.collectNow();
    if (i===2100) Object.defineProperty(p,'x',{get(){gets++;return 9;}});
    const run=i%2?a:b;
    const convert=i===1200?other:bump;
    const callback=i<1000?Math.abs:i<1600?bump:effect;
    try { sum+=run(p,i,convert,callback); }
    catch (e) { caught++; sum+=e; }
  }
  // A newly pushed operand can share its row number with a temporary.
  // Native exits must write that operand as well as moved values.
  function forward(cb,p,n) { return cb(p.x,n,n,n,n,n,n); }
  const point={x:17};
  let total=0;
  for (let i=0;i<800;i++) total+=forward(Math.max,point,1);
  // Vary a dynamic index, then force misses on non-integers, a hole
  // and an accessor. Materialize strict arguments after the prefix.
  function read(xs,k,x,cb) {
    const v=xs[k], n=x+4, m=n+7, t=x+m;
    return cb(v===undefined ? -7 : v,t,arguments.length);
  }
  const xs=[1,3,5,7,9,11,13,15];
  const bad=[1.25,-1,NaN,Infinity,'0',2147483648,4294967296,null,undefined,{},-0];
  let indexed=0, reads=0;
  for (let i=0;i<3200;i++) {
    if (i===900) globalThis.collectNow();
    if (i===2300) delete xs[2];
    if (i===2600) Object.defineProperty(xs,'3',{get(){reads++;return 42;}});
    const k=i>=1700 && i<1711 ? bad[i-1700] : i%8;
    indexed+=read(xs,k,i,(a,b,c)=>a+b+c);
  }
  const arr=[], out=[];
  for (let i=0;i<5000;i++) arr.push({a:i+1,b:i*2});
  for (let i=0;i<arr.length;i++) {
    const q=arr[i], x=q.a+q.b, t=x-1;
    out[i]=t;
  }
  // Keep the recorded key at slot zero as the run grows past 4096.
  function dictionary(o,i) {
    const a=o.slot,b=i+1,c=a+b,d=c+2;
    return c+d+(typeof undefined==='undefined'?1:0);
  }
  const dict={slot:7,drop:1}; delete dict.drop;
  let result=0;
  for(let i=0;i<1400;i++){
    if(i===1100) for(let j=0;j<4096;j++) dict['k'+j]=j;
    if(i===1200) globalThis.collectNow();
    result+=dictionary(dict,i);
  }
  let acc=0;
  for (let i=0;i<out.length;i++) acc+=out[i]+arr[i].a;
  return [sum,calls,gets,caught,total,indexed,reads,acc,result].join();
}")

(defn fragment-input [image]
  (let [out (java.io.ByteArrayOutputStream.)]
    (doseq [bytes [(fs/read-all-bytes image)
                   (.getBytes (json/generate-string ["call" "installGC" ["collectNow"]]) "UTF-8")
                   (.getBytes (json/generate-string ["call" "evaluate" [fragment-probe]]) "UTF-8")
                   (.getBytes (json/generate-string ["call" "print" [1]]) "UTF-8")]]
      (.write out (.getBytes (str (alength bytes) "\n") "UTF-8"))
      (.write out bytes))
    (java.io.ByteArrayInputStream. (.toByteArray out))))

(defn check-fragments [runner image flag]
  (let [expected (json/generate-string (json/generate-string "11823689,1200,1391,15,13600,10311523,75,49995000,1985200"))]
    (doseq [[mode fragments] [["off" "off"] ["verify" "off"] ["verify" "on"]]]
      (let [{:keys [exit out err]} (process/shell {:extra-env {"BBP_JIT" mode "BBP_JIT_FRAGMENTS" fragments}
                                                   :in (fragment-input image) :continue true
                                                   :out :string :err :string}
                                                  runner "--application" "67108864" "1048576")]
        (assert (and (zero? exit) (= expected (last (str/split-lines out))))
                (str "fragment " mode " " out " " err))
        (when (= fragments "off")
          (assert (not (str/includes? err "BBP fragments")) err))
        (when (and flag (= fragments "on"))
          (assert (re-find #"BBP fragments .*hits=[1-9]\d* .*nested=[1-9]\d* misses=[1-9]\d*" err)
                  (str "Expected native hits, nested calls and guard misses. " err)))))
    (println "Verified callback results and side effects")))

(let [[runner mode image flag & extra] *command-line-args*]
  (if (= mode "--fragments")
    (do (assert (and image (empty? extra) (or (nil? flag) (= flag "--require-native")))
                "Usage: bb jit.bb SESSION --fragments SERVICES.gsp [--require-native]")
        (check-fragments runner image flag))
    (check-loops *command-line-args*)))
