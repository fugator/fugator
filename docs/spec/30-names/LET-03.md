---
type: rule
id: LET-03
title: "Vorwärtsverweise"
status: decided
diagnostic: E-NAME-01
decisions:
  - "[[ADR-0058]]"
---
# LET-03 Vorwärtsverweise

> Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.

Der Wortlaut ist Satz N15 aus [[ADR-0058]] (Karte 8 „A: Ja, Vorwärtsverweis in readback“). Davor stand hier der Satz aus kern 4.1 Nr. 4 (E1, E5, F02): „Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ `readback` zählt für die Kausalität wie `prev` ([[GPU-49]]); erst mit dem Vorwärtsverweis kann ein Kreis nur durch ein `readback` laufen.

```fuga finding=E-NAME-01@1
(let [w (* cur 2)
      cur 5]
  w)
```

```fuga clean value=10
(let [cur 5
      w (* cur 2)]
  w)
```

```fuga finding=E-NAME-01@3
(let [a 1
      b 2
      c (+ d 1)
      d 4]
  c)
```

Worauf ein Feldpfad verweist, sagt [[LET-07]]. Nach vorn darf auch er nur in `prev` und `readback` zeigen. Im zweiten Beispiel zeigt er in `prev` nach vorn, aber `p` ist ein `Int` und hat kein Feld `x` ([[REC-04]]):

```fuga finding=E-NAME-01@1
(let [a p.x
      p 1]
  a)
```

```fuga finding=E-TYP-11@1
(let [a (prev p.x 0)
      p 1]
  a)
```

In `readback` darf der Verweis nach vorn zeigen: `h` ist im ersten Tick der Startwert, danach der Mittelwert aus dem Tick davor ([[GPU-57]]):

```fuga clean value=0.5,1.0 size=2x1
(let [h (readback m 0.5)
      m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  h)
```

Der Verweis kann in einem inneren `let` stehen und einen Namen des äußeren meinen:

```fuga finding=E-NAME-01@2
(let [w (let [h 1]
          (+ h cur))
      cur 5]
  w)
```

## Modell

```python
def lookup_let(name, scope, in_prev):
    """(binding, how) for a name, or None if no let in sight binds it."""
    later = None
    for depth in range(len(scope) - 1, -1, -1):
        frame = scope[depth]
        for b in frame.bindings:
            if b.name != name:
                continue
            if b.index < frame.ready:
                return b, 'ready'
            if in_prev:                                    # prev and readback may look at a name that comes later
                further_out = any(o.name == name for f in scope[:depth] for o in f.bindings)
                return b, 'ambiguous' if further_out else 'forward'
            later = later or b
    return (later, 'forward') if later else None


LOOKUPS.append(lookup_let)


@rule('LET-03')
def forward_outside_prev(facts):
    circle = {id(b): k for k, group in enumerate(circles(facts)) for b in group}
    for use in facts.uses:
        if use.how == 'forward' and not use.in_prev:
            if use.owner is not None and id(use.owner) in circle and circle[id(use.owner)] == circle.get(id(use.binding)):
                continue                                   # the circle is reported instead (CYCLE-02, CYCLE-07)
            yield Finding('E-NAME-01', use.line, f"Name '{use.name}' wird vor seiner Definition benutzt; das geht nur in prev und readback")
```
