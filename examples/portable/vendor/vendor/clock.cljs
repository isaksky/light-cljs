(ns vendor.clock
  "Simulated upstream ClojureScript file using the Google Closure Library.
  Never read by light-cljs because overrides/vendor/clock.lcljs overrides it."
  (:require [goog.string :as gstring]
            [goog.string.format]))

(defn format-hhmm [hours minutes]
  (gstring/format "%02d:%02d" hours minutes))
