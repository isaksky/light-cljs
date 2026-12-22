(ns app.state
  "Application state preserved across reloads by `defonce`.")

(defonce state (atom {:clicks 0}))

(defn click!
  "Increment the click count."
  []
  (swap! state update :clicks inc))
