---
type: rule
id: EFFECT-04
title: "Unit in anderen Typen"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Typen kennt das Modell nur als `Int`, `Float`, `Bool` und `Unit` und hält an jedem anderen an, auch an einem, in dem `Unit` steht ([[DEFOP-02]], Kasten `signatures` in [[20-expressions]])"
---
# EFFECT-04 `Unit` in anderen Typen

> `Unit` darf wie jeder Typ in einem anderen stehen, etwa `(Events Unit)` in 35-speichern.

Bestätigt als Z9 ([[ADR-0041]]). K4 nennt `Unit` einen Typ ([[ADR-0003]]), und 35-speichern bekommt nach [[ADR-0010]] Satz 3 keinen Fehler. Dort liest die Island `archiv` die Auslösungen des `Trigger` `sichern` als `(Events Unit)`: "Ausloeser ist kein Control mit Wert, sondern ein Ereignis" (Befund N35.2 in der Datei).

Aus 35-speichern, gekürzt. Das Ziel `files` holt dort `(use core show files)`. Das Modell hält an `use`, `Trigger` und `WriteFile` an (Kasten `library` in [[20-expressions]]) und an `sichern`, das keine Island des Programms ist (Kasten `sources` in [[61-ports]]):

```fuga clean open=library
(use core show files)
(Trigger sichern)
(defisland archiv :tick 10
  :in [(jetzt (Events Unit) :from sichern)]
  (for-each [_ jetzt]
    (send (WriteFile "data/letztes-bild.strokes" "") -> files)))
```
