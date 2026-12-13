const root = document.documentElement;
const base = new URL(".", document.currentScript.src);
root.classList.add("js");

const find = selector => document.querySelector(selector);

function highlight(code, source) {
  const tokens = /"(?:\\.|[^"\\])*"|;[^\n]*|:[\w./?!-]+|[\w./?!-]+|[^\w"./;:?!-]+|./g;
  const parts = document.createDocumentFragment();
  for (const match of source.matchAll(tokens)) {
    const word = match[0];
    let kind;
    if (word.startsWith(";")) kind = "comment";
    else if (word.startsWith('"')) kind = "string";
    else if (/^(:|\d)|^(true|false|nil)$/.test(word)) kind = "literal";
    else if (/^(ns|let|fn|def|defn|defonce|defmacro|if|deftest)$/.test(word)) kind = "special";
    else if (source[match.index - 1] === "(" || /\bdef\w*\s$/.test(source.slice(Math.max(0, match.index - 10), match.index))) kind = "fn";
    if (kind) {
      const span = document.createElement("span");
      span.className = kind;
      span.textContent = word;
      parts.append(span);
    } else parts.append(word);
  }
  code.replaceChildren(parts);
}

function search() {
  const dialog = find("#finder");
  const input = dialog.querySelector("input");
  const results = find("#results");
  let entries;
  function show() {
    if (!entries) return;
    const query = input.value.trim().toLowerCase();
    const terms = query.split(/\s+/);
    const matches = entries.filter(entry => query ? terms.every(word => entry.text.includes(word)) : !entry.section);
    const rank = entry => entry.heading.includes(query) ? 0 : entry.page.toLowerCase().includes(query) ? 1 : 2;
    results.replaceChildren();
    for (const item of matches.sort((a, b) => rank(a) - rank(b)).slice(0, 25)) {
      const link = document.createElement("a");
      link.href = new URL(item.href, base);
      link.textContent = item.section || item.page;
      if (item.section) {
        const parent = document.createElement("small");
        parent.textContent = item.page;
        link.append(parent);
      }
      link.onclick = () => dialog.close();
      results.append(link);
    }
    if (!matches.length) results.textContent = "No matches. Try a command, flag, or namespace.";
  }
  async function open() {
    dialog.showModal();
    input.select();
    if (!entries) {
      results.textContent = "Loading…";
      try {
        const data = await (await fetch(new URL("search.json", base))).json();
        entries = data.map(([page, section, href, body]) => ({
          page, section, href, heading: (section || page).toLowerCase(),
          text: [page, section, body].join(" ").toLowerCase()
        }));
      } catch {
        results.textContent = "Could not load the search index. Close search and try again.";
      }
    }
    show();
  }
  find("#search").onclick = open;
  input.oninput = show;
  dialog.onclick = event => { if (event.target === dialog) dialog.close(); };
  dialog.onkeydown = event => {
    const current = document.activeElement;
    if (event.key === "Enter" && current === input) {
      event.preventDefault();
      results.firstElementChild?.click();
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const next = event.key === "ArrowDown"
        ? current === input ? results.firstElementChild : current.nextElementSibling
        : current === input ? results.lastElementChild : current.previousElementSibling;
      (next || input).focus();
    }
  };
  document.addEventListener("keydown", event => {
    if (dialog.open || event.target.matches("textarea, input, [contenteditable]")) return;
    if (event.key === "/" || ((event.metaKey || event.ctrlKey) && event.key === "k")) {
      event.preventDefault();
      open();
    }
  });
}

function navigation() {
  const menu = find("#menu");
  function toggle(open) {
    root.classList.toggle("open", open);
    menu.setAttribute("aria-expanded", open);
  }
  menu.onclick = () => toggle(!root.classList.contains("open"));
  document.addEventListener("click", event => {
    if (!event.target.closest("#menu, #navigation")) toggle(false);
  });
  document.addEventListener("keydown", event => {
    if (event.key === "Escape" && root.classList.contains("open")) {
      toggle(false);
      menu.focus();
    }
  });
  const links = Array.from(document.querySelectorAll("aside nav a"));
  const sections = Array.from(document.querySelectorAll("main section"));
  function track() {
    if (innerWidth <= 1160) return;
    const end = window.scrollY + innerHeight >= root.scrollHeight - 2;
    const target = sections.find(section => "#" + section.id === location.hash);
    const current = end
      ? target && target.getBoundingClientRect().top >= 80 ? target : sections.at(-1)
      : sections.findLast(section => section.getBoundingClientRect().top <= 120) || sections[0];
    links.forEach(link => link.classList.toggle("active", link.hash === "#" + current.id));
  }
  track();
  window.addEventListener("hashchange", track);
  document.addEventListener("scroll", track, { passive: true });
  window.addEventListener("resize", track);
}

document.addEventListener("DOMContentLoaded", () => {
  for (const code of document.querySelectorAll("code.cljs")) highlight(code, code.textContent);
  for (const button of document.querySelectorAll(".copy")) {
    button.onclick = async () => {
      const block = button.closest(".code");
      const code = block.querySelector("#compiled:not([hidden]) code, .editor:not([hidden]) textarea, :scope > pre:not([hidden]) code");
      try {
        await navigator.clipboard.writeText(code.value ?? code.textContent);
        button.dataset.status = "Copied";
      } catch {
        button.dataset.status = "Copy unavailable";
      }
      setTimeout(() => delete button.dataset.status, 1600);
    };
  }
  if (find(".example")) import(new URL("example.js", base)).then(module => module.setup(highlight));
  navigation();
  search();
});
