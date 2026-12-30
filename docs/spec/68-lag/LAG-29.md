---
type: rule
id: LAG-29
title: "In der Aufnahme"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "keiner: Eine Aufnahme schreibt der Host; das Drehbuch eines Beispiels schreibt es mit [[LAG-27]], [[LAG-28]] und [[LAG-34]]"
---
# LAG-29 In der Aufnahme

> Eine Aufnahme hält je Island fest, welche Ticks sie gerechnet hat und bis zu welchem Tick jeder anderen Island sie dabei gelesen hat; wer sie nachspielt, rechnet dieselben Ticks mit denselben Eingängen.

Satz D2 ([[ADR-0181]]). Beides ist entschieden: 6.6 Punkt 3 sagt es von den ausgelassenen Ticks, 8.2 Punkt 2 von der Zustellung. Die Zustellung gehört dazu, weil schon ein Rückstand, der keinen Tick kostet, sie ändert. Hier hängt `welt` eine Zwanzigstelsekunde und holt alles nach; `main` liest trotzdem zwei Bilder lang nichts Neues:

```fuga clean value=0,2,4,4,4,10,12
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 4 welt :stands 0.05
```

Rückstand ist damit ein Eingang wie eine Taste oder ein Bild, das zu spät kam ([[MEDIA-05]]), und [[ZS-10]] bleibt wahr. Auch die Bildrate jedes Schirms hält sie fest ([[LAG-28]]). Wie die Aufnahme es schreibt, gehört zum Kasten `journal` ([[74-time]]); im Drehbuch schreibt man [[LAG-27]] und [[LAG-34]].
