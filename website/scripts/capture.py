#!/usr/bin/env python3
"""Capture real 0.13 native UI; every process uses its own project/recovery files."""
from pathlib import Path
import hashlib, json, shutil, subprocess, tempfile

site = Path(__file__).resolve().parents[1]
root = site.parent
app = root / 'output/Rig Lab Editor.app/Contents/MacOS/rig-lab-editor'
screens = site / 'dist/assets/screens'
projects = site / 'dist/assets/projects'
screens.mkdir(parents=True, exist_ok=True)
shutil.copy2(root/'output/ux2-transforms/ux2-studio.riglab', projects/'transform-studio.riglab')
for source, destination in [('output/m4-character.riglab','advanced-controls.riglab'), ('output/m7-motion.riglab','procedural-study.riglab'), ('output/m8a-camera.riglab','multiplane-study.riglab'), ('output/m8b-tracking.riglab','tracking-study.riglab')]:
    shutil.copy2(root/source, projects/destination)
definitions = []
def add(key, project, flags, frame=40, caption=None):
    definitions.append((key, project, flags, frame, caption or key.replace('-', ' ').capitalize()))
for tool in ['select','move','rotate','scale']:
    add(tool,'output/ux2-transforms/ux2-studio.riglab',['--workspace','animate','--tool',tool,'--select-layer','parcel'],caption=f'{tool.title()} tool and layer transform properties')
add('workspace','output/ux2-transforms/ux2-studio.riglab',['--workspace','animate','--tool','move','--select-layer','parcel'],caption='The five-workspace layout in Rig Lab 0.13')
add('layers','output/ux2-transforms/ux2-studio.riglab',['--workspace','draw','--tool','select','--select-layer','parcel'],caption='Layer hierarchy, visibility, locks and selected-layer properties')
add('points','output/ux2-transforms/ux2-studio.riglab',['--workspace','draw','--tool','points','--select-layer','arm-sleeve'],caption='Setup point editing: square anchors and round handles')
for key,tab in [('drawing',0),('exposures',1),('styles',2),('compositing',3)]:
    add(key,'output/m5-drawing.riglab',['--drawing','--art-tab',str(tab),'--setup'],caption=f'Draw workspace / {key.title()} inspector')
add('skeleton','website/dist/assets/projects/character-bones.riglab',['--workspace','rig'],0,'Two-bone arm and rest-skeleton properties')
for key,selection in [('binding','arm-front-upper'),('weights','arm-front-lower')]:
    add(key,'website/dist/assets/projects/character-bound.riglab',['--setup','--weights','--select-layer',selection],0,f'Rig / Binding and the selected {selection} artwork')
for key,tab in [('actions',0),('correctives',1),('mesh',2),('ik',3),('switches',4)]:
    add(key,'output/m4-character.riglab',['--controls','--control-tab',str(tab)],60,f'Character controls / {key.title()}')
add('timeline','website/dist/assets/projects/walk-cycle.riglab',['--workspace','animate'],6,'The walk study and its ordinary bone-angle channels')
add('shot','website/dist/assets/projects/walk-cycle.riglab',['--workspace','animate'],6,'Timeline transport and shot settings gear; the practice range is 0–23')
add('curves','output/m4-character.riglab',['--graph'],60,'Docked curve editor with typed animation tracks')
for key,tab in [('motion-deform',0),('motion-rigs',1),('motion-path',2),('particles',3)]:
    add(key,'output/m7-motion.riglab',['--motion','--motion-tab',str(tab)],40,f'Procedural motion inspector / tab {tab+1}')
for key,tab in [('audio',0),('lipsync',1),('assets',2),('queue',3)]:
    add(key,'output/m6-media.riglab',['--media','--media-tab',str(tab)],18,f'Production media / {key.replace("lipsync","Lip sync").title()}')
add('camera','output/m8a-camera.riglab',['--scene'],40,'Scene / Camera and multiplane controls')
add('camera-world','output/m8a-camera.riglab',['--scene','--world-view'],40,'World editing view retains the authored export camera')
add('tracking-import','output/m8b-tracking.riglab',['--tracking','--tracking-tab','0'],46,'Video reference import and translation analysis controls')
add('tracking-review','output/m8b-tracking.riglab',['--tracking','--tracking-tab','1'],46,'Explicit tracking review, correction and bake controls')
add('output','output/m8c-color.riglab',['--color'],46,'Deliver / Output profile, format and sequence controls')
add('components','output/ux2-transforms/ux2-studio.riglab',['--style-guide'],40,'The live Graphite component and original icon library')
for key,project,flags in [
    ('character-shapes','character-shapes',['--drawing','--setup']),
    ('character-art','character-art',['--workspace','draw','--tool','points','--select-layer','torso']),
    ('character-bones','character-bones',['--workspace','rig']),
    ('character-bound','character-bound',['--setup','--weights','--select-layer','arm-front-lower']),
]: add(key,f'website/dist/assets/projects/{project}.riglab',flags,0,f'Nova practice project / {key.removeprefix("character-")} stage')
for key,frame in [('walk-contact',0),('walk-passing',6),('walk-opposite',12),('walk-timeline',18)]:
    add(key,'website/dist/assets/projects/walk-cycle.riglab',['--graph'] if key=='walk-timeline' else ['--workspace','animate'],frame,f'Nova in-place walk study / frame {frame}')
for key,frame in [('turn-front',0),('turn-quarter',8),('turn-side',16)]:
    add(key,'website/dist/assets/projects/character-turn.riglab',['--controls','--control-tab','4','--select-layer','head-views'],frame,f'Head views switch / {key.removeprefix("turn-")} drawing')
add('texture-import','website/dist/assets/projects/texture-import.riglab',['--media','--media-tab','2','--select-layer','texture-image'],0,'Practice grain PNG before masking')
add('texture-mask','website/dist/assets/projects/texture-art.riglab',['--drawing','--art-tab','3','--setup','--select-layer','jacket-texture'],0,'Jacket texture with Multiply and a direct-child alpha mask')

manifest={}
temporary=Path(tempfile.mkdtemp(prefix='rig-lab-learning-captures-'))
for key,project,flags,frame,caption in definitions:
    target=screens/f'{key}.png'
    # This resumable pipeline does not recapture unchanged evidence unnecessarily.
    if not target.exists():
        local=temporary/f'{key}.riglab';shutil.copy2(root/project,local)
        capture=temporary/f'{key}.png'
        command=[str(app),'--project',str(local),'--frame',str(frame),*flags,'--smoke-test',str(capture),'--recovery-dir',str(temporary/f'{key}-recovery')]
        with (temporary/f'{key}.log').open('w') as log:subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
        shutil.copy2(capture,target)
    manifest[key]={'src':f'assets/screens/{key}.png','caption':caption,'alt':caption,'frame':frame,'version':'0.13.0','sourceProject':project,'sha256':hashlib.sha256(target.read_bytes()).hexdigest()}
    print(key,flush=True)
(site/'content/screens.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(f'Captured {len(manifest)} real native views.',flush=True)
