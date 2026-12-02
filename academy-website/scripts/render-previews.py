#!/usr/bin/env python3
"""Generate preview frames using Rig Lab's production renderer, with content deduplication."""
from pathlib import Path
import subprocess,json,tempfile,hashlib,shutil,concurrent.futures
site=Path(__file__).resolve().parents[1];root=site.parent;app=root/'target/release/rig-lab-editor';out=site/'dist/assets/previews';out.mkdir(parents=True,exist_ok=True)
source=json.loads((site/'dist/assets/projects/project-manifest.json').read_text());binary=hashlib.sha256(app.read_bytes()).hexdigest();workspace=Path(tempfile.mkdtemp(prefix='rig-lab-academy-render-'))
def render(s):
 slug=s['project'];folder=workspace/slug;project=site/'dist'/s['src'];cmd=[str(app),'--export',str(project),'--out',str(folder),'--size','640','480']
 with (workspace/(slug+'.log')).open('w')as log:subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=180)
 dest=out/slug;dest.mkdir(exist_ok=True);frames=[];seen={}
 for path in sorted(folder.glob('*.png')):
  h=hashlib.sha256(path.read_bytes()).hexdigest()
  if h not in seen:
   seen[h]=str(len(seen))+'.png';shutil.copy2(path,dest/seen[h])
  frames.append({'src':'assets/previews/'+slug+'/'+seen[h],'sha256':h})
 assert frames,slug
 return slug,{'projectSha256':s['sha256'],'binarySha256':binary,'renderer':'Native Rig Lab CPU production exporter','width':640,'height':480,'shot':s['shot'],'frames':frames,'uniqueFrames':len(seen)}
manifest={}
with concurrent.futures.ThreadPoolExecutor(max_workers=2)as pool:
 for slug,data in pool.map(render,[s for s in source['stages']if s['stage']=='finished']):manifest[slug]=data;print(slug,len(data['frames']),flush=True)
(site/'content/previews.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('Rendered',len(manifest),'native project previews.',flush=True)
