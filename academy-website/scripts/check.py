#!/usr/bin/env python3
"""Validate the complete offline artifact, evidence freshness and coverage boundaries."""
from pathlib import Path
from html.parser import HTMLParser
from urllib.parse import urlparse,unquote
import json,re,hashlib,zipfile,struct,sys
site=Path(__file__).resolve().parents[1];root=site.parent;dist=site/'dist';errors=[];checks=0
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def check(ok,message):
 global checks
 checks+=1
 if not ok:errors.append(message)
class Page(HTMLParser):
 def __init__(self,p):
  super().__init__();self.p=p;self.base=p.parent;self.ids=set();self.links=[];self.h1=0;self.viewport=False;self.images=0;self.text='';self.feed(p.read_text())
 def handle_starttag(self,tag,items):
  a=dict(items)
  if tag=='base':self.base=(self.p.parent/unquote(a['href'])).resolve()
  if'id'in a:
   check(a['id']not in self.ids,f'Duplicate ID {self.p}: {a["id"]}');self.ids.add(a['id'])
  if tag=='h1':self.h1+=1
  if tag=='meta'and a.get('name')=='viewport':self.viewport=True
  if tag=='img':self.images+=1;check(bool(a.get('alt')),f'Missing alt {self.p}')
  for key in ['href','src']:
   if key in a and tag!='base':self.links.append(a[key])
 def handle_data(self,data):self.text+=data+' '
pages={p.resolve():Page(p)for p in dist.rglob('*.html')};link_count=0
for p,doc in pages.items():
 check(doc.h1==1,f'Expected1H1 {p}: {doc.h1}');check(doc.viewport,f'Missingviewport{p}')
 check(not re.search(r'\b(?:TODO|lorem ipsum|undefined|NaN|coming soon)\b',doc.text,re.I),f'Placeholder or invalid value in {p}')
 check('/Users/'not in p.read_text(),f'Private local path leaked in {p}')
 for url in doc.links:
  parsed=urlparse(url)
  if parsed.scheme in ['mailto','tel','data']:continue
  check(not parsed.scheme and not parsed.netloc,f'External runtime resource/link {p}: {url}')
  if parsed.scheme or parsed.netloc:continue
  target=(doc.base/unquote(parsed.path)).resolve()if parsed.path else doc.base/'index.html'
  if target.is_dir():target=target/'index.html'
  link_count+=1;check(target.exists(),f'Broken local link {p.relative_to(dist)}: {url}')
  if parsed.fragment and target in pages:check(unquote(parsed.fragment)in pages[target].ids,f'Broken fragment {p.relative_to(dist)}: {url}')
manifest=json.loads((dist/'documentation-manifest.json').read_text());registry=json.loads((site/'content/registry.json').read_text());inventory=json.loads((site/'content/source-inventory.json').read_text());build=json.loads((site/'content/build-report.json').read_text());screens=json.loads((site/'content/screens.json').read_text());previews=json.loads((site/'content/previews.json').read_text())
byid={p['id']:p for p in build['pages']};toolids={t['id']for t in registry['tools']}
check(len(manifest['tools'])==24,'Current24toolregistryexpected');check(toolids=={t['id']for t in manifest['tools']},'Undocumentedtool')
for t in manifest['tools']:check(t.get('page')in byid,f'No page for tool {t["id"]}')
review=json.loads((site/'content/source-review.json').read_text())
reviewed_files={f['path']:f['sha256']for f in review['sourceFiles']}
reviewed_controls={c['id']for c in review['controls']}
for f in inventory['files']:check(reviewed_files.get(f['path'])==f['sha256'],f'Source review required: {f["path"]}; review its manual pages before updating source-review.json')
for c in manifest['controls']:check(c['id']in reviewed_controls,f'New undocumented control occurrence: {c["label"]} in {c["file"]}')
current_binary=sha(root/'target/release/rig-lab-editor')
for f in inventory['files']:check((root/f['path']).is_file()and sha(root/f['path'])==f['sha256'],f'Source inventory stale: {f["path"]}; run inventory.py after reviewing changes')
for c in manifest['controls']:check(c['page']in byid,f'Unmapped control {c["id"]}')
check(manifest['channels']==inventory['channels'],'Channel registry stale');check(len(manifest['channels'])==29,'Expected29currenttypedchannels')
for name,defaults in registry['defaults'].items():check(defaults==manifest['defaults'][name],f'Stale defaults {name}')
projects=manifest['samples']['stages'];check(len(projects)==63,'Expected63stagefiles');check(len({p['project']for p in projects})==21,'Expected21projects')
for p in projects:
 file=dist/p['src'];check(file.is_file()and sha(file)==p['sha256'],f'Invalid/stale sample {p["src"]}')
 if not file.is_file():continue
 try:
  z=zipfile.ZipFile(file);d=json.loads(z.read('manifest.json'))['document'];check(d['version']==20,f'Noncurrentschema {file}')
  check(d['animation']['shot']==p['shot'],f'Shotmismatch{file}')
  check(d['animation']['shot']['start']<d['animation']['shot']['end'],f'Invalidshot{file}')
  # Native generator already usedDocument::validate, exactprojectIo roundtrip andevaluate_frame.
 except Exception as e:errors.append(f'Corrupt sample {file}: {e}')
