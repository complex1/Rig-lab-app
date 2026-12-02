import fs from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const site=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..'),dist=path.join(site,'dist');
async function all(dir){const output=[];for(const entry of await fs.readdir(dir,{withFileTypes:true})){const p=path.join(dir,entry.name);output.push(...entry.isDirectory()?await all(p):[p]);}return output;}
const files=await all(dist),html=files.filter(p=>p.endsWith('.html'));const failures=[];
let checked=0;
for(const file of html){
 const content=await fs.readFile(file,'utf8');
 const base=content.match(/<base href="([^"]+)"/)[1];
 if((content.match(/<h1[ >]/g)||[]).length!==1)failures.push(`${file}: expected one H1`);
 if(!content.includes('name="viewport"'))failures.push(`${file}: no viewport`);
 for(const match of content.replace(/<base[^>]*>/g,'').matchAll(/(?:href|src)="([^"]*)"/g)){
  const link=match[1].replaceAll('&amp;','&');
  if(!link||link.startsWith('http')||link.startsWith('data:')||link.startsWith('mailto:'))continue;
  const url=new URL(link,new URL(base,'https://local.invalid/'+path.relative(dist,file)));
  const target=path.join(dist,decodeURIComponent(url.pathname));
  try{const data=await fs.readFile(target);if(url.hash&&target.endsWith('.html')&&!data.toString().includes(`id="${decodeURIComponent(url.hash.slice(1))}"`))failures.push(`${file}: missing fragment ${link}`);checked++;}catch{failures.push(`${file}: missing ${link}`);}
 }
 for(const match of content.matchAll(/<img\b([^>]+)>/g))if(!/\balt="/.test(match[1]))failures.push(`${file}: missing image alt`);
 if(/TODO|lorem ipsum|undefined|NaN/.test(content))failures.push(`${file}: unfinished/invalid content`);
 if(content.includes('/Users/')||content.includes('Bearer ')||content.includes('ghs_'))failures.push(`${file}: unexpected machine/private data`);
}
const refs=[...(await import('../content/reference-draw-rig.mjs')).default,...(await import('../content/reference-animate-deliver.mjs')).default];
const tutorials=(await import('../content/tutorials.mjs')).default;
for(const r of refs){if(!r.properties.length||!r.pitfalls.length||!r.limits.length||!r.steps.length||!r.sections.length)failures.push(`${r.id}: incomplete reference`);}
for(const t of tutorials){const steps=new Set();for(const s of t.steps){if(steps.has(s.id))failures.push(`${t.id}: duplicate step ${s.id}`);steps.add(s.id);if(!s.actions.length||!s.paragraphs.length||!s.check||!s.caption)failures.push(`${t.id}/${s.id}: incomplete step`);}}
const images=files.filter(p=>p.includes('/screens/')&&p.endsWith('.png'));
if(images.length!==49)failures.push('Expected 49 native screenshots');
for(let n=0;n<24;n++)try{await fs.access(path.join(dist,`assets/walk/frame_${String(n).padStart(6,'0')}.png`));}catch{failures.push(`Missing walk frame ${n}`);}
if(failures.length)throw Error(failures.join('\n'));
const report={date:'2026-11-28',version:'0.13.0',htmlPages:html.length,localLinksAndFragments:checked,screenshots:images.length,articles:refs.length,propertyRows:refs.reduce((a,r)=>a+r.properties.length,0),tutorials:tutorials.length,steps:tutorials.reduce((a,t)=>a+t.steps.length,0),walkFrames:24,staticChecksPassed:true,applicationSourceIncludedInSite:false};
await fs.writeFile(path.join(site,'content/check-report.json'),JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify(report));
