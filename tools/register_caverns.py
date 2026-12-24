"""Register the staged cavern geometry and the game-owned animation binding."""
import json
from pathlib import Path
from cavern_actor import actor

stage = Path('target/geode-play/scene')
catalog_path = Path('assets/asset-catalog.json')
catalog = json.loads(catalog_path.read_bytes())
scene = json.loads((stage/'scene.json').read_bytes())
records = json.loads((stage/'assets.json').read_bytes())
catalog['assets'] = [a for a in catalog['assets'] if not a['path'].startswith('models/caverns/')] + records
# Retain the shared glow sprite when exporting just the Caverns.
templates = json.loads(Path('assets/scenes/chapel-of-light.json').read_bytes())
scene['entities'].append(next(e for e in templates['entities'] if e['key']=='air-radiance'))
scene['organization']['root_membership']['air-radiance']='world'
scene['entities'].append(actor(catalog))
scene['organization']['root_membership']['cavern-hero'] = 'player'
for path, data in [(catalog_path,catalog), (Path('assets/scenes/crystal-caverns.json'),scene)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
