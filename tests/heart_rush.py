"""A second finale route, with deliberate lane switches and Ignis on seven waves."""
import json
import sys
from pathlib import Path
from sanctuary import hold
import heart_replay


def route():
    original = heart_replay.route()
    actions = hold(10) + hold(2, 'KeyF')
    for ms, key in [(1860,'MouseLeft'), (5890,'KeyA'), (8110,'MouseLeft'),
                    (9780,'KeyD'), (10300,'MouseLeft'), (12100,'KeyD'),
                    (14890,'KeyA'), (15410,'MouseLeft'), (16850,'KeyD'),
                    (17300,'MouseLeft'), (18890,'KeyA'), (19320,'MouseLeft'),
                    (20870,'KeyA'), (21320,'MouseLeft'), (22600,'KeyD')]:
        pause = 10 + round(ms * .06) - sum(k.get('count', 0) for k in actions)
        assert pause > 0
        actions += hold(pause) + hold(2, key)
    landing = next(i for i, a in enumerate(original) if 'KeyW' in a.get('keys', ()))
    duration = lambda seq: sum(a.get('count', 0) for a in seq)
    actions += hold(duration(original[:landing]) - duration(actions))
    return actions + original[landing:]


if __name__ == '__main__':
    Path(sys.argv[1]).write_text(json.dumps(route()), encoding='utf8')
