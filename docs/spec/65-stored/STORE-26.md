---
type: rule
id: STORE-26
title: "tick-dt nach einer Wiederaufnahme"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "kein eigener Code: `begin` ([[65-stored]]) rechnet die Ticks einer Island nach dem Neustart in ihrem Takt weiter, und `tick_dt_of` ([[61-ports]]) gibt jedem Tick einen Schritt des Takts"
---
# STORE-26 tick-dt nach einer Wiederaufnahme

> Im ersten Tick nach einer Wiederaufnahme ist `tick-dt` ein Schritt des Takts der Island.

Aus P11 ([[ADR-0074]], Satz N26). `tick-dt` als Wert kennt das Modell nicht (Kasten `time-values` in [[60-islands]]); `tick-rate` ist eins durch `tick-dt` ([[ISLAND-30]]). Das Beispiel des Dokuments mit `:tick 4` sendet `tick-dt`; hier sendet eine Island mit `:tick 60` `tick-rate`, auch im ersten Tick nach dem Neustart 60.0:

```fuga clean value=0.0,60.0,60.0,0.0,60.0,60.0
(defisland a :tick 60 :resume true
  :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
;; === restart 3
```
