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

function benchmark() {
  const figure = find(".live-bench");
  if (!figure) return;
  const scenarios = [[6.35, 41.54], [5.19, 38.85], [1.26, 41.67]];
  const tabs = figure.querySelectorAll("[data-build]");
  const bars = Array.from(figure.querySelectorAll(".plot .row"));
  const control = figure.querySelector("#playback");
  const clock = figure.querySelector(".axis time");
  const ticks = figure.querySelectorAll(".axis span");
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const icons = {
    Pause: '<path d="M3 2h3.5v12H3zm6.5 0H13v12H9.5z"/>',
    Resume: '<path d="M3 1v14l11-7z"/>',
    Replay: '<path d="M2 2v4.5h4.5M2.5 6a6 6 0 1 1 0 4" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linecap="round" stroke-linejoin="round"/>'
  };
  let times, elapsed, start, frame, duration, state;
  function setState(name) {
    state = name;
    control.innerHTML = '<svg aria-hidden="true" viewBox="0 0 16 16">' + icons[name] + "</svg>" + name;
    control.setAttribute("aria-label", name + " benchmark animation");
    control.hidden = false;
  }
  function draw() {
    bars.forEach((row, index) => {
      row.querySelector("em").style.transform = "scaleX(" + Math.min(1, elapsed / times[index]) + ")";
    });
    const complete = elapsed >= duration;
    clock.hidden = complete;
    const width = clock.parentElement.clientWidth;
    ticks.forEach((tick, index) => {
      const distance = Math.abs(elapsed - index * 15) * width / 45;
      tick.style.visibility = !complete && distance < 33 ? "hidden" : "";
    });
    if (complete) return;
    clock.style.left = (elapsed / 45 * 100) + "%";
    const label = (Math.floor(elapsed * 10) / 10).toFixed(1) + "s";
    if (label !== clock.textContent) clock.textContent = label;
  }
  function update(now) {
    elapsed = Math.min(duration, Math.max(0, (now - start) / 1000));
    draw();
    if (elapsed < duration) frame = requestAnimationFrame(update);
    else setState("Replay");
  }
  function play() {
    cancelAnimationFrame(frame);
    start = performance.now() - elapsed * 1000;
    setState("Pause");
    update(start + elapsed * 1000);
  }
  function select(index) {
    cancelAnimationFrame(frame);
    times = scenarios[index];
    duration = Math.max(...times);
    tabs.forEach((tab, i) => tab.setAttribute("aria-pressed", i === index));
    bars.forEach((row, i) => {
      row.querySelector("i").style.width = (times[i] / 45 * 100) + "%";
      row.querySelector("b").textContent = times[i].toFixed(2) + " s";
    });
    if (reduced.matches) {
      elapsed = duration;
      draw();
      setState("Replay");
    } else {
      elapsed = 0;
      play();
    }
  }
  control.onclick = () => {
    if (state === "Pause") {
      cancelAnimationFrame(frame);
      setState("Resume");
    } else {
      if (state === "Replay") elapsed = 0;
      play();
    }
  };
  tabs.forEach((tab, i) => { tab.onclick = () => select(i); });
  reduced.addEventListener("change", () => select(scenarios.indexOf(times)));
  select(0);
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
  benchmark();
  navigation();
  search();
});
