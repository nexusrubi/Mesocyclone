import json,re,html
S='/tmp/claude-0/s/042782374113/scratchpad/'
used=sorted(set(re.findall(r"\['((?:bld|sk)/\w+)'",open('/opt/gt/town.mjs').read()))|{'sk/bronco'})
rows={}
for u in used:
    d=json.load(open(S+u+'.json')); rows[d['url']]=(d['name'],d['by'],d['url'],d.get('license','CC Attribution'))
src=open('/home/user/mesocyclone/game/credits.js').read()
for n,b,u in json.loads(re.sub(r'^//.*$','',src,flags=re.M).split('=',1)[1].strip().rstrip(';')): rows.setdefault(u,(n,b,u,'CC Attribution'))
e=html.escape
li=''.join(f'<li><a href="{e(u)}">{e(n)}</a> by {e(b)} <small>{e(l)}</small></li>' for n,b,u,l in sorted(rows.values(),key=lambda r:r[0].lower()))
open(S+'site/credits.html','w').write(f'''<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>Mesocyclone credits</title><meta name="viewport" content="width=device-width,initial-scale=1">
<style>:root{{color-scheme:dark}}body{{margin:0;background:#0c0f10;color:#f5f7f7;font:16px/1.55 Arial,Helvetica,sans-serif}}main{{max-width:820px;margin:auto;padding:28px 18px 60px}}h1{{font-size:40px;line-height:1.05}}h2{{font-size:21px;margin-top:32px}}a{{color:#ff9b73;overflow-wrap:anywhere}}small{{color:#b9c2c4;font-size:14px}}li{{margin:6px 0}}</style></head><body><main>
<p><a href="index.html">Back to the game</a></p><h1>Credits</h1>
<h2>3D models from Sketchfab</h2><p>The models were cut into parts, scaled, made lighter and recolored for the game.</p><ul>{li}</ul>
<h2>Sounds from Freesound</h2><p>With attribution: Xenia tornado recording by IFartInUrGeneralDirection, wooden boards by AleXZavesa, car alarm by InspectorJ, tires on road by klankbeeld, breaking branch by hnieminen. The other recordings are public domain (CC0). All were trimmed and mixed.</p>
<h2>Maps, textures, engine and fonts</h2><ul><li>Town streets and buildings: © OpenStreetMap contributors, Overture Maps Foundation (ODbL)</li><li>Ground, bark and wall textures: Poly Haven (CC0)</li><li>Engine: Bevy (MIT or Apache 2.0)</li><li>Sign lettering: Overpass and Kanit (SIL Open Font License)</li></ul>
</main></body></html>''')
print(len(rows),{r[3] for r in rows.values()},[r[:2] for r in rows.values() if r[3]!='CC Attribution'])
