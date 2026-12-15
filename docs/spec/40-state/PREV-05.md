---
type: rule
id: PREV-05
title: "Ohne Namen"
status: decided
source: "kern 4.1 Nr. 7 (E1, W04)"
diagnostic: W-ZUSTAND-03
---
# PREV-05 Ohne Namen

> Identität aus Kontext und Name; `prev` über einem Ausdruck ohne Namen gibt eine Warnung.

```fuga finding=W-ZUSTAND-03@2 value=0,6,6
(let [a 3]
  (prev (* a 2) 0))
```

```fuga clean value=0,6,6
(let [a 3
      b (* a 2)]
  (prev b 0))
```

Auch ein Literal ist ein Ausdruck ohne Namen:

```fuga finding=W-ZUSTAND-03@1
(prev 1 0)
```

Ein Loch `_` steht, wo ein Ausdruck stehen müsste (`kern.md` 2 Nr. 13), und das kann auch ein Name sein. Ob dort ein Ausdruck ohne Namen steht, sagen erst die Regeln für Löcher, die das Modell noch nicht kennt (Kasten `holes` in [[20-expressions]]); ebenso bei einem Feldpfad, vor dessen erstem Punkt kein Name steht ([[LET-07]]). Der Prüfer warnt dort nicht, und das Programm ist nicht bestimmt:

```fuga clean open=holes
(let [x (prev _ 0)]
  x)
```

```fuga clean open=values
(let [x (prev .5 0)]
  x)
```

Ein `readback` schreibt der Prüfer für die Regeln über Zustand wie ein `prev` über einem Ausdruck ohne Namen auf ([[GPU-54]]); gewarnt wird nur an einem `prev`.

## Modell

```python
@rule('PREV-05')
def prev_without_name(facts):
    for p in facts.notes.get('prevs', []):
        if p.target is None and not p.unclear and p.head == 'prev':
            yield Finding('W-ZUSTAND-03', p.line, 'prev über einem Ausdruck ohne Namen')
```
