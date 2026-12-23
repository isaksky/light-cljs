(ns fixture.queries
  (:require [honey.sql :as sql]))

(defmacro defquery
  "Compile a literal HoneySQL statement and options into a SQL/params vector."
  [query-name statement options]
  (list 'def query-name (sql/format statement options)))