native=manifest['nativeValidation'];check(native['passed']and native['projects']==73,'Native project validation incomplete')
for item in native['results']:check((dist/item['src']).is_file()and sha(dist/item['src'])==item['sha256'],f'Native validation stale: {item["src"]}')
for item in manifest['references']+manifest['studies']:check((dist/item['src']).is_file()and sha(dist/item['src'])==item['sha256'],f'Asset provenance stale: {item["src"]}')
for id,s in screens.items():
 target=dist/s['src'];project=root/s['sourceProject'];check(s['binarySha256']==current_binary,f'Screenshot from outdated editor binary: {id}');check(s.get('native')and s['version']==registry['version'],f'Stale screenshot version {id}');check(target.is_file()and sha(target)==s['sha256'],f'Screenshot integrity {id}');check(project.is_file()and sha(project)==s['projectSha256'],f'Screenshot source changed {id}')
 if target.exists():
  raw=target.read_bytes();check(raw[:8]==b'\x89PNG\r\n\x1a\n',f'InvalidPNG{id}');w,h=struct.unpack('>II',raw[16:24]);check(w>=1200 and h>=700,f'Screenshottoosmall{id}')
for p in projects:check(p['project']+'-'+p['stage']in screens,f'Missingtutorialscreen{p["project"]}-{p["stage"]}')
for t in registry['tools']:check('tool-'+t['id']in screens,f'Missingtoolscreen{t["id"]}')
for id,p in previews.items():
 check(id in byid,f'Unknownpreview{id}');check(bool(p['frames']),f'Emptypreview{id}')
 sample=next(x for x in projects if x['project']==id and x['stage']=='finished');check(p['projectSha256']==sample['sha256'],f'Stalenativepreview{id}')
 for f in {x['src']:x for x in p['frames']}.values():check((dist/f['src']).is_file()and sha(dist/f['src'])==f['sha256'],f'Previewintegrity{f["src"]}')
for file in (dist/'assets').glob('*.js'):
 txt=file.read_text();check(not re.search(r'\bfetch\(|XMLHttpRequest|https?://',txt),f'Network dependency in{file}')
claim_patterns=[r'\bcan (?:open|import|load|save) (?:native )?\.moho\b',r'\bsupports? (?:native )?Moho (?:projects|scripts)\b',r'\bincludes? (?:a )?virtual webcam (?:output|driver)\b',r'\bsupports? live gamepad (?:pose|performance)\b']
for file,doc in pages.items():
 for pattern in claim_patterns:
  for match in re.finditer(pattern,doc.text,re.I):
   preceding=doc.text[max(0,match.start()-45):match.start()]
   check(bool(re.search(r'not|no |unavailable|without',preceding,re.I)),f'Unsupported positive feature claim: {file.relative_to(dist)}: {match.group(0)}')
for feature in review['unavailableFeatures']:
 target=dist/'manual'/f'{feature["page"]}.html';check(target.exists()and feature['search'].lower()in pages[target.resolve()].text.lower(),f'Missing unsupported-feature boundary: {feature["id"]}')
for f,h in json.loads((root/'output/academy-before.json').read_text())['preservedProjects'].items():check(sha(root/'output'/f'{f}.riglab')==h,f'Original practice project altered {f}')
report={'version':registry['version'],'passed':not errors,'checks':checks,'htmlPages':len(pages),'localReferences':link_count,'screenshots':len(screens),'nativeProjectStages':len(projects),'nativeRenderedPreviews':len(previews),'coverage':manifest['coverage'],'errors':errors}
(site/'content/check-report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
sys.exit(bool(errors))
