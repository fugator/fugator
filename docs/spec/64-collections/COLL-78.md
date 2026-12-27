---
type: rule
id: COLL-78
title: "Ein Pool im `prev` bleibt auf seiner Seite"
status: proposed
decisions:
  - "[[ADR-0180]]"
diagnostic: E-TYP-05
implementation: "`on_one_side` in [[64-collections]]; gemeldet mit den anderen Befunden der Typen an [[PREV-12]]"
---
# COLL-78 Ein Pool im `prev` bleibt auf seiner Seite

> Zeigt der Text, dass ein `prev` einen Pool der anderen Seite schreibt, als sein Startwert hat, ist es `E-TYP-05`.

Satz N11, Antwort 1 auf [[NR-247]] ([[ADR-0180]], ohne Karte), so weit der Text es zeigt. Ein Pool lebt in einer Domäne, auch durch `prev` (E11 in `befunde.md`); die Zelle liegt, wo ihr Startwert liegt, wie der Startwert auch ihren Typ bestimmt ([[PREV-07]]). Der Ausweg ist ein `:domain` am Startwert:

```fuga finding=E-TYP-05@2
(let [zahlen (pool Int :capacity 2 :domain :cpu)
      vorher (prev zahlen (pool Int :capacity 2))]
  1)
```

```fuga clean value=1,1
(let [zahlen (pool Int :capacity 2 :domain :cpu)
      vorher (prev zahlen (pool Int :capacity 2 :domain :cpu))]
  1)
```

```fuga finding=E-TYP-05@2
(let [teilchen (pool Int :capacity 2)
      vorher (prev teilchen (pool Int :capacity 2 :domain :cpu))]
  (count vorher))
```

Was mit `vorher` weiter gerechnet wird, misst der Prüfer an der Seite des Startwerts. Hier ist sie die GPU, und dort wirkt nichts je Element ([[GPU-36]]):

```fuga finding=E-TYP-05@2,E-GPU-12@3
(let [zahlen (pool Int :capacity 2 :domain :cpu)
      vorher (prev zahlen (pool Int :capacity 2))]
  (for-each [p vorher] (send p -> q)))
```

Es genügt ein Zweig, der einen anderen Pool schreibt, auch durch `append`, ein `do` und eine zweite Zelle:

```fuga finding=E-TYP-05@4
(let [t (+ (prev t 0) 1)
      c (pool Int :capacity 2 :domain :cpu)
      s (if (< t 3) c (append (do (pool Int :capacity 2)) [1]))
      v (prev s c)]
  1)
```

```fuga finding=E-TYP-05@1,E-TYP-05@2
(let [a (prev b (pool Int :capacity 2 :domain :cpu))
      b (prev a (pool Int :capacity 2))]
  1)
```

Zeigt der Text die Seite nicht, etwa hinter einem Aufruf, oder zeigt er für den Startwert beide, bleibt es offen ([[NR-247]]):

```fuga clean value=1,1
(let [f (fn [p] p)
      zahlen (pool Int :capacity 2 :domain :cpu)
      neu    (f zahlen)
      vorher (prev neu (pool Int :capacity 2 :domain :cpu))]
  1)
```
