---
type: rule
id: LAG-25
title: "Ohne Bildschirm"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`picture_rate` in [[LAG-23]] und `display_clock` in [[LAG-26]]"
---
# LAG-25 Ohne Bildschirm

> Zeigt gerade kein Bildschirm ein Bild, rechnet eine Island im Bildtakt weiter, ohne `:rate` mit 60 Ticks in der Sekunde.

Satz B5 ([[ADR-0181]]). Ist der Beamer aus oder das Fenster klein gemacht, laufen Licht, Musik und Ablauf weiter. Hier geht ein Schirm mit 30 Bildern in Tick 8 von `show` aus, nach einer Fünfzehntelsekunde; danach kommen die Ticks 60-mal in der Sekunde:

```fuga clean value=0,4,8,10,12
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; @ 0 wand :shows 30
;; @ 8 wand :shows 0
```

Mit `:rate` bleibt es bei dessen Takt:

```fuga clean value=0,4,8,12,16
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; @ 0 wand :shows 30
;; @ 8 wand :shows 0
```
