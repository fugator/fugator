---
type: rule
id: STORE-28
title: "Save ist Host-Zustand"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N19 Punkt 4"
---
# STORE-28 Save ist Host-Zustand

> `Save` ist kein Fall davon: `Stored` ist Host-Zustand.

Aus N19 Punkt 4, Satz 1 ([[ADR-0074]], Satz N28): Ein `Save` gilt, auch wenn ein Tick wieder aufgenommen wird. In der Island aus Z4 mit `:resume true` hält `besucher` nach dem Neustart 2, wie der erste Lauf es hinterließ; `main` liest es ([[STORE-04]]):

```fuga clean value=[0|0],[1|1],[2|2],[0|2],[4|2],[5|2]
(Stored besucher :type Int :else 0)
(defisland logik :tick 60 :resume true
  :out [(zahl Int :init 0)]
  (let [t     (+ (prev t 0) 1)
        heute (+ (prev heute (stored besucher)) 1)]
    (when (< t 3) (Save besucher heute))
    (send heute -> zahl)))
[(port logik zahl) (stored besucher)]
;; === restart 3
```

Auch nach einem Swap, der einen gerechneten Block kürzt, bleibt, was die Island zuletzt gespeichert hat ([[STORE-03]]). Der alte Block hinterließ 32, die neue Fassung hat bis zum Neustart 16 Samples weitergezählt:

```fuga clean value=0,7,39,48
(Stored n :type Int :else 0)
(defisland a :tick 480 :block 32 :out [(o Int :init 0)]
  (let [v (stored n)] (Save n (+ v 1)) (send v -> o)))
(port a o)
;; === swap 1
(Stored n :type Int :else 0)
(defisland a :tick 480 :block 4 :out [(o Int :init 0)]
  (let [v (stored n)] (Save n (+ v 1)) (send v -> o)))
(port a o)
;; === restart 3
(Stored n :type Int :else 0)
(stored n)
```

## Modell

`left` gibt, was jedes `Stored` nach einem Lauf hält: was es bei seinem Beginn hielt, dann jedes `Save` in der Folge, in der sie gerechnet sind. Ein Tick, der wieder aufgenommen wird, speichert nichts neu ([[STORE-27]]), und ein `Save` bleibt.

```python
def left(islands):
    """What each Stored holds after a run."""
    kept = dict(islands.kept)
    for s in islands.saves:
        kept[s.port] = s.value
    return kept
```
