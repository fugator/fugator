---
type: rule
id: SWAP-29
title: "Ein möglicher Verlust"
status: proposed
source: "nd-abschluss.md N15 Punkt 4"
implementation: "`loses` ([[SWAP-30]]): Außer in einer exakten Island zählt jeder Platz, der wegfällt, auch ein leerer"
---
# SWAP-29 Ein möglicher Verlust

> Der mögliche Verlust zählt wie ein Verlust nach B1 und braucht seine Bestätigung im Voraus: bei geschütztem Zustand die eines Menschen, bei festem auch die des Editors, wenn es keinen Kandidaten gibt.

Aus N15 Punkt 4, Satz 2; Satz 1 sagt, dass das für nicht exakten Zustand gilt. „Möglich“ ist der Verlust, wo er vom Wert bei T abhängt, etwa von belegten Plätzen jenseits einer kleineren Kapazität (N15 Punkt 1). Ob es sie gibt, spielt also keine Rolle: Hier ist immer nur einer der ersten beiden Plätze belegt, der Swap von 5 auf 2 verlöre nichts, und trotzdem braucht er die Bestätigung. Ohne sie rechnet Fassung A weiter ([[SWAP-14]]):

```fuga clean value=<1|_|_|_|_>,<_|2|_|_|_>,<3|_|_|_|_>,<_|4|_|_|_>
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 5 :domain :cpu)) [t]) (fn [x] (= x t)))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]) (fn [x] (= x t)))]
  ps)
```

Mit ihr gilt der Swap:

```fuga clean value=<1|_|_|_|_>,<_|2|_|_|_>,<3|_|_|_|_>,<_|4>
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 5 :domain :cpu)) [t]) (fn [x] (= x t)))]
  ps)
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]) (fn [x] (= x t)))]
  ps)
```

Wer bestätigt, ein Mensch oder der Editor, unterscheidet das Modell nicht; es kennt nur `confirm` an der Trennzeile ([[ADR-0076]], Kasten `hints` in [[69-swap]]).
