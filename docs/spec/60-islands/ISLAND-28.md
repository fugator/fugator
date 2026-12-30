---
type: rule
id: ISLAND-28
title: "Die Obergrenze :max-dt"
status: decided
source: "korpus/befunde.md E13"
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-28 Die Obergrenze `:max-dt`

> Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms).

Wortgleich aus E13 (kern 7 Nr. 4), wie [[ADR-0056]] unter Z1 ihn zitiert. Gemeint ist, mit Z16: Außerhalb von `:exact` ist `tick-dt` höchstens `:max-dt`, ohne Angabe 100 ms. Exakt macht eine Island `:replicate :exact` ([[ISLAND-13]]). Was hinter einem geschriebenen `:max-dt` steht, sagt [[ISLAND-40]].

Die Island `langsam` rechnet mit 5 Hz; ihre Periode ist 200 ms. Ohne `:exact` ist ihr `tick-dt` 100 ms, und sie sendet `tick-rate` 10.0; der Prüfer gibt dazu einen Hinweis ([[ISLAND-31]]):

```fuga finding=W-HINWEIS-09@1 value=0.0,10.0,10.0
(defisland langsam :tick 5 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port langsam r)
```

Exakt sendet sie 5.0:

```fuga clean value=0.0,5.0,5.0
(defisland langsam :tick 5 :replicate :exact :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port langsam r)
```

## Modell

```python
MAX_DT = SECOND // 10     # 100 ms


def lapse_of(clock, k, head, last=None):
    """The time from the tick the island computed before, which lay at `last`, to its tick k; in its first tick a period
    (ISLAND-29). tick-dt is at most :max-dt, in :exact only after a gap, and there at least a period (LAG-09); main has no head."""
    beat = period(clock, k)
    whole = beat if last is None else clock.time(k) - last
    beat, dt = min(beat, whole), min(whole, limit_of(head))
    return Lapse(max(dt, beat) if head and is_exact(head) else dt, whole, beat)
```
