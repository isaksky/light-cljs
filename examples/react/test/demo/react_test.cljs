(ns demo.react-test
  (:require [cljs.test :refer [deftest is]]
            ["react" :as react]))

(deftest element
  (let [button (react/createElement "button" nil "Click")]
    (is (= "button" (.-type button)))
    (is (= "Click" (.. button -props -children)))))
