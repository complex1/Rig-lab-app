#!/usr/bin/env python3
"""Extract exact sample settings for reader-facing comparison tables."""
from pathlib import Path
import json,zipfile,math
site=Path(__file__).resolve().parents[1];manifest=json.loads((site/'dist/assets/projects/project-manifest.json').read_text());result={}
for p in manifest['stages']:
 if p['stage']!='finished':continue
 d=json.loads(zipfile.ZipFile(site/'dist'/p['src']).read('manifest.json'))['document'];nodes={}
 def walk(n):
  nodes[str(n['id'])]=n['name']
  for c in n['content'].get('Group',{}).get('children',[]):walk(c)
 walk(d['root']);bones=d['skeleton']['bones'];memo={}
 def world(id):
  id=str(id)
  if id in memo:return memo[id]
  b=bones[id];x,y=b['origin'];angle=b['angle']
  if b['parent']is not None:
   px,py,pa=world(b['parent']);x,y=px+math.cos(pa)*x-math.sin(pa)*y,py+math.sin(pa)*x+math.cos(pa)*y;angle+=pa
  memo[id]=(x,y,angle);return memo[id]
 rows=[]
 for id,b in bones.items():
  x,y,a=world(id);tip=[x+b['length']*math.cos(a),y+b['length']*math.sin(a)];parts=[]
  for n,binding in d['skeleton']['bindings'].items():
   if binding.get('Rigid')==b['id']:parts.append(nodes.get(n,n))
  rows.append({'name':b['name'],'parent':bones[str(b['parent'])]['name']if b['parent']is not None else 'Root','head':[round(x,3),round(y,3)],'tip':[round(v,3)for v in tip],'length':round(b['length'],3),'rigidArtwork':parts})
 tracks=[]
 def value(v):
  kind,data=next(iter(v.items()))
  if kind=='Angle':return str(round(math.degrees(data),3))+'°'
  if isinstance(data,list):return ', '.join(str(round(x,4))for x in data)
  if kind=='Choice':return nodes.get(str(data),'Blank'if data is None else str(data))
  return str(data)
 for t in d['animation']['tracks'].values():
  target=t['target'];kind,targetid=next(iter(target.items()))if isinstance(target,dict)else(target,None)
  name=bones.get(str(targetid),{}).get('name')if kind=='BoneAngle'else nodes.get(str(targetid))
  if kind=='MeshVertex':name=d['controls']['meshes'][str(targetid['mesh'])]['name']+' · vertex '+str(targetid['vertex'])
  tracks.append({'channel':kind,'target':name or (str(targetid)if targetid is not None else 'Project camera'),'keys':[{'frame':k['frame'],'value':value(k['value']),'interpolation':k['interpolation']if isinstance(k['interpolation'],str)else next(iter(k['interpolation']))}for k in t['keys']]})
 labels={'BoneAngle':'Bone pose angle','LayerPosition':'Position offset · px','LayerRotation':'Rotation offset','LayerScale':'Scale multipliers · X, Y','SwitchChild':'Selected drawing','MeshVertex':'Vertex offset · px','CameraPosition':'Camera position · px','CameraZoom':'Camera zoom multiplier'}
 for t in tracks:t['label']=labels.get(t['channel'],t['channel'])
 result[p['project']]={'projectSha256':p['sha256'],'shot':p['shot'],'bones':rows,'tracks':tracks}
(site/'content/sample-values.json').write_text(json.dumps(result,indent=2)+'\n')
print('Extracted exact settings from',len(result),'completed native projects.')
