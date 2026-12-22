---
type: rule
id: ANIM-23
title: "Die übrigen Felder eines Griffs"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-23 Die übrigen Felder eines Griffs

> Die übrigen Felder eines Griffs, auch `t`, sind die des Ankers am Anfang seines Stücks.

Satz N44 ([[ADR-0105]], P15), wie bei `fit-curve` ([[DRAW-81]]). Das `t` eines Griffs zählt nicht ([[ANIM-09]]); `fit-anim` gibt ihm das seines Ankers (P22):

```pycon
>>> stufe = '''(defrecord Stufe (t Duration) (n Int) (v Float))
... (fit-anim (list (Stufe :t (seconds 0) :n 1 :v 0.0) (Stufe :t (seconds 3) :n 2 :v 3.0)) :tolerance 0.1)'''
>>> [(in_seconds(dict(k.fields)['t']), dict(k.fields)['n']) for k in run_ticks(read(stufe), 1, ())[0][0].keys]
[(0.0, 1), (0.0, 1), (0.0, 1), (3.0, 2)]
```

## Modell

```python
def with_numbers(key, numbers):
    """The key with these numbers in its fields from Float, a vector or a Color; its other fields as they are."""
    return Record(key.name, tuple((name, (numbers[name][0] if isinstance(value, float) else like(value, numbers[name]))
                                   if name in numbers else value) for name, value in key.fields))
```
