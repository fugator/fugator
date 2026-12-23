---
type: rule
id: FAIL-22
title: "`try` mit `:else`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-22 `try` mit `:else`

> `(try e :else y)` steht für `(match (catch e) ((Ok v) v) ((Err _) y))`.

## Modell

```python
CAUGHT = ' von try'       # what the names a try stands for end with
HELD.append(CAUGHT)
IN_NO_MODULE.append('try')


def attempted(node, around=''):
    """(try e :else y) as (match (catch e) ((Ok v) v) ((Err _) y)), (try e :hold start) as (let [h …] h) with a prev of h in
    the place of y (FAIL-23); None where it is written otherwise. The names have a space in them, so no text writes them."""
    if len(node.items) != 4 or text_of(node.items[2]) not in (':else', ':hold'):
        return None
    _, e, word, y = node.items
    v, h = 'v' + CAUGHT, f'h{around}{CAUGHT}'
    held = text_of(word) == ':hold'
    other = rewriting(node, '(', 'prev', h, y) if held else y
    chosen = rewriting(node, '(', 'match', rewriting(node, '(', 'catch', e),
                       rewriting(node, '(', rewriting(node, '(', 'Ok', v), v),
                       rewriting(node, '(', rewriting(node, '(', 'Err', '_'), other))
    return rewriting(node, '(', 'let', rewriting(node, '[', h, chosen), h) if held else chosen


REWRITES['try'] = attempted
```
