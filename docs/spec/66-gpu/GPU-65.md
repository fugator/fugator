---
type: rule
id: GPU-65
title: "Ein Aufruf in einer :exact-Island, der GPU-Zustand erreicht"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "E-EXAKT-01 prüft das Modell nicht; es hält an einer Island außer main an, die über einen Aufruf einen Wert auf der GPU oder readback erreicht (Kasten island-rasters in [[67-rasters]]); den Weg durch Aufrufe sucht es wie bei [[GPU-23]]."
---
# GPU-65 Ein Aufruf in einer :exact-Island, der GPU-Zustand erreicht

> In einer `:exact`-Island ist ein Aufruf, der GPU-Zustand, einen GPU-Pool oder `readback` erreicht, `E-EXAKT-01`; der Fehler steht am Aufruf und nennt den Weg.

Folgerung Z8 ([[ADR-0058]]), Probe F45. `pegel` liest zurück; aufgerufen in einer Island mit `:replicate :exact` ist das `E-EXAKT-01` am Aufruf, und der Satz nennt `pegel` und `readback`. Eine Rechnung auf der GPU ohne Zustand bleibt dort erlaubt. `E-EXAKT-01` prüft das Modell nicht; es hält an der Island an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters size=2x1
(defop pegel [] -> Float (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
(defisland sim :tick 120 :replicate :exact
  (pegel))
```

```fuga open=island-rasters size=2x1
(defisland sim :tick 120 :replicate :exact
  (generate (rel 1.0) (fn [p] 0.5)))
```
