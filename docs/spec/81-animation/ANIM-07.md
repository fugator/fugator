---
type: rule
id: ANIM-07
title: "`anim-at`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-07 `anim-at`

> `(anim-at a x)` ist der Schlüssel der Animation `a` zur `Duration` `x` als `(Some k)`, und `(None)`, wenn `a` keinen Schlüssel hat.

Satz N29 ([[ADR-0105]], F6). x ist eine Spanne, die Zeit seit dem Start der Animation; eine Show rechnet sie aus dem Zeitpunkt ihres Starts ([[TIME-05]]). Ein Zeitpunkt selbst ist keine:

```pycon
>>> first_value('''(defrecord Wert (t Duration) (v Float))
... (anim-at (anim (list (Wert :t (seconds 0) :v 1.0))) (seconds 1))''')
'(Some (Wert :t (Duration 254016000000) :v 1.0))'
>>> first_value('''(defrecord Wert (t Duration) (v Float))
... (anim-at (anim (list Wert)) (seconds 1))''')
'(None)'
```

```fuga finding=E-TYP-09@2
(defrecord Wert (t Duration) (v Float))
(defop zu [(z ShowTime)] -> Int (match (anim-at (anim (list Wert)) z) (_ 1)))
```

Der Zeitpunkt steht hier als Parameter, weil ein Programm, das `now` liest und eine Liste baut, neben seinem Befund auch am Kasten `rates` anhält ([[INCR-28]]). `anim-at` hat zwei Argumente:

```fuga finding=E-AUFRUF-01@2
(defrecord Wert (t Duration) (v Float))
(anim-at (anim (list Wert)) (seconds 1) (seconds 2))
```

Eine Liste ist keine Animation, und wie überall, wo eine Sammlung statt eines Elements steht, ist es `E-TYP-06` ([[COLL-03]]):

```fuga finding=E-TYP-06@2
(defrecord Wert (t Duration) (v Float))
(anim-at (list (Wert :t (seconds 0) :v 1.0)) (seconds 1))
```

Was `(Some k)` hält, liest ein `match`:

```fuga clean value=1.0
(defrecord Wert (t Duration) (v Float))
(match (anim-at (anim (list (Wert :t (seconds 0) :v 1.0))) (seconds 2)) ((Some k) k.v) (_ 0.0))
```

Im Delegate von `generate` kennt der Prüfer den Typ von `p` nicht, und einen Wert auf der GPU sieht er nicht; ist eines davon keine Animation oder keine `Duration`, hält das Modell beim Rechnen an, wie bei den Posen ([[79-poses]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (match (anim-at p (seconds 1)) ((Some k) 1.0) (_ 0.0))))
```

```fuga clean open=raster-signatures
(defrecord Wert (t Duration) (v Float))
(let [q (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0)]
  (match (anim-at (anim [(Wert :t (seconds 0) :v 1.0)]) q) ((Some k) k.v) (_ 0.0)))
```

## Modell

```python
library_calls('anim-at')


@typer('anim-at')
def type_anim_at(node, t):
    def typed(args):
        key = t.var(node.line)
        t.expect(Con(ANIM, (key,)), args[0], argument(node, 0), 'anim-at')
        t.expect(DURATION, args[1], argument(node, 1), 'anim-at')
        return option(key)
    return library_typed('anim-at', node, t, 2, 2, typed)


@form('anim-at')
def eval_anim_at(node, env, run):
    a, x = library_values('anim-at', node, env, run)
    if not isinstance(a, Anim) or not isinstance(x, Duration):      # the type of p in a delegate the checker does not know
        not_modelled('raster-signatures', f'anim-at mit {show_value(a)} und {show_value(x)} in Zeile {node.line}')
    if not a.keys:
        return Case('None', ())
    piece = piece_at(a, x)
    return Case('Some', (key_at(piece, x) if piece is not None else held_key(a, x),))
```
