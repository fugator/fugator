---
type: rule
id: ISLAND-21
title: "Die Island im Block-Takt"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-21 Die Island im Block-Takt

> Eine Island mit `:tick (block n :of f)` hat ihren Tick k bei ⌊k·n·254.016.000.000/f⌋, und ein Tick ist ein Block.

Aus Z7 ([[ADR-0056]]), eine Lesart. E13 sagt: "ein Tick ist ein Block als Wert", `kern.md` 2 Nr. 8 zeigt `:tick (block 512 :of 48000)` (K20). Wann ein Tick liegt, folgt aus [[ISLAND-01]] mit dem Takt f/n. Bei `(block 512 :of 48000)` liegen die Ticks 2.709.504.000 Einheiten auseinander, 10,667 ms, und `tick-rate` ist 93.75 ([[ISLAND-30]]):

```fuga clean value=0.0,93.75,93.75
(defisland a :tick (block 512 :of 48000) :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Was ein Block als Wert ist, gehört zu den Typen (K20); das Modell kennt ihn nicht (Kasten `values` in [[20-expressions]]).

## Modell

```python
def block_clock(n, f):
    """Tick k of an island on the block clock lies where sample k·n of f samples per second would lie."""
    return Clock(f, step=n)
```
