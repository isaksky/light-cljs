#!/usr/bin/env bb
;; The caller supplies the standalone runner so these probes reuse its build.
(require '[babashka.fs :as fs] '[babashka.process :as process] '[clojure.string :as str])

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

(let [[runner flag & extra] *command-line-args*]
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
