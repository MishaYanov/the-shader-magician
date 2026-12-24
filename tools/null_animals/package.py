"""Stage standalone animal materials only for the selected encounters."""
from pathlib import Path
import shutil

def files(selected):
    for chapter, name, hp in [('valley','deer',30), ('forest','horse',40), ('mountains','goat',50), ('city','bull',0)]:
        if chapter in selected:
            if hp:
                for step in range(10,hp+1,10):
                    yield f'{name}-{step}.glb'
            else:
                yield 'bull.glb'
    if set(selected).intersection(('valley','forest','mountains','city')):
        yield 'shard.glb'

def stage(plan, staged):
    folder = Path('models/null_animals')
    dest = staged/'assets'/folder
    for name in files(plan.selected):
        src = plan.root/folder/name
        if not src.resolve(strict=True).is_relative_to(plan.root.resolve()):
            raise ValueError(f'Null model outside project: {name}')
        dest.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(src,dest/name)
