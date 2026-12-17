---
type: rule
id: FADE-45
title: "Die Folge der Elemente"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_retain` in [[FADE-43]]"
---
# FADE-45 Die Folge der Elemente

> Zuerst stehen die Elemente von `xs` in ihrer Folge, dann die fehlenden, das früher verschwundene zuerst, bei gleichem Tick in ihrer vorigen Folge.

Aus P13 ([[ADR-0070]]); eine Lesart: Was da ist, behält die Folge von `xs`, und was fehlt, hängt hinten an, ohne die Folge der anderen zu ändern. Im zweiten Tick fehlt die 1, im dritten auch die 2; die 1 verschwand früher und steht vor der 2:

```fuga clean value=[1|2|3],[2|3|1],[3|1|2]
(let [t (+ (prev t 0) 1)
      xs (if (< t 2) [1 2 3] (if (< t 3) [2 3] [3]))]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.value))
```

Verschwinden beide im selben Tick, bleibt ihre vorige Folge:

```fuga clean value=[1|2|3],[3|1|2]
(let [t (+ (prev t 0) 1)
      xs (if (< t 2) [1 2 3] [3])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.value))
```
