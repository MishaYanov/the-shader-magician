"""Verify the game-only appearance library and chapter-specific files."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(root / 'tools'))
from null_animals.package import files
from null_animals.shard import bake

models = root / 'assets/models/null_animals'
assert bake() == (models / 'shard.glb').read_bytes()
expected = set()
for chapter, scene, species, max_hp in (
        ('valley', 'colorless-valley', 'deer', 30),
        ('forest', 'forgotten-forest', 'horse', 40),
        ('mountains', 'hollow-mountains', 'goat', 50),
        ('city', 'eternal-city', 'bull', 0)):
    variants = {f'{species}-{hp}.glb' for hp in range(10, max_hp + 1, 10)} or {'bull.glb'}
    assert set(files([chapter])) == variants | {'shard.glb'}
    assert len({(models / p).read_bytes() for p in variants}) == len(variants)
    expected.update(variants)
    entities = json.loads((root / 'assets/scenes' / (scene + '.json')).read_bytes())['entities']
    assert not any(e['key'].startswith('null-bismuth-') for e in entities)
assert not list(files(['lake','caverns','chapel']))
assert {p.name for p in models.glob('*.glb')} == expected | {'shard.glb'}
print('Verified',len(expected),'skin stages, shard and chapter selections')
