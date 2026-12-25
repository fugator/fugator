---
type: rule
id: ENTER-14
title: "Neuer Kontext: Eintritt"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "E16 Regel 6"
implementation: "kein eigener Code: ein Kontext, den der Swap nicht zuordnet, hat in der neuen Fassung kein Bit, und sein erster Tick ist ein Eintritt wie beim ersten Start ([[ENTER-04]])"
---
# ENTER-14 Neuer Kontext: Eintritt

> Neuer Kontext: Eintritt.

Aus E16 Regel 6, Satz 3 ([[ADR-0074]], Satz N51). F4, der neue Zweig `(if (< 3 t) (if (entered?) 100 t) t)`: Er läuft zum ersten Mal in Tick 4 und tritt ein:

```fuga clean value=1,2,3,100,5,6
(let [t (+ (prev t 0) 1)]
  t)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 3 t) (if (entered?) 100 t) t))
```

Hinter einem `:key` und in einem `fn` hat nichts Zustand ([[COLL-58]], [[FN-02]]). Ein Zweig dort ist kein Kontext, den der Swap einem der neuen Fassung zuordnet, und deren Zweig tritt ein:

```fuga finding=W-HINWEIS-01@1 value=[1|1],[1|1],11,2
(for-each [x [2 3] :key (if (> x 2) x 1)] 1)
;; === swap 2
(+ 1 (if true (if (entered?) 10 1) 0))
```

```fuga clean value=3,3,10,1
(let [f (fn [] (if (> 3 2) 3 1))]
  (f))
;; === swap 2
(let [f (if (> 3 2) (if (entered?) 10 1) 0)]
  f)
```
