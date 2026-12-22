---
type: rule
id: DEVICE-62
title: "Was output tut"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-62 Was output tut

> `(output a x)` legt fest, was der Ausgang `a` von diesem Tick an zeigt, spielt oder leuchtet.

Satz N62 zu F5 ([[ADR-0124]]). Deine Antwort „Mit output, wie Bild und Ton“ auf Karte 5: `output` sagt, wie ein Ausgang jetzt aussieht, klingt oder leuchtet; `send` schickt eine Nachricht.

```fuga clean value=() effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front 0.5)
```
```fuga clean value=() effects=1x1[1.0]->main size=1x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

Hier liegt das Licht in Tick 1 von `main`, zur Zeit 2/120 s, auf 0.5 und vorher auf nichts:

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (let [n (+ (prev n 0) 1)] (when (= n 2) (output licht.front 0.5)))''', 3)
>>> [stands(islands, 'licht.front', SHOW.time(k)) for k in (0, 1, 2, 3)]
[None, None, 0.5, 0.5]
```

## Modell

```python
def stands(islands, target, time):
    """What was given to a target last at this time or before; None where nothing was."""
    return next((value for when, value in reversed(islands.given.get(target, [])) if when <= time), None)
```
