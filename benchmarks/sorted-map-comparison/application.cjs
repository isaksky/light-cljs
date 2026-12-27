const {spawnSync} = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const {pathToFileURL} = require('node:url');
const zlib = require('node:zlib');
const assert = require('node:assert/strict');

if (process.argv[2] === 'worker') {
  const url = pathToFileURL(path.resolve(process.argv[3]));
  const start = performance.now();
  import(url).then(({default: main}) => {
    const loaded = performance.now();
    main('42', '3');
    console.log(JSON.stringify([loaded - start, performance.now() - start]));
  });
} else {
  const raw = {};
  for (const variant of ['control', 'maps']) {
    let checksum;
    for (let i = 0; i < 15; i++) {
      for (const compiler of i % 2 ? ['base', 'candidate'] : ['candidate', 'base']) {
        const name = compiler + '-' + variant, file = path.join(process.argv[2], name + '.mjs');
        if (!raw[name]) {
          const bytes = fs.readFileSync(file);
          raw[name] = {bytes: bytes.length, gzip9: zlib.gzipSync(bytes, {level: 9}).length,
            brotli11: zlib.brotliCompressSync(bytes).length, load: []};
        }
        const child = spawnSync(process.execPath, [__filename, 'worker', file],
          {encoding: 'utf8', env: {...process.env, NODE_DISABLE_COMPILE_CACHE: '1'}});
        assert.equal(child.status, 0, child.stderr.slice(-3000));
        const [output, timings] = child.stdout.trim().split('\n');
        checksum ??= output;
        assert.equal(output, checksum);
        raw[name].output = output;
        raw[name].load.push(JSON.parse(timings));
      }
    }
  }
  console.log(JSON.stringify(raw, null, 2));
}
