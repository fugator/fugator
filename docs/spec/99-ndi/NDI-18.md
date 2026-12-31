---
type: rule
id: NDI-18
title: "Ein NdiOut gibt keinen Takt"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`first_output` in [[LAG-21]]"
---
# NDI-18 Ein NdiOut gibt keinen Takt

> Den Takt von `main` bestimmt ein `NdiOut` nicht.

Satz N18 zu W3 ([[ADR-0204]]). [[LAG-21]] zählt die Bilder, die der Bildschirm eines `Output` zeigt, und ein `NdiOut` hat keinen. Hier steht `sende` im Text zuerst, und `main` folgt trotzdem dem Schirm mit 30 Bildern:

```fuga clean value=0,4,8,12
(NdiOut sende)
(output sende (generate (pixels 1 1) (fn [p] 0.5)))
(output main  (generate (pixels 1 1) (fn [p] 0.5)))
(round-int (* 120.0 (seconds now)))
;; @ 0 main :shows 30
```

Schreibt `main` nur an ihn, rechnet sie mit 60 Ticks in der Sekunde ([[ISLAND-23]]), gleich was `:fps` sagt:

```fuga clean value=0,2,4
(NdiOut sende :fps 30)
(output sende (generate (pixels 1 1) (fn [p] 0.5)))
(round-int (* 120.0 (seconds now)))
;; @ 0 main :shows 30
```

Eine Zeile `:shows` im Drehbuch nennt ihn darum nicht ([[LAG-28]]):

```pycon
>>> showing('sende', '30', read('(NdiOut sende)'))
Traceback (most recent call last):
    ...
ValueError: sende ist kein Bild-Ausgang mit einem Bildschirm
```
