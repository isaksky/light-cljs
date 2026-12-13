import { loadCompiler } from "./playground/compiler.js";

function evaluate(js, output) {
  return new Promise(resolve => {
    const worker = new Worker(new URL("./playground/worker.js", import.meta.url));
    const lines = [];
    const timer = setTimeout(() => finish("Stopped after 10 seconds."), 10000);
    function finish(text) {
      clearTimeout(timer);
      worker.terminate();
      output.textContent = [...lines, text].join("\n");
      resolve();
    }
    worker.onmessage = ({ data }) => {
      if (data.type === "console") {
        if (lines.length < 100) lines.push(data.text);
      } else finish(data.text);
    };
    worker.onerror = event => finish(event.message);
    worker.postMessage({ js });
  });
}

export function setup(highlight) {
  const editor = document.querySelector(".editor");
  const source = editor.querySelector("textarea");
  const pre = editor.querySelector("pre");
  const sourceTab = document.querySelector("#source-tab");
  const jsTab = document.querySelector("#js-tab");
  const compiled = document.querySelector("#compiled");
  const run = document.querySelector("#run");
  const output = document.querySelector(".example output");
  pre.setAttribute("aria-hidden", "true");
  let compiler;

  function view(js) {
    editor.hidden = js;
    compiled.hidden = !js;
    sourceTab.setAttribute("aria-pressed", !js);
    jsTab.setAttribute("aria-pressed", js);
  }

  async function build(showJS) {
    const previous = output.textContent;
    run.disabled = jsTab.disabled = source.readOnly = true;
    try {
      if (!compiler) {
        output.textContent = "Loading the compiler…";
        compiler = await loadCompiler();
      }
      output.textContent = "Compiling…";
      const { status, result, error } = await compiler.compile({
        paths: ["hello.cljs"], sources: [source.value], entry: "hello",
        optimize: "advanced", warnings: false, pseudo: true, sizes: false
      });
      if (status !== "done" || result.error) throw new Error(error || result?.error || "Compile stopped.");
      compiled.querySelector("code").textContent = result.js;
      if (showJS) {
        view(true);
        output.textContent = previous;
      } else {
        output.textContent = "Running…";
        await evaluate(result.js, output);
      }
    } catch (error) {
      view(false);
      output.textContent = error.message;
    } finally {
      run.disabled = jsTab.disabled = source.readOnly = false;
    }
  }
  source.oninput = () => {
    highlight(pre.querySelector("code"), source.value + "\n");
    output.textContent = "Select Run to evaluate your changes.";
  };
  source.onscroll = () => {
    pre.scrollTop = source.scrollTop;
    pre.scrollLeft = source.scrollLeft;
  };
  source.onkeydown = e => {
    if ((e.metaKey || e.ctrlKey) && e.key === "Enter" && !run.disabled) {
      e.preventDefault();
      build(false);
    }
  };
  run.onclick = () => build(false);
  jsTab.onclick = () => build(true);
  sourceTab.onclick = () => view(false);
}
