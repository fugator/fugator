---
type: rule
id: ENTER-12
title: "entered? ist eine Zelle"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "E16 Regel 6"
implementation: "kein eigener Code: das Bit eines Kontexts ist eine Zelle seines Kontexts ([[ENTER-04]]), und `swap` ([[69-swap]]) ordnet es zu wie jede Zelle mit Zustand; findet es keine Stelle, ist es ein Verlust ([[SWAP-12]]), wo in seiner Form Zustand oder ein `(entered?)` steht ([[SWAP-34]])"
---
# ENTER-12 entered? ist eine Zelle

> `entered?` ist eine Zelle.

Aus E16 Regel 6, Satz 1 ([[ADR-0074]], Satz N49). Löscht ein Swap einen Zweig, der schon lief, verliert er mit ihm sein Bit (B1 Regel 2); ohne `confirm` wird er abgelehnt ([[SWAP-14]]), wenn in dem `if` ein `(entered?)` oder anderer Zustand steht ([[SWAP-34]]):

```fuga clean value=100,2,3,4,5,6
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (if (entered?) 100 t) 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

```fuga clean value=100,2,3,40,50,60
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (if (entered?) 100 t) 0))
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```
