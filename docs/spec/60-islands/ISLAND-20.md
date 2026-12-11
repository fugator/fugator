---
type: rule
id: ISLAND-20
title: "Zwei Arten Takt"
status: decided
source: "E13 (kern 7 Nr. 2)"
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-20 Zwei Arten Takt

> Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60).

Wortgleich aus E13, wie [[ADR-0056]] unter Z1 ihn zitiert; kern 7 Nr. 2 sagt es kürzer, und bei Abweichung gilt E13 (Vorrede von kern). Eine Quelle pro Island heißt: ein `:tick` ([[ISLAND-09]]). Auf dem Raster liegen die Ticks nach [[ISLAND-01]], in einer Island im Sample-Takt ist jedes Sample ein Tick ([[ISLAND-22]]); im Bildtakt rechnet das Modell ohne Bildschirm mit festem Takt 60 ([[ISLAND-23]]). Die Island im Block-Takt bleibt als eigene Art ([[ISLAND-21]]).

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :tick :display :out [(n Int :init 0)] (send 1 -> n))
```
