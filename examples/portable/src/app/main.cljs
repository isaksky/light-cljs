(ns app.main
  "Entry namespace for the portable-source example."
  (:require [app.format :refer [with-tag]]
            [vendor.clock :as clock]))

(defn summary []
  (with-tag "meeting" (clock/format-hhmm 9 5)))

(defn start []
  (let [line (summary)]
    (js/console.log line)
    line))

(start)
