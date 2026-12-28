---
type: rule
id: ISLAND-23
title: "Der Bildtakt ohne Bildschirm"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-23 Der Bildtakt ohne Bildschirm

> Eine Island im Bildtakt rechnet ohne Bildschirm mit festem Takt 60 auf dem Raster: Tick k bei ⌊k·254.016.000.000/60⌋.

Aus Z15 ([[ADR-0056]]), mit E13 ("ohne Bildschirm fester Takt 60") und [[ISLAND-01]]. Ohne eine Zeile `:shows` im Drehbuch ([[LAG-28]]) gibt es im Modell keinen Bildschirm; so rechnen `main` ([[TICK-01]]) und jede Island mit `:tick :display`. Ihre Ticks liegen bei 0, 16,667 und 33,333 ms, und `tick-rate` ist 60.0 ([[ISLAND-30]]):

```fuga clean value=0.0,60.0,60.0
(defisland a :tick :display :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Mit Bildschirm ist ein Tick ein gezeigtes Bild (E13): Wie oft `main` dann rechnet, sagen [[LAG-21]] bis [[LAG-26]] ([[ADR-0181]]), auch, dass `:rate` den Takt festlegt. Eine Island im Bildtakt mit `:replicate :exact` rechnet das Modell nicht: Mit Bildschirm hätte sie keinen festen Takt (Kasten `offline`):

```fuga clean open=offline
(defisland a :tick :display :replicate :exact :out [(n Int :init 0)] (send 1 -> n))
(port a n)
```

## Modell

```python
DISPLAY = Clock(60, screen=True)       # the display clock without a screen; main runs on it too (TICK-01)
```
