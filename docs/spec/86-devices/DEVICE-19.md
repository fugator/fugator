---
type: rule
id: DEVICE-19
title: "Wann level kommt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Wann ein Mikrofon liefert, tut der Host; ein Drehbuch schreibt es"
---
# DEVICE-19 Wann level kommt

> `level` kommt zu jedem Tick von `show`, also 120-mal je Sekunde.

Satz N19 zu F3 ([[ADR-0124]]). So liest `main` mit 60 Hz den Pegel der letzten 1/120 Sekunde, und mit `:read :all` beide:

```fuga clean value=0,2,2
(AudioIn mic)
(count (port mic level :read :all))
;; @ 0 mic level 0.0
;; @ 1 mic level 0.5
;; @ 2 mic level 0.25
;; @ 3 mic level 0.25
```
```fuga clean value=0.0,0.5,0.25
(AudioIn mic)
(port mic level)
;; @ 0 mic level 0.0
;; @ 1 mic level 0.5
;; @ 2 mic level 0.25
;; @ 3 mic level 0.25
```
