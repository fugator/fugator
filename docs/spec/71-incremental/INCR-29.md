---
type: rule
id: INCR-29
title: "Die Rate einer Zelle"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "`rates_of` in [[INCR-28]]: die kleinsten Raten, die die Gleichungen der Namen zulassen; der eigene vorige Wert einer Zelle trägt so nichts bei"
---
# INCR-29 Die Rate einer Zelle

> Eine Zelle hat für den Hinweis die höchste Rate der Eingänge der Rechnung, die ihr den neuen Wert gibt, ohne ihren eigenen vorigen Wert.

Neuer Wortlaut N2, Karte F3a, Antwort A ([[ADR-0085]]). Von Hand: Die Zelle `strokes` in 15-strich-leben hat die Rate „in jedem Tick“, weil ihr neuer Wert aus `aged` kommt und `aged` `now` liest; eine Zelle, die nur zählt, `(+ (prev n 0) 1)`, hat sie nicht. Was an einem solchen Zähler hängt, läuft in jedem Tick und bekommt keinen Hinweis; der Bericht zeigt es:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (for-each [i [1 2]] (* i n)))')
L L L L  (for-each [i [1 2]] (* i n))
L S S S  [1 2]
```

Das Modell nimmt von den Raten, die die Gleichungen der Namen zulassen, die kleinsten (`rates_of` in [[INCR-28]]); den vorigen Wert der eigenen Zelle zählt es so nicht. Der Zähler bekommt keinen Hinweis, auch wenn das Programm `now` liest:

```fuga clean value=3,6,9,12
(let [n (+ (prev n 0) 1)] (+ (round-int (seconds now)) (fold 0 [1 2] (fn [a i] (+ a (* i n))))))
```

Kommt der neue Wert aus `now`, hat die Zelle die Rate, und was an ihr hängt, auch:

```fuga finding=W-KOSTEN-02@2
(let [s (+ (prev s 0.0) (seconds now))]
  (for-each [x [1.0 2.0]] (* x s)))
```
