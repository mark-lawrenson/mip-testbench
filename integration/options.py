"""Run with each release's own highspy interpreter."""

import json
import highspy

h = highspy.Highs()
options = h.getOptions()
values = {}
for key in dir(options):
    if not key.startswith('_'):
        value = getattr(options, key)
        if not callable(value):
            values[key] = [type(value).__name__, repr(value)]
print(json.dumps(dict(version=h.version(), revision=h.githash(), options=values), sort_keys=True))
