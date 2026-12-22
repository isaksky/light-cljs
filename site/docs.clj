(ns docs
  (:require [babashka.fs :as fs]
            [cheshire.core :as json]
            [clojure.data.xml :as xml]
            [clojure.string :as str]
            [hiccup2.core :as h]))

;; One HTML fragment per page. The order here also sets the reading order.
(def navigation
  [["Introduction"
    [["index" "Overview" "home"]
     ["getting-started" "Getting started" "rocket"]
     ["differences" "Differences from ClojureScript" "split"]
     ["performance" "Speed and caching" "bolt"]
     ["faq" "FAQ" "question"]]]
   ["Guides"
    [["development" "Watch and reload" "refresh"]
     ["packages" "Use npm packages" "box"]
     ["dependencies" "Add source libraries" "layers"]
     ["testing" "Run tests" "flask"]
     ["script-tags" "Run in script tags" "code"]
     ["porting" "Port a library" "branch"]]]
   ["Reference"
    [["cli" "Command line" "terminal"]
     ["configuration" "Build configuration" "sliders"]
     ["libraries" "Bundled namespaces" "book"]]]
   ["Project"
    [["acknowledgements" "Acknowledgements" "heart"]]]
   ["Technical details"
    [["cljs-semantics" "ClojureScript semantics" "split"]
     ["runtime" "Runtime & data structures" "layers"]
     ["optimizations" "Compiler optimizations" "bolt"]
     ["benchmarks" "Benchmarks" "chart"]]]])

(def github "https://github.com/isaksky/light-cljs")
(defn url [slug] (if (= "index" slug) "./" (str slug "/")))

(defn icon [kind]
  [:svg.icon {:aria-hidden "true"} [:use {:href (str "#i-" kind)}]])

(defn text [node]
  (if (string? node) node (apply str (map text (:content node)))))

