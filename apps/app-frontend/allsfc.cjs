const fs=require('fs'); const path=require('path');
const {parse,compileScript}=require('vue/compiler-sfc');
function walk(d, out=[]){ for(const e of fs.readdirSync(d,{withFileTypes:true})){ const p=path.join(d,e.name); if(e.isDirectory()) { if(e.name==='node_modules') continue; walk(p,out);} else if(e.name.endsWith('.vue')) out.push(p);} return out; }
const files=walk('src'); let bad=0;
for(const f of files){
  const src=fs.readFileSync(f,'utf8');
  const {descriptor,errors}=parse(src,{filename:f});
  if(errors.length){ console.log('PARSE',f,errors[0].message); bad++; continue; }
  if(!descriptor.scriptSetup && !descriptor.script) continue;
  try{ compileScript(descriptor,{id:'x'}); } catch(e){ console.log('COMPILE',f,'::',e.message.split('\n')[0]); bad++; }
}
console.log('dosya',files.length,'hatali',bad);
