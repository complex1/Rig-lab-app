#!/usr/bin/env python3
"""Real native UI captures, resumable by exact binary/project/flags provenance."""
from pathlib import Path
import hashlib,json,subprocess,tempfile,shutil,concurrent.futures,datetime
site=Path(__file__).resolve().parents[1];root=site.parent
app=root/'target/release/rig-lab-editor';screens=site/'dist/assets/screens';screens.mkdir(parents=True,exist_ok=True)
evidence=root/'output/academy-captures';evidence.mkdir(parents=True,exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
version=json.loads((site/'content/registry.json').read_text())['version'];binary=sha(app)
manifest=json.loads((site/'dist/assets/projects/project-manifest.json').read_text());definitions=[]
def add(key,path,view,selection='',frame=0,setup=False,tool=None,extra=(),caption=None):
 flags=['--academy-view',view,'--frame',str(frame),'--window-size','1440','1020']
 if selection:flags+=['--select-layer',selection]
 if setup:flags+=['--setup']
 if tool:flags+=['--academy-tool',tool]
 flags+=list(extra)
 definitions.append(dict(id=key,project=path,flags=flags,view=view,selection=selection,frame=frame,setup=setup,tool=tool,caption=caption or (key.replace('-',' ').capitalize()+' · native Rig Lab example')))
for s in manifest['stages']:
 add(s['project']+'-'+s['stage'],str(site/'dist'/s['src']),s['view'],s['selection'],s['frame'],s['setup'],caption=s['name']+' · '+s['stage']+' · frame '+str(s['frame']))
p=lambda name: str(site/'dist/assets/projects'/name/'finished.riglab')
common=[
 ('workspace',p('walk-cycle'),'workspace','Nova',6,False,None),
 ('drawing',p('cartoon-character'),'drawing','Torso',0,True,'Freehand'),
 ('points',p('cartoon-character'),'points','Torso',0,True,'EditPoints'),
 ('shapes',p('simple-face'),'shapes','Face',0,True,'Ellipse'),
 ('layers',p('cartoon-character'),'layers','Torso',0,True,None),
 ('bones',p('full-body-skeleton'),'bones','Nova',0,True,'AddBone'),
 ('binding',p('arm-rig'),'binding','Front forearm',0,True,'Weights'),
 ('weights',p('arm-rig'),'weights','Front forearm',0,True,'Weights'),
 ('rig-test',p('arm-rig'),'rig-test','Front forearm',0,True,'TestBones'),
 ('timeline',p('walk-cycle'),'timeline','Nova',6,False,None),
 ('curves',p('bouncing-ball'),'curves','Ball',6,False,None),
 ('actions',p('reusable-rig'),'actions','character',24,False,None),
 ('correctives',p('facial-correctives'),'correctives','Mouth',12,False,'Corrective'),
 ('mesh',p('limb-mesh'),'mesh','Front forearm',12,False,None),
 ('switches',p('head-turn'),'switches','Head views',16,False,None),
 ('raster',str(root/'output/r1-woven-motion.riglab'),'raster','Woven paint',0,True,None),
 ('text',str(root/'output/d4-text.riglab'),'text','',0,True,'Text'),
 ('exposures',str(root/'output/f1-timing.riglab'),'exposures','Ball · bounce',6,False,None),
 ('onions',str(root/'output/f1-timing.riglab'),'onions','Ball · bounce',6,False,None),
 ('camera',p('camera-scene'),'camera','Nova',24,False,None),
 ('3d',str(root/'output/sc1-depth-studio.riglab'),'3d','Teal cube',24,False,None),
 ('effects',str(root/'output/e1-light-and-shade.riglab'),'effects','Luminance reveal',12,False,None),
 ('audio',p('talking-character'),'audio','Mouth',8,False,None),
 ('tracking',str(root/'output/tr1-surface-studio.riglab'),'tracking','',12,False,None),
 ('delivery',p('camera-scene'),'delivery','Nova',24,False,None),
 ('output',p('camera-scene'),'output','Nova',24,False,None),
 ('import',p('cartoon-character'),'import','Torso',0,True,None),
 ('project-settings',p('cartoon-character'),'project-settings','Torso',0,True,None),
 ('characters',p('reusable-rig'),'characters','character',0,True,None),
 ('procedural',str(root/'output/m7-motion.riglab'),'procedural','',40,False,None),
]
for row in common:add(*row)
registry=json.loads((site/'content/registry.json').read_text())
for t in registry['tools']:
 tid=t['id'];view='drawing';project=p('cartoon-character');selection='Torso';setup=True
 if tid in ['AddBone','PoseBones','TestBones','Weights']:view='bones';project=p('arm-rig');selection='Front forearm';setup=tid!='PoseBones'
 if tid=='Corrective':view='correctives';project=p('facial-correctives');selection='Mouth';setup=False
 if tid.startswith('Raster'):view='raster';project=str(root/'output/r1-woven-motion.riglab');selection='Woven paint'
 if tid=='CameraPan':view='camera';project=p('camera-scene');selection='Nova';setup=False
 if tid=='Text':view='text';project=p('simple-face');selection='Face'
 add('tool-'+tid,project,view,selection,12 if not setup else 0,setup,tid)
cache=site/'content/screens.json';old=json.loads(cache.read_text()) if cache.exists() else {}
tmp=Path(tempfile.mkdtemp(prefix='rig-lab-academy-native-'));print('Native capture workspace:',tmp,flush=True)
def capture(d):
 src=Path(d['project']);key=d['id'];facts={'binarySha256':binary,'projectSha256':sha(src),'flags':d['flags'],'version':version}
 target=screens/(key+'.png');original=evidence/(key+'.png');cached=old.get(key)
 if cached and all(cached.get(k)==v for k,v in facts.items()) and target.exists() and cached.get('sha256')==sha(target):return key,cached
 local=tmp/(key+'.riglab');shutil.copy2(src,local);native=tmp/(key+'.png');log=tmp/(key+'.log')
 command=[str(app),'--project',str(local),*d['flags'],'--smoke-test',str(native),'--recovery-dir',str(tmp/(key+'-recovery'))]
 # Correctly choose raster owners by querying the current project through its manifest-free CLI later if necessary.
 with log.open('w') as f:r=subprocess.run(command,stdout=f,stderr=subprocess.STDOUT,timeout=100)
 if r.returncode:raise RuntimeError(key+': '+log.read_text()[-2400:])
 shutil.copy2(native,original);shutil.copy2(native,target)
 subprocess.run(['/usr/bin/sips','--resampleWidth','1600',str(target)],stdout=subprocess.DEVNULL,check=True)
 geometry=json.loads(native.with_suffix('.viewport.json').read_text())
 meta={**facts,'ui':geometry,'src':'assets/screens/'+key+'.png','caption':d['caption'],'alt':d['caption'],'frame':d['frame'],'view':d['view'],'selection':d['selection'],'setup':d['setup'],'tool':d['tool'],'sourceProject':str(src.relative_to(root)),'sha256':sha(target),'originalSha256':sha(original),'capturedUtc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'native':True}
 return key,meta
# GPU capture is internally rendered by each process; two owned smoke processes can run independently.
errors=[]
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as executor:
 futures={executor.submit(capture,d):d for d in definitions}
 for f in concurrent.futures.as_completed(futures):
  try:
   key,data=f.result();old[key]=data;cache.write_text(json.dumps(old,indent=2)+'\n');print(key,flush=True)
  except Exception as e:errors.append(str(e));print('CAPTURE ERROR',e,flush=True)
if errors:raise SystemExit('\n'.join(errors))
print('Verified',len(definitions),'current native captures.',flush=True)
