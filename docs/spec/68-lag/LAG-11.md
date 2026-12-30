---
type: rule
id: LAG-11
title: "In welcher Folge es weitergeht"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`moment` der `Clock` in [[60-islands]] und `next_instant` in [[61-ports]]"
---
# LAG-11 In welcher Folge es weitergeht

> Hingen mehrere Islands zugleich, beginnen ihre fälligen Ticks danach in der Folge ihrer Zeiten; eine Island im Bildtakt wartet darauf höchstens eine Periode.

Satz R11 ([[ADR-0181]]). Ohne den Satz begänne `main` seinen einen Tick vielleicht, bevor eine andere Island nachgeholt hat, und läse die Zeit von vor dem Hänger: Eine Musik, deren Stelle `ablauf` rechnet, spränge für ein Bild zwei Sekunden zurück. Hier steht alles von Tick 2 bis Tick 14 von `show`. `main` rechnet danach Tick 7 und liest, was `ablauf` in ihrem Tick 13 gesendet hat, in dem Tick vor diesem:

```fuga finding=W-KOSTEN-02@3 value=[0|-1],[7|13],[8|15]
(defisland ablauf :tick 120 :out [(k Int :init -1)]
  (send (round-int (* 120.0 (seconds now))) -> k))
[(round-int (* 60.0 (seconds now))) (port ablauf k)]
;; @ 2 :stands 0.1
```

Ein Tick, der zu dieser Zeit pünktlich ist, war später fällig als alle, die gewartet haben, und kommt nach ihnen. Das Warten ist auf ein Bild begrenzt; danach gilt [[LAG-10]]. Im Modell rechnet ein Tick ohne Dauer, wenn das Drehbuch nichts anderes sagt ([[LAG-34]]), und niemand wartet; wo jemand warten müsste, hält es am Kasten `lag-order` an.
