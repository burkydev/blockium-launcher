const fs=require('fs');
const src=fs.readFileSync('src/App.vue','utf8');
const s=src.indexOf('<script setup>')+'<script setup>'.length;
const script=src.slice(s, src.indexOf('</script>'));
const lines=script.split('\n');
for(let i=380;i<420;i++) console.log(String(i).padStart(4), JSON.stringify(lines[i]));
