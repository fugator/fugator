---
type: rule
id: REC-04
title: "Ein Feldpfad auf ein fehlendes Feld"
status: decided
diagnostic: E-TYP-11
decisions:
  - "[[ADR-0036]]"
  - "[[ADR-0121]]"
---
# REC-04 Ein Feldpfad auf ein fehlendes Feld

> Ein Feldpfad wie `p.pos` auf ein Feld, das der Typ nicht hat, ist ein Fehler.

Bestätigt als Z6 ([[ADR-0036]]). kern 4.1 Nr. 4 unterscheidet „bloßer Name oder Feldpfad“; `p.pos` ist ein Feldpfad auf das Feld `pos` des Werts von `p`. `Dot` hat kein Feld `y`, und das ist ein Fehler:

```fuga finding=E-TYP-11@3
(defrecord Dot (id Int) (x Float))
(let [p (Dot :id 1 :x 0.5)]
  p.y)
```

Mit `p.x` ist der Wert 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (x Float))
(let [p (Dot :id 1 :x 0.5)]
  p.x)
```

Ein `Int` hat gar keine Felder:

```fuga finding=E-TYP-11@2
(let [p 1]
  p.farbe)
```

Was das Feld wäre, ist danach offen, und aus seinem Gebrauch folgt kein zweiter Befund ([[TYPE-06]]):

```fuga finding=E-TYP-11@3
(defrecord R (x Float))
(let [r (R :x 1.0)
      a r.zz]
  (if a (+ a 1) 2))
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('REC-04')
def no_such_field(facts):
    """A field path to a field the type does not have."""
    return typed_findings(facts, 'E-TYP-11')
```
