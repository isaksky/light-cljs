// Entry wrapper for light-cljs's ESM release output, matching shadow-cljs's
// `node out/shadow.js MODE SEED ROUNDS CASES SCALE` CLI.
const out = process.env.PERSISTENT_EDITS_LIGHT_OUT ?? 'out/light';
const { default: main } = await import(new URL(`./${out}/persistent-edits.main.js`, import.meta.url));
main(...process.argv.slice(2));
