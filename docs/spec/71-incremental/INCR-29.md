---
type: rule
id: INCR-29
title: "Die Rate einer Zelle"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "keiner, wie [[INCR-28]]"
---
# INCR-29 Die Rate einer Zelle

> Eine Zelle hat für den Hinweis die höchste Rate der Eingänge der Rechnung, die ihr den neuen Wert gibt, ohne ihren eigenen vorigen Wert.

Neuer Wortlaut N2, Karte F3a, Antwort A ([[ADR-0085]]). Von Hand: Die Zelle `strokes` in 15-strich-leben hat die Rate „in jedem Tick“, weil ihr neuer Wert aus `aged` kommt und `aged` `now` liest; eine Zelle, die nur zählt, `(+ (prev n 0) 1)`, hat sie nicht. Was an einem solchen Zähler hängt, läuft in jedem Tick und bekommt keinen Hinweis; der Bericht zeigt es:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (for-each [i [1 2]] (* i n)))')
L L L L  (for-each [i [1 2]] (* i n))
L S S S  [1 2]
```
