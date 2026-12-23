---
type: rule
id: GPU-42
title: "Eine Liste ohne gezeigte Länge nur über bounded"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "list_on_the_gpu in [[GPU-41]]; die Grenze von bounded prüft bounded_loops in [[GPU-43]]."
---
# GPU-42 Eine Liste ohne gezeigte Länge nur über bounded

> In einem GPU-Körper ist eine Liste, deren Länge der Text nicht zeigt, nur über `(bounded liste n)` lesbar.

Satz N28 zu P10 ([[ADR-0058]]). `n` steht als Zahl im Text ([[GPU-43]]); was darüber hinausgeht, schneidet `bounded` ab, und die Runtime warnt ([[COLL-12]]). Welche Länge der Text zeigt, sagen [[COLL-66]] und [[COLL-67]]; eine Grenze im Typ kommt mit den Typen (K20). Im Dokument liest der Delegate `q.kraft`; hier sind die Quellen Zahlen, und es ergibt 1.75; ohne `bounded` ist es `E-GPU-04`:

```fuga clean value=2x1[1.75;1.75] size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 (bounded quellen 8) (fn [a q] (+ a q))))))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 quellen (fn [a q] (+ a q))))))
```
