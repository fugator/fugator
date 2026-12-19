---
type: rule
id: SRC-10
title: "Die Grenzen von :range haben den Typ des :default"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-10 Die Grenzen von `:range` haben den Typ des `:default`

> Die Grenzen von `:range` haben den Typ des `:default`.

Aus P4 ([[ADR-0090]]), als Satz N10, mit `ne-abschluss.md` 6.2: „an der Quelle ein gültiger Bereich (an NJ: `:range` gibt es an `Control`)“. An jeder Grenze wird der Typ des `:default` erwartet ([[TYPE-05]]); eine Zahl ohne Punkt ist dort ein `Float`, wo der `:default` einer ist ([[NUM-08]]). Was nicht passt, ist `E-TYP-09`.

```fuga clean value=0.5,0.5,0.5
(Control hell :default 0.5 :range [0 1])
(control hell)
```

```fuga clean value=2,2,2
(Control stufe :default 2 :range [0 4])
(control stufe)
```

```fuga finding=E-TYP-09@1
(Control hell :default 0.5 :range ["a" 1])
```

## Modell

`:slew` ist ein `Float`: Der Schritt teilt durch `(* t r)`, und `r` ist ein `Float` ([[SRC-14]], [[NUM-05]]).

```fuga finding=E-TYP-09@1
(Control hell :default 0.5 :range [0 1] :slew "a")
```

Steht der `:default` ohne Punkt und stehen die Grenzen mit Punkt, ist der `:default` ein `Float` wie sie ([[TYPE-01]], [[NUM-08]]), auch in Tick 0, bevor `show` etwas sendet:

```fuga clean value=2.0,2.0,2.0
(Control stufe :default 2 :range [0.0 4.0])
(control stufe)
```

```python
def type_controls(t):
    """The bounds of :range have the type of the :default (SRC-10); :slew is a Float (SRC-14)."""
    for node in t.facts.notes.get('controls', []):
        default, bounds, slew = (option(read_parts(node, 1)[1], word) for word in OPTIONS[:3])
        if default is not None:
            typ = type_of(default, t)
            for b in bounds_of(bounds):
                t.expect(typ, type_of(b, t), b.line, 'eine Grenze von :range')
        if slew is not None:
            t.expect(FLOAT, type_of(slew, t), slew.line, ':slew')


DEFINE.append(type_controls)
```
