---
type: rule
id: ANIM-05
title: "`anim`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-05 `anim`

> `(anim xs)` ist die Animation aus den Schlüsseln der Liste `xs` in ihrer Reihenfolge.

Satz N27 ([[ADR-0105]], F6), wie `curve` ([[DRAW-03]]). In ihrer Reihenfolge, auch wenn die Zeiten nicht wachsen ([[ANIM-15]]); aus der leeren Liste die leere Animation:

```pycon
>>> first_value('''(defrecord Wert (t Duration) (v Float))
... (anim (list (Wert :t (seconds 1) :v 2.0) (Wert :t (seconds 0) :v 1.0)))''')
'anim[(Wert :t (Duration 254016000000) :v 2.0)|(Wert :t (Duration 0) :v 1.0)]'
>>> first_value('''(defrecord Wert (t Duration) (v Float))
... (anim (list Wert))''')
'anim[]'
```

```fuga finding=E-AUFRUF-01@2
(defrecord Wert (t Duration) (v Float))
(anim (list Wert) 1.0)
```

## Modell

```python
library_calls('anim')


@typer('anim')
def type_anim(node, t):
    def typed(args):
        key = t.var(node.line)
        t.expect(list_type(key), args[0], argument(node, 0), 'anim')
        animated_key(key, node, t)
        return Con(ANIM, (key,))
    return library_typed('anim', node, t, 1, 1, typed)


@form('anim')
def eval_anim(node, env, run):
    (xs,) = library_values('anim', node, env, run)
    return Anim(tuple(elements(xs, node)))
```
