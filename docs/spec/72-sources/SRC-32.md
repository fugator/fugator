---
type: rule
id: SRC-32
title: "Jedes Pen bekommt die Striche der Maus"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "keiner: Was `Pen` liefert, schreibt im Modell das Drehbuch eines Beispiels ([[ADR-0091]]), ohne zu sagen, ob es vom Stift oder von der Maus kommt"
---
# SRC-32 Jedes Pen bekommt die Striche der Maus

> Einen Strich der Maus bekommt jedes `Pen`, auch eines, das ein `:device` nennt.

Antwort 1 auf [[NR-222]] ([[ADR-0168]]). Ein Programm, das für ein Tablett geschrieben ist, läuft so ohne Änderung am Laptop. Hat ein Programm zwei `Pen`, kommt ein Strich der Maus an beiden an; zeichnen beide auf dieselbe Leinwand, liegt er dort doppelt.

Zwei Tablette, beide beim Namen genannt. Solange niemand zeichnet, kommt an keinem etwas an:

```fuga clean value=0,0
(use core input)
(Pen links :device "Huion")
(Pen rechts :device "Wacom")
(+ (count (port links pen)) (count (port rechts pen)))
```

Ein Strich der Maus steht im Drehbuch deshalb zweimal, einmal je `Pen`. Von Hand gibt das Programm 0, 2, 0; das Modell hält an, bis es die Typen von [[SRC-04]] kennt:

```fuga clean open=library
(use core input)
(Pen links :device "Huion")
(Pen rechts :device "Wacom")
(+ (count (port links pen)) (count (port rechts pen)))
;; @ 1 links pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1 rechts pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```
