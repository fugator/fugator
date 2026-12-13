---
type: rule
id: COLL-06
title: "Eine Seq hat den Typ einer Liste"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus dem Gerüst: Eine `Seq` ist im Modell eine Liste ([[COLL-10]], [[COLL-12]]); ob etwas eine `Seq` ist, liest der Prüfer am Text (`collection_kind` in [[64-collections]])"
---
# COLL-06 Eine `Seq` hat den Typ einer Liste

> Eine `Seq` hat den Typ einer Liste; dass sie begrenzt ist und nicht gespeichert wird, leitet der Compiler ab.

N4 ([[ADR-0052]], F3). `(range 4)` hat den Typ `(List Int)`; ein `fn`, der eine Liste nimmt, nimmt auch die Folge:

```fuga clean value=6
(let [summe (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (summe (range 4)))
```

`(Seq …)` ist damit kein Typ. Für `(defop f [(xs (Seq Int))] -> Int (count xs))` gab das Dokument den Fehler eines unbekannten Typs ([[TYPE-09]]). Das Modell kennt nur die Typen `Int`, `Float` und `Bool` und hält am Typ des Parameters an:

```fuga clean open=signatures
(defop f [(xs (Seq Int))] -> Int (count xs))
(f (range 4))
```

Wo der Prüfer wissen muss, ob eine Sammlung eine `Seq` ist ([[COLL-13]]), sieht er es am Text: an `range` und `bounded` und an dem, was die Art weitergibt (Abschnitt „Was der Text über eine Sammlung zeigt“ in [[64-collections]]).
