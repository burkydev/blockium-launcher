const fs = require('fs');
const { parse, compileScript } = require('vue/compiler-sfc');
const p = 'src/App.vue';
let src = fs.readFileSync(p, 'utf8');
const scriptStart = src.indexOf('<script setup>') + '<script setup>'.length;
function errPos(text) {
  const { descriptor } = parse(text, { filename: p });
  try { compileScript(descriptor, { id: 'x' }); return null; }
  catch (e) {
    // error location is relative to script content
    const m = e.message.match(/\((\d+):(\d+)\)/);
    if (!m) return { msg: e.message.split('\n')[0] };
    return { line: +m[1], col: +m[2] };
  }
}
let fixed = 0;
for (let iter = 0; iter < 400; iter++) {
  const info = errPos(src);
  if (!info) { console.log('OK after', fixed, 'insertions'); break; }
  if (!info.line) { console.log('UNRESOLVED', info.msg); break; }
  // compute absolute offset of script-relative line:col
  const script = src.slice(scriptStart, src.indexOf('</script>'));
  const lines = script.split('\n');
  let off = 0;
  for (let i = 0; i < info.line - 1; i++) off += lines[i].length + 1;
  off += info.col;
  const abs = scriptStart + off;
  if (src[abs] === '\n') { console.log('no progress at', abs); break; }
  src = src.slice(0, abs) + '\n' + src.slice(abs);
  fixed++;
}
fs.writeFileSync(p, src);
console.log('fixed insertions:', fixed, 'len', src.length);
