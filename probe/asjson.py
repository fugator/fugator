"""Scratch: programs of gen5.py on stdin as lines for `compare`, without what the model says."""
import json, sys
for block in sys.stdin.read().split('\n----\n'):
    if block.strip():
        size, text = block.split('\n', 1)
        print(json.dumps(['examples', text, None, 2, [int(x) for x in size.split('x')], ['open', '?', []]], ensure_ascii=False))
