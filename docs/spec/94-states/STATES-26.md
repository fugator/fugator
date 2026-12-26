---
type: rule
id: STATES-26
title: "Ein Ziel ist rein"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-REIN-01
implementation: "`pure_parts` in [[STATES-25]]"
---
# STATES-26 Ein Ziel ist rein

> `start` und jedes Ziel sind rein wie der Körper eines `fn`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). `start` rechnet in einem Tick, ein Ziel in dem Tick, in dem seine Zeile zutrifft. Zustand darin zählte nur diese Ticks und wäre fast immer ein Irrtum; ein `prev` auf einen Namen von außen ist erlaubt ([[FN-02]]):

```fuga finding=E-REIN-01@2,E-REIN-01@3
(defenum Z (A Int) (B))
(states (A (let [j (+ (prev j 0) 1)] j))
  ((A k) (to (A (let [j (+ (prev j 0) 1)] j)) :after 0.1) (to (B) :when true)))
```

```fuga clean value=0,0,2,2
(defenum Z (A Int))
(let [n (+ (prev n -1) 1)]
  (match (states (A 0) ((A k) (to (A (+ (prev n -1) 1)) :when (= n 2)))) ((A k) k)))
```

```fuga clean open=effect-purity
(defenum Z (A) (B))
(states (do (send 1 -> p) (A)) ((A) (to (B) :when true)))
```
