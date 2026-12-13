(() => {
  const root = document.documentElement;
  root.dataset.theme = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  try {
    root.dataset.theme = localStorage.getItem("docs-theme") || root.dataset.theme;
  } catch { /* Storage is optional. */ }

  document.addEventListener("DOMContentLoaded", () => {
    document.querySelector("#theme").onclick = () => {
      root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
      try { localStorage.setItem("docs-theme", root.dataset.theme); } catch {}
    };
  });
})();
