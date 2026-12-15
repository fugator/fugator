---
type: rule
id: PREV-06
title: "Startwert"
status: decided
source: "kern 4.2 Nr. 1 (E6)"
diagnostic: E-REIN-05
implementation: "faul ist er in `eval_prev` (PREV-02)"
decisions:
  - "[[ADR-0005]]"
---
# PREV-06 Startwert

> Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand. Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet.

```fuga finding=E-REIN-05@2,W-ZUSTAND-03@2
(let [a 1]
  (prev a (prev (* a 2) 0)))
```

```fuga finding=E-REIN-05@3,W-ZUSTAND-03@3
(let [a 1]
  (prev a (+ 1
             (prev (* a 2) 0))))
```

Auch eine Zelle mit Namen ist eigener Zustand, wenn der Name im Startwert selbst gebunden wird:

```fuga finding=E-REIN-05@3
(let [a 1]
  (prev a (let [b 2]
            (prev b 0))))
```

Ein `prev` auf einen Namen, der außerhalb des Startwerts gebunden ist, liest nur dessen Zelle ([[ADR-0005]]):

```fuga clean value=0,1
(let [a 1
      b 2]
  (prev a (prev b 0)))
```

```fuga open=library
(let [a 1]
  (prev a (prev tempo 0)))
```

Über einem Loch `_` weiß das Modell nicht, ob das innere `prev` auf einen Namen zurückblickt ([[PREV-05]]):

```fuga clean open=holes
(let [a 1]
  (prev a (prev _ 0)))
```

Ein `prev` im Ausdruck, auf den ein anderes zurückblickt, steht nicht im Startwert:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@2 value=0,0,3
(let [a 3]
  (prev (prev (* a 1) 0) 0))
```

Der Startwert im nächsten Beispiel wird nie berechnet, weil die Zelle beim ersten Lesen schon einen Wert hält; berechnet ergäbe er 0 ([[NUM-03]]):

```fuga clean value=0,5,0
(let [an (not (prev an true))
      a 5]
  (if an (prev a (* 65536 65536)) 0))
```

Ebenso hier, wo der Startwert für sich nicht bestimmt wäre, weil das Modell mit Unendlich nicht rechnet ([[NUM-11]]):

```fuga clean value=0.0,5.0,0.0
(let [an (not (prev an true))
      a 5.0]
  (if an (prev a (/ 1.0 0.0)) 0.0))
```

## Modell

```python
def in_start_of(place, outer):
    """Does this place lie in the start value of the prev `outer`? The start value is child 2."""
    return place[:len(outer.place) + 1] == outer.place + (2,)


@rule('PREV-06')
def state_in_start(facts):
    prevs = facts.notes.get('prevs', [])
    for inner in prevs:
        around = [outer for outer in prevs if in_start_of(inner.place, outer)]
        if not around or inner.unclear:
            continue
        if inner.target is None:
            yield from per_place(facts, around, inner.line, 'E-REIN-05', 'der Startwert hat eigenen Zustand: prev über einem Ausdruck ohne Namen')
        elif inner.target.binding is not None:          # at a name nothing binds the checker of types stops (box library)
            yield from per_place(facts, [outer for outer in around if in_start_of(inner.target.binding.place, outer)], inner.line,
                            'E-REIN-05', f"der Startwert hat eigenen Zustand: die Zelle von '{inner.target.name}' liegt in ihm")
```