(defn summary [node]
  (-> (text node) (str/replace #"\s+" " ") str/trim))

(defn children [node] (filter :tag (:content node)))

(defn read-page [dir [slug title]]
  (let [source (str "pages/" slug ".html")
        body (xml/parse-str (str "<article>" (slurp (fs/file dir source)) "</article>"))
        sections (filter #(= :section (:tag %)) (children body))]
    {:slug slug :title title :source source :body body
     :description (summary (first (children body)))
     :sections (for [section sections]
                 (let [heading (first (children section))
                       id (get-in section [:attrs :id])]
                   (when-not (and id (= :h2 (:tag heading)))
                     (throw (ex-info "Each section needs an id and an h2" {:page slug})))
                   {:id id :title (text heading) :body (summary section)}))}))

(defn check-links [pages]
  (let [targets (for [{:keys [slug sections]} pages
                      id (cons nil (map :id sections))]
                  (str (url slug) (when id (str "#" id))))
        valid (conj (set targets) "playground/")]
    (when-not (= (count targets) (count (set targets)))
      (throw (ex-info "Duplicate page or section id" {})))
    (doseq [{:keys [slug body]} pages
            node (tree-seq :tag children body)
            :let [href (get-in node [:attrs :href])]
            :when (and href (not (str/starts-with? href "https://")))]
      (when-not (valid (if (str/starts-with? href "#") (str (url slug) href) href))
        (throw (ex-info "Broken link" {:page slug :href href}))))))

(defn search-index [pages]
  (for [{:keys [title slug description sections]} pages
        section (cons nil sections)]
    [title (:title section) (str (url slug) (when section (str "#" (:id section))))
     (or (:body section) description)]))

(defn copy-button []
  [:button.copy.interactive {:type "button" :aria-label "Copy code" :title "Copy code"}
   (icon "copy")])

(defn example [source result]
  [:div.code.example
   [:div.toolbar
    [:button.tab {:id "source-tab" :aria-pressed "true"} (icon "file") "hello.cljs"]
    [:button.tab.interactive {:id "js-tab" :aria-pressed "false"} "JavaScript"]
    (copy-button)
    [:button#run.interactive (icon "play") "Run"]]
   [:div.editor
    [:pre [:code.cljs source]]
    [:textarea.interactive {:aria-label "ClojureScript source" :spellcheck "false"
                            :autocapitalize "off" :autocomplete "off" :wrap "off"} source]]
   [:pre#compiled {:hidden true} [:code]]
   [:div.result [:span "=>"] [:output {:aria-live "polite"} result]]])

(defn render-node [base {:keys [tag attrs content] :as node}]
  (if (string? node)
    node
    (let [body (map #(render-node base %) content)]
      (case tag
        :a (let [href (:href attrs)]
             [:a (if (re-find #"^(#|https://)" href) attrs (update attrs :href #(str base %))) body])
        :section (let [id (:id attrs)
                       [heading & more] (children node)]
                   [:section attrs
                    [:h2 (text heading) [:a.anchor {:href (str "#" id)
                                                   :aria-label (str "Link to " (text heading))} "#"]]
                    (map #(render-node base %) more)])
        :pre (if (:data-example attrs)
               (example (text node) (:data-example attrs))
               [:div.code
                (when-let [label (:data-file attrs)] [:div.filename (icon "file") label])
                (copy-button)
                [:pre [:code {:class (:class attrs)} (text node)]]])
        :table [:div.table-wrap [:table body]]
        [tag attrs body]))))

(defn header [base]
  [:header
   [:div.bar
    [:button#menu {:aria-label "Toggle navigation" :aria-controls "navigation" :aria-expanded "false"}
     (icon "menu")]
    [:a.brand {:href base} [:img {:src (str base "logo.svg") :alt ""}] "light-cljs"]
    [:button#search.interactive {:aria-label "Search docs"} (icon "search") [:span "Search docs"] [:kbd "/"]]
    [:a.playground {:href (str base "playground/")} (icon "play") "Playground"]
    [:a.github {:href github :aria-label "GitHub"} (icon "github") [:span "GitHub"]]
    [:button#theme.interactive {:aria-label "Toggle color theme" :title "Toggle color theme"}
     (icon "moon") (icon "sun")]]])

(defn sidebar [base slug]
  [:nav#navigation {:aria-label "Documentation"}
   (for [[label items] navigation]
     [:div.group
      [:div.group-name label]
      (for [[id title kind] items]
        [:a {:href (str base (url id)) :aria-current (when (= id slug) "page")}
         (icon kind) title])])])

(defn section-links [sections]
  (for [{:keys [id title]} sections] [:a {:href (str "#" id)} title]))

(defn outline [{:keys [sections source]}]
  [:aside
   [:nav {:aria-label "On this page"}
    [:div.side-title (icon "list") "On this page"]
    (section-links sections)]
   [:div.resources
    [:a {:href (str github "/edit/master/site/" source)} (icon "pencil") "Edit this page"]
    [:a {:href (str github "/issues")} (icon "message") "Report an issue"]]])

(defn intro [description]
  [:div.intro
   [:h1 "light-cljs"]
   [:p description]
   [:div.actions
    [:a.primary {:href "getting-started/"} "Get started" (icon "arrow")]
    [:a.secondary {:href "playground/"} (icon "play") "Playground"]]])

(defn pager [base previous next]
  [:nav.pager {:aria-label "Reading order"}
   (for [[page label] [[previous "Previous"] [next "Next"]] :when page]
     [:a {:href (str base (url (:slug page))) :rel (if (= label "Next") "next" "prev")}
      [:small label] [:span (:title page) (icon "arrow")]])])

(defn search-dialog []
  [:dialog#finder {:aria-label "Search documentation"}
   [:form {:method "dialog"} (icon "search")
    [:input {:type "search" :aria-label "Search docs" :placeholder "Search docs" :autocomplete "off"}]
    [:button "Esc"]]
   [:div#results]])

(defn layout [icons previous {:keys [slug title description body sections] :as page} next]
  (let [home? (= slug "index")
        base (if home? "./" "../")
        [lead & content] (children body)]
    (str "<!doctype html>\n"
         (h/html {:mode :html}
            [:html {:lang "en"}
             [:head
              [:meta {:charset "utf-8"}]
              [:meta {:name "viewport" :content "width=device-width, initial-scale=1"}]
              [:title (if home? "light-cljs documentation" (str title " · light-cljs"))]
              [:meta {:name "description" :content description}]
              [:link {:rel "icon" :href (str base "logo.svg")}]
              [:script {:src (str base "theme.js")}]
              [:link {:rel "stylesheet" :href (str base "theme.css")}]
              [:link {:rel "stylesheet" :href (str base "style.css")}]
              [:script {:src (str base "docs.js")}]]
             [:body
              (h/raw icons)
              [:a.skip {:href "#main"} "Skip to content"]
              (header base)
              [:div.layout
               (sidebar base slug)
               [:main#main
                (if home?
                  (intro description)
                  (list [:h1 title] (render-node base lead)
                        [:details.contents [:summary "On this page"] (section-links sections)]))
                (map #(render-node base %) content)
                (pager base previous next)
                [:footer
                 [:a {:href (str base "acknowledgements/")} "Acknowledgements"]
                 [:a {:href (str github "#license")} "License"]
                 [:a {:href "#main"} "Back to top"]]]
               (outline page)]
              (search-dialog)]]))))

(defn generate [dir dist]
  (let [pages (mapv #(read-page dir %) (mapcat second navigation))
        icons (slurp (fs/file dir "icons.svg"))]
    (check-links pages)
    (spit (fs/file dist "search.json") (json/generate-string (search-index pages)))
    (doseq [[prev page next] (partition 3 1 (concat [nil] pages [nil]))]
      (let [out (fs/path dist (url (:slug page)))]
        (fs/create-dirs out)
        (spit (fs/file out "index.html") (layout icons prev page next))))))
