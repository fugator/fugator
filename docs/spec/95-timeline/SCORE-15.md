---
type: rule
id: SCORE-15
title: "Der Anteil einer Blende"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`shares_of` in [[SCORE-12]]"
---
# SCORE-15 Der Anteil einer Blende

> Beim Einblenden ist der Anteil (k − at) / fade-in, solange das kleiner als 1 ist, beim Ausblenden (until − k) / fade-out ebenso, je einmal gerundet; eine Blende von null oder weniger Sekunden und ein `fade-out` an einem offenen Clip sind keine.

Aus dem Dokument des Pakets ([[ADR-0195]]), gerundet wie in [[LINE-34]]. Ein Viertel und drei Viertel:

```fuga clean value=[1.0|3.0|4.0|3.0|1.0]
(let [s (score [(clip 4.0 (seconds 0) :until (Some (seconds 12)) :fade-in (seconds 4) :fade-out (seconds 4))])]
  (for-each [k [1.0 3.0 6.0 9.0 11.0]] (play s (seconds k) (fn [x t] x) :else 0.0)))
```

Hier sind es Werte, die erst im Lauf feststehen; darum gibt es keinen Fehler wie an einer `Timeline` ([[LINE-20]], [[LINE-39]]):

```fuga clean value=[4.0|4.0|4.0]
(let [f (fn [c] (play (score [c]) (seconds 0) (fn [x t] x) :else 0.0))]
  [(f (clip 4.0 (seconds 0) :fade-in (seconds 0)))
   (f (clip 4.0 (seconds 0) :fade-in (seconds -2)))
   (f (clip 4.0 (seconds 0) :fade-out (seconds 3)))])
```
