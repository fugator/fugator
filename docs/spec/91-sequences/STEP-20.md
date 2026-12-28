---
type: rule
id: STEP-20
title: "Werte ohne Ende"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ABLAUF-03
---
# STEP-20 Werte ohne Ende

> Ein Ablauf, der andere Werte als `()` gibt, endet auf jedem Weg mit `(stay k)` oder einem `repeat` ohne `:times`; sonst meldet der Prüfer `E-ABLAUF-03`.

S20 des Pakets ([[ADR-0134]], Karte 2). Wer Werte gibt, muss sagen, welcher am Ende gilt:

```fuga finding=E-ABLAUF-03@1
(sequence (stay 1 :for 0.05) (stay 2 :for 0.05))
```

```fuga clean value=1,1,1,2,2
(sequence (stay 1 :for 0.05) (stay 2))
```

```fuga clean value=1,1,1,2,2,2,1
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05)))
```

```fuga finding=E-ABLAUF-03@1
(sequence (repeat :times 2 (stay 1 :for 0.05)))
```

„Auf jedem Weg“ heißt: in jedem Zweig, oder dahinter, wo die Zweige wieder zusammenkommen:

```fuga finding=E-ABLAUF-03@2
(let [n (+ (prev n -1) 1)]
  (sequence (if (< n 1) (stay 1) (stay 2 :for 0.05))))
```

```fuga clean value=1,1,1
(let [n (+ (prev n -1) 1)]
  (sequence (if (< n 1) (stay 1) (stay 2))))
```

```fuga clean value=2,2,2,3
(let [n (+ (prev n -1) 1)]
  (sequence (if (> n 1) (stay 1 :for 0.03) (stay 2 :for 0.05)) (stay 3)))
```

```fuga finding=E-ABLAUF-03@2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :for 0.05) (when (> n 1) (stay 2))))
```

```fuga finding=E-ABLAUF-03@2
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (if (< n 1) (Some 1) (None))
      ((Some x) (stay x))
      ((None) (stay 0 :for 0.05)))))
```

Endet er schon in einem `let` oder `do` nicht, genügt das:

```fuga clean value=0,0,0
(let [n (+ (prev n -1) 1)]
  (sequence (let [x n] (stay x))))
```

```fuga clean value=1,1,1
(sequence (repeat :times 2 (stay 1)))
```

Ein Ablauf vom Typ `Unit` darf enden ([[STEP-19]]).

Ist ein Schritt falsch geschrieben oder dem Prüfer unbekannt, kann er der sein, der nicht endet ([[FIND-03]], [[FIND-12]]):

```fuga finding=E-FORM-03@1
(sequence (stay 1 :for 0.05) (stay 2 :fro 0.05))
```

```fuga finding=E-FORM-03@1
(sequence (stay 1 :for 0.05) (let [_ (stay 2 :fro 0.05)] (nothing)))
```

```fuga clean open=library
(sequence (stay 1 :for 0.05) (punkte 1))
```

An der Stelle eines Lochs könnte ebenfalls einer stehen, aber nur auf dem Weg, auf dem es steht:

```fuga clean value=1,1,1,_ unfinished=1
(sequence (stay 1 :for 0.05) _)
```

```fuga finding=E-ABLAUF-03@1 unfinished=1
(sequence (stay 1 :for 0.02) (if true (stay 2 :for 0.02) _))
```

```fuga finding=E-ABLAUF-03@1 unfinished=1
(sequence (stay 1 :for 0.02) (if true _ (send 1 -> p)))
```

```fuga finding=E-ABLAUF-03@1 unfinished=1
(sequence (stay 1 :for 0.02) (when true _))
```

```fuga clean value=1,1,1,_ unfinished=1
(sequence (stay 1 :for 0.05) (if true _ (stay 2)))
```

Ist das Loch der Wert, sagt, wer ihn nimmt, ob `()` daraus werden darf ([[TYPE-35]]):

```fuga clean value=_,(),() unfinished=1
(sequence (stay _ :for 0.02))
```

```fuga finding=E-ABLAUF-03@1 unfinished=1
(+ 1 (sequence (stay _ :for 0.02)))
```

```fuga finding=E-ABLAUF-03@1 unfinished=1
(count (sequence (stay _ :for 0.02)))
```

Ist die Zahl hinter `:times` ein Loch, weiß der Ablauf nicht, ob er weitergehen soll, und bleibt vor dem `repeat` ([[STEP-58]]):

```fuga clean value=_ unfinished=1
(sequence (repeat :times _ (stay 1)))
```

## Modell

```python
def never_ends(node, facts, hole=False, seen=()):
    """Does every way through this step come to a (stay k) or a repeat without :times, behind which nothing comes? hole is
    the answer at a step that is like a hole."""
    what = role(node, facts)
    if what == 'unknown' and ways(node, facts) is None:
        return hole
    if what == 'waits':
        return node.items[0].text == 'stay' and not {':for', ':until'} & set(waiting_parts(node)[1])
    if what == 'lasts':                                  # the steps of its sequence stand in its place (STEP-28)
        place = written(lasting(node, facts))
        return type_given(node, facts) == UNIT_TYPE and place not in seen and any(never_ends(s, facts, hole, seen + (place,)) for s in steps_of(place, facts))
    if what is None:
        return False
    if what == 'repeat' and repeat_parts(node)[0] is None:
        return True
    asked, on = ((), [(s,) for s in node.items[1:]]) if what == 'together' else ways(node, facts)
    through = [any(never_ends(s, facts, hole, seen) for s in way) for way in on]
    return (any(may_wait(a, facts) and never_ends(a, facts, hole) for a in asked)
            or (any(through) if what == 'together' else all(through)) and passed_through(node))


def steps_of(place, facts):
    """The steps at the top of the sequence written at this place."""
    return next(s for s in facts.notes['sequences'] if s.path == place).items[1:]


@rule('STEP-20')
def value_sequence_ends(facts):
    return typed_findings(facts, 'E-ABLAUF-03')


def value_that_ends(s, typ, t):
    """The type of a sequence is known, or the checker tries what a hole may be (TYPE-35)."""
    if seen(typ, t) not in (UNIT_TYPE, ANY) and not any(never_ends(e, t.facts, True) for e in s.items[1:]):
        t.found['E-ABLAUF-03', s.path] = Finding('E-ABLAUF-03', s.line, 'der Ablauf gibt Werte und kann enden; welcher Wert gilt danach?')
```
