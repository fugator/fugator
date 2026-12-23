---
type: rule
id: GPU-44
title: "range mit :max"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# GPU-44 range mit :max

> `(range n :max m)` liefert höchstens m Elemente; ist n größer, liefert es m, und die Runtime warnt.

Satz N30 zu P11 ([[ADR-0058]]). Die Warnung kommt nach NE1: „ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit, und das Programm rechnet weiter“; Warnungen zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]):

```fuga clean value=[0|1|2|3]
(range 10 :max 4)
```

```fuga clean value=[0|1]
(range 2 :max 4)
```

Mit `:max 0` liefert es keines:

```fuga clean value=[]
(range 10 :max 0)
```

`:max` ist eine Zahl von Elementen, ein `Int` wie an `iterate`, wo es Schritte zählt ([[COLL-43]]); seinen Typ nennt kein Satz, das ist eine Lesart ([[ADR-0063]]). Was sonst gilt, sagen die Typen ([[TYPE-04]], [[ADR-0063]] T4):

```fuga finding=E-TYP-09@1
(range 2 :max 4.0)
```

```fuga finding=E-TYP-09@1
(range 10 :max :m)
```

Den Typ von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (range 10 :max p)))
```

## Modell

```python
def capped(original):
    """range with :max: at most that many elements."""
    def evaluate_range(node, env, run):
        options = call_parts(node)[1]
        xs = original(node, env, run)
        if ':max' not in options:
            return xs
        return type(xs)(list(xs)[:bound(evaluate(options[':max'], env, run))])
    return evaluate_range


OPERATIONS['range'] = (OPERATIONS['range'][0], (':max',), OPERATIONS['range'][2])
FORMS['range'] = capped(FORMS['range'])
```
