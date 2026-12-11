---
type: rule
id: COLL-09
title: "for-each und filter über eine Seq liefern wieder eine"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`result_of` in [[EACH-03]] und `eval_filter` in [[COLL-33]] geben die `Seq` weiter, `collection_kind` in [[64-collections]] ihre Art; `fold` und die Aggregate geben einen Wert"
---
# COLL-09 `for-each` und `filter` über eine `Seq` liefern wieder eine

> `for-each` und `filter` über sie liefern wieder eine, `fold` und Aggregate verbrauchen sie.

Der zweite Satz von Z10 ([[ADR-0052]]); „sie“ ist die `Seq` aus dem ersten Satz ([[COLL-08]]). `filter` über eine Folge liefert wieder eine, und ein `:key` über ihr ist ein Fehler ([[COLL-13]]):

```fuga finding=E-SAMMLUNG-06@1
(for-each [i (filter (range 4) (fn [i] (< 1 i))) :key i]
  (prev i 0))
```

`fold` und die Aggregate verbrauchen sie; ihr Ergebnis ist ein Wert und keine Folge:

```fuga clean value=14
(sum (for-each [i (range 4)] (* i i)))
```

```fuga clean value=6
(fold 0 (range 4) (fn [a i] (+ a i)))
```

Den dritten Satz von Z10 sagt [[COLL-12]]. Der vierte sagt, was daraus folgt: `(mean (for-each [o nb] o.pos) :else b.pos)` aus `26-schwarm` baut keine Liste. Das Beispiel braucht Records und `neighbours`; beide kennt das Modell nicht.
