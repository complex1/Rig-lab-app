#!/usr/bin/env python3
"""Record source freshness, typed definitions and UI control/shortcut occurrences.

This is a lexical inventory. Semantic explanations live in the manual. A source
occurrence is not counted as an independently verified user-facing feature.
"""
from pathlib import Path
import re,json,hashlib
site=Path(__file__).resolve().parents[1];root=site.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
files=[];controls=[];shortcuts=[];schemas=[]
widget=re.compile(r'\b(?:ui|design|egui|self)\s*(?:\.|::)\s*(button|small_button|checkbox|radio_value|selectable_value|selectable_label|menu_button|collapsing|number|integer|property|combo|DragValue::new|Slider::new|ComboBox::from_id_salt|text_edit_singleline|text_edit_multiline|text_edit|icon_button)\s*\(')
strings=re.compile(r'"((?:\\.|[^"\\])*)"')
def region(text,start):
 depth=1;quote=False;escape=False;i=start
 while i<len(text):
  c=text[i]
  if quote:
   if escape:escape=False
   elif c=='\\':escape=True
   elif c=='"':quote=False
  elif c=='"':quote=True
  elif c=='(':depth+=1
  elif c==')':
   depth-=1
   if depth==0:return text[start:i]
  i+=1
 return text[start:start+120]
for base in ['apps/editor/src','crates/scene-core/src','crates/project-io/src']:
 for path in sorted((root/base).rglob('*.rs')):
  rel=str(path.relative_to(root));text=path.read_text();files.append({'path':rel,'sha256':sha(path),'lines':len(text.splitlines())})
  # Test/audit fixtures do not introduce additional production controls.
  if '/ui/'not in rel or '_audit.rs'in rel or rel.endswith('/design.rs'):continue
  text=text.split('#[cfg(test)]')[0]
  for m in widget.finditer(text):
   expr=region(text,m.end());line=text.count('\n',0,m.start())+1
   before=text[:m.start()];fn=list(re.finditer(r'\bfn\s+(\w+)\s*\(',before));fn=fn[-1].group(1)if fn else 'module'
   # First literal is the visible label for the shared control helpers; some
   # dynamic label calls have no literal and stay explicitly dynamic.
   literals=[x.group(1).replace('\\n',' ')for x in strings.finditer(expr)]
   label=literals[0]if literals else '(context-dependent label)'
   if m.group(1)in ['DragValue::new','Slider::new']:
    suffix=text[m.end()+len(expr):m.end()+len(expr)+240];p=re.search(r'\.(?:text|prefix)\("([^"]+)"\)',suffix);label=p.group(1)if p else label
   identity=hashlib.sha256((rel+':'+fn+':'+m.group(1)+':'+label+':'+str(line)).encode()).hexdigest()[:14]
   controls.append({'id':identity,'file':rel,'line':line,'function':fn,'widget':m.group(1),'label':label,'dynamic':not bool(literals)})
  for m in re.finditer(r'(key_pressed|key_released|consume_key|key_down)\s*\([^;\n]*?\bKey::(\w+)',text):
   fn=list(re.finditer(r'\bfn\s+(\w+)\s*\(',text[:m.start()]));shortcuts.append({'file':rel,'line':text.count('\n',0,m.start())+1,'function':fn[-1].group(1)if fn else 'module','event':m.group(1),'key':m.group(2)})
# Include root ui.rs separately in fingerprints (all files above), but produce
# current controller shortcuts rather than the retained legacy routing method.
def enum_variants(path,name):
 text=(root/path).read_text();m=re.search(r'pub enum '+name+r'\s*\{',text)
 if not m:return[]
 depth=1;start=m.end();lines=[]
 for line in text[start:].splitlines():
  if depth==1:
   hit=re.match(r'\s*(\w+)\s*(?:[({,]|$)',line)
   if hit and not line.lstrip().startswith('//'):lines.append(hit.group(1))
  depth+=line.count('{')-line.count('}')
  if depth<=0:break
 return lines
for f in files:
 text=(root/f['path']).read_text()
 if f['path'].startswith('crates/scene-core/'):
  for m in re.finditer(r'pub struct (\w+)\s*\{([^}]+)\}',text,re.S):
   fields=re.findall(r'pub (\w+):\s*([^,\n]+)',m.group(2))
   if fields:schemas.append({'name':m.group(1),'file':f['path'],'fields':[{'name':a,'type':b.strip()}for a,b in fields]})
result={'version':json.loads((site/'content/registry.json').read_text())['version'],'method':'Lexical source inventory plus native registry export; semantic manual coverage is reported separately.','files':files,'controls':controls,'shortcutOccurrences':shortcuts,'channels':enum_variants('crates/scene-core/src/animation.rs','Channel'),'interpolations':enum_variants('crates/scene-core/src/animation.rs','Interpolation'),'layerContent':enum_variants('crates/scene-core/src/document.rs','Content'),'schemas':schemas}
(site/'content/source-inventory.json').write_text(json.dumps(result,indent=2)+'\n')
print(len(files),'source files;',len(controls),'UI control occurrences;',len(result['channels']),'typed channels')
