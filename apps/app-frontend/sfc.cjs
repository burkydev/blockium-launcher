const fs = require('fs');
const { parse, compileScript } = require('vue/compiler-sfc');
const p = 'src/App.vue';
function check() {
  const src = fs.readFileSync(p, 'utf8');
  const { descriptor } = parse(src, { filename: p });
  try { compileScript(descriptor, { id: 'x' }); return null; }
  catch (e) {
    const m = e.message.match(/\((\d+):(\d+)\)/);
    return m ? { line: +m[1], col: +m[2], msg: e.message.split('\n')[0] } : { msg: e.message.slice(0,200) };
  }
}
console.log(JSON.stringify(check()));
