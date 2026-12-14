---
type: rule
id: GPU-24
title: "Was nicht lesbar ist, ist auch eingefangen ein Fehler"
status: decided
source: "NF Schritt 1 Nr. 8"
decisions:
  - "[[ADR-0058]]"
implementation: "list_on_the_gpu in [[GPU-41]]; called_from in [[66-gpu]] folgt einem fn, dessen Namen ein let bindet."
---
# GPU-24 Was nicht lesbar ist, ist auch eingefangen ein Fehler

> Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.

Der Satz aus NF Schritt 1, wörtlich ([[ADR-0058]], Z1.66). `quellen` steht nur im `fn`, und der `fn` fängt es ein; im GPU-Körper aufgerufen ist es `E-GPU-04` am Aufruf. `quellen` ist eine Liste, deren Länge der Text nicht zeigt ([[GPU-42]]):

```fuga finding=E-GPU-04@3 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))
      f (fn [x] (fold x quellen (fn [s q] (+ s q))))]
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
```

Auf der CPU aufgerufen geht es:

```fuga clean value=2.0
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))
      f (fn [x] (fold x quellen (fn [s q] (+ s q))))]
  (f 0.25))
```
