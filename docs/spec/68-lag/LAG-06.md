---
type: rule
id: LAG-06
title: "Ein nachgeholter Tick"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`compute` und `arrival` der `Islands` in [[61-ports]]"
---
# LAG-06 Ein nachgeholter Tick

> Ein nachgeholter Tick liest, rechnet und sendet wie jeder andere.

Satz R6 ([[ADR-0181]]). Er liest, was ihm bis zu seinem Beginn zugestellt ist ([[ISLAND-05]]) und eine Sendezeit vor seiner Zeit hat ([[ISLAND-03]]). Seine Nachrichten tragen die Zeit seines Ticks ([[ISLAND-02]]), und seine Wirkungen geschehen ([[EFFECT-10]]). `welt` steht hier ab ihrem Tick 6 für eine Zwanzigstelsekunde, holt die Ticks 6 bis 11 nach und liest in jedem, was `takt` bis dahin gesendet hat, nicht das Neueste:

```pycon
>>> text = """(defisland takt :tick 120 :out [(k Int :init 0)]
...   (let [k (+ (prev k 0) 1)] (send k -> k)))
... (defisland welt :tick 120 :in [(k Int :from takt)] :out [(n Int :init 0)]
...   (send k -> n) [(round-int (* 120.0 (seconds now))) k])
... (port welt n)
... ;; @ 6 welt :stands 0.05"""
>>> island_values(text, 'welt', 14)[5:]
[(5, 5), (6, 6), (7, 7), (8, 8), (9, 9), (10, 10), (11, 11), (12, 12), (13, 13)]
```

Ein DMX-Wert oder eine MIDI-Note aus einem nachgeholten Tick geht hinaus, höchstens eine Zehntelsekunde zu spät; eine aus einem ausgefallenen nicht ([[LAG-05]]). Hier sendet `licht` in jedem Tick seine Nummer und steht ab Tick 2 für 0,15 Sekunden; die Ticks 2 bis 7 fallen aus:

```pycon
>>> text = """(DmxOut buehne :universe 1 :in [(hell Int :at 1)])
... (defisland licht :tick 120 :out [(n Int :init 0)]
...   (let [k (round-int (* 120.0 (seconds now)))] (send k -> buehne.hell) k))
... ;; @ 2 :stands 0.15"""
>>> island_values(text, 'licht', 6)
[0, 1, 8, 9, 10, 11]
```
