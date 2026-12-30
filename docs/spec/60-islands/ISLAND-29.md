---
type: rule
id: ISLAND-29
title: "tick-dt im ersten Tick"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`period` in [[ISLAND-27]]: im ersten Tick die Periode, die dann gilt; im Bildtakt die des Bildschirms ([[LAG-21]]), ohne einen 1/60 ([[ISLAND-23]])"
---
# ISLAND-29 `tick-dt` im ersten Tick

> Im ersten Tick einer Island ist `tick-dt` ihre erste Periode: die Zeit bis zu ihrem zweiten Tick, im Bildtakt die Periode der Anzeige.

Aus P5 ([[ADR-0056]]), Satz N31. kern 7 Nr. 4 sagt: "`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island" ([[ISLAND-27]]); im ersten Tick gibt es keinen vorigen. Außerhalb von `:exact` ist auch dieses `tick-dt` höchstens `:max-dt` ([[ISLAND-28]]). Im Bildtakt ohne Bildschirm ist die Periode der Anzeige 1/60 s ([[ISLAND-23]]). Das kostet: Wer `tick-dt` aufsummiert, wie `alter` in SZ-01 mit `(+ (prev a 0.0) (seconds tick-dt))`, ist von Anfang an eine Periode voraus.

Die Island `a` mit 50 Hz sendet in jedem Tick `tick-rate`; `main` liest in Tick 1 (16,667 ms), was `a` in Tick 0 gesendet hat:

```fuga clean value=0.0,50.0,50.0
(defisland a :tick 50 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Die Beispiele des Dokuments: `tick-rate` im ersten Tick bei `:tick 120` ist 120.0, bei `:tick 48000 :block 256` 48000.0. Der Startwert von `r0` liest es in Tick 0, und die Island sendet es danach in jedem Tick:

```fuga clean value=0.0,120.0,120.0
(defisland a :tick 120 :out [(r Float :init 0.0)]
  (let [r0 (prev r0 tick-rate)] (send r0 -> r)))
(port a r)
```

```fuga clean value=0.0,48000.0,48000.0
(defisland klang :tick 48000 :block 256 :out [(r Float :init 0.0)]
  (let [r0 (prev r0 tick-rate)] (send r0 -> r)))
(port klang r)
```

Bei `:tick (block 512 :of 48000)` ist es 93.75 ([[ISLAND-21]]), im Bildtakt ohne Bildschirm 60.0 ([[ISLAND-23]]).
