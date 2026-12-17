---
type: rule
id: COLL-64
title: "Die erste Sammlung entscheidet über :key"
status: decided
decisions:
  - "[[ADR-0071]]"
---
# COLL-64 Die erste Sammlung entscheidet über `:key`

> Ob ein `:key` an einem `for-each` über einer `Seq` oder einem Pool steht, entscheidet seine erste Sammlung.

Der Satz N9 aus [[ADR-0071]]; er beantwortet [[NR-62]] ohne Karte. kern 5.2 Nr. 2 sagt: „`:index` und `:key` beziehen sich auf die erste“ ([[EACH-08]]). Steht eine `Seq` an zweiter Stelle, hängt der Zustand am Schlüssel der ersten Sammlung, und die `Seq` wird nur gelesen. Der `for-each` ist gültig ([[COLL-13]] gilt nicht):

```fuga clean value=[0|0],[5|6]
(for-each [x [5 6] i (range 2) :key x] (prev x 0))
```

Steht die `Seq` an erster Stelle, gilt [[COLL-13]]:

```fuga finding=E-SAMMLUNG-06@1
(for-each [i (range 2) x [5 6] :key i] (prev x 0))
```

Neben einem Pool steht ohnehin keine zweite Sammlung ([[COLL-20]], [[COLL-21]]); dort kommt zu `E-SAMMLUNG-05` kein `E-SAMMLUNG-03` ([[COLL-19]]):

```fuga finding=E-SAMMLUNG-05@1
(for-each [x [5 6] p (pool Int :capacity 2 :domain :cpu) :key x] (prev x 0))
```

## Modell

[[COLL-13]] und [[COLL-19]] fragen nur nach der Art der ersten Sammlung. Zeigt sie der Text nicht, nimmt der Prüfer den Typ (`kind_by_type`); die Art einer späteren Sammlung braucht er dafür nicht.

```python
def kind_at_key(node, facts):
    """The kind of collection a :key stands over: that of the first collection of the for-each (COLL-64)."""
    (name, first), kind = each_parts(node)[0][0], kinds_in(node, facts)[0]
    return kind_by_type(first, node, facts) if kind is None else kind
```
