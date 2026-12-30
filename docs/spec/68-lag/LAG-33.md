---
type: rule
id: LAG-33
title: "Rückstand ist kein Fehler"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`next_run` der `Clock` in [[60-islands]] überspringt einen Tick, ohne dass etwas scheitert"
---
# LAG-33 Rückstand ist kein Fehler

> Rückstand ist kein Fehler: Kein Ausdruck scheitert daran, und kein Swap geht deshalb zurück.

Satz M3 ([[ADR-0181]]), aus 6.6 Punkte 1 und 13. Die Ausnahme dort, `:installation` mit einem `Budget`, kommt mit dem `Budget`; bis dahin gibt es sie nicht. `check` sagt zum Rückstand nichts, denn wie schnell ein Rechner ist, steht nicht im Text. Eine Island, die steht, hat dort, wo man sie liest, ihren letzten Wert:

```fuga clean value=0,1,2,2,2,2,2,2,15
(defisland welt :tick 120 :max-catchup 0 :out [(n Int :init 0)]
  (send (round-int (* 120.0 (seconds now))) -> n))
(port welt n)
;; @ 3 welt :stands 0.1
```
