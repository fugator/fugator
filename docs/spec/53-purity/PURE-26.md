---
type: rule
id: PURE-26
title: "Reine Rekursion ist erlaubt, auch wenn sie liest"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
implementation: "kein eigener Code: Reine Rekursion bekommt keinen Befund ([[PURE-27]]); das Modell rechnet sie bis zwanzig Aufrufe tief ([[PURE-30]])"
---
# PURE-26 Reine Rekursion ist erlaubt, auch wenn sie liest

> Ist ein rekursiver Operator rein, ist das erlaubt, auch wenn er liest: `(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))` ergibt `(hoch 3)` = 8.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ist er rein, ist das erlaubt, auch wenn er liest: `(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))` ergibt `(hoch 3)` = 8.“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von Z12 ([[ADR-0042]]); „er“ ist ein rekursiver Operator ([[PURE-25]]). `kern.md` 3 Nr. 6: „Rekursion ist nur reinen Operatoren auf der CPU erlaubt“; rein heißt ohne Zustand und ohne Wirkung ([[PURE-05]]), Lesen ist erlaubt. G12 der Probe ruft `hoch` unter `:pure` auf.

Der Satz verlangt 8:

```fuga clean value=8
(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))
(hoch 3)
```

`schritte` liest `tick-dt` und ist rein, also erlaubt. `tick-dt` ist eine `Duration` ([[TIME-04]]), und `seconds` zeigte die Summe dreier Perioden in Sekunden ([[TIME-10]]); das Modell hält aber an, denn `schritte` ist rekursiv und damit nicht klein ([[INCR-18]]), und ob `check` dazu `W-KOSTEN-02` gibt, hängt an der Rate von `tick-dt` (Kasten `rates` in [[71-incremental]]):

```fuga clean open=rates
(defop schritte [(n Int)] -> Duration (if (< n 1) (seconds 0.0) (+ tick-dt (schritte (- n 1)))))
(seconds (schritte 3))
```
