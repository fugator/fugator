---
type: rule
id: PURE-41
title: "Es bleibt bei zwei Zusagen"
status: decided
implementation: "kein eigener Code: Als Zusage kennt der Prüfer nur `:pure` ([[PURE-16]]); an `:gpu` hält er am Kasten `options` in [[52-defop]] an, jedes andere Wort zwischen Ergebnistyp und Körper meldet er mit E-FORM-03 ([[DEFOP-21]])"
decisions:
  - "[[ADR-0080]]"
---
# PURE-41 Es bleibt bei zwei Zusagen

> Am `defop` gibt es zwei Zusagen, `:pure` und `:gpu`, und keine weitere.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Es bleibt bei diesen zwei Zusagen.“, mit der Quelle kern 3 Nr. 2 (Nachtrag vom 03.12.2026, NF Schritt 2). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 2 (NF Schritt 2); „diese zwei“ sind `:pure` und `:gpu` ([[PURE-40]]). `kern.md` 2 Nr. 2 nennt als Angaben am `defop` außerdem `:where`, das keine Zusage ist. Ein anderes Wort an dieser Stelle ist keine Angabe, die [[DEFOP-01]] nennt.

Der Satz verlangt: Ein anderes Wort an dieser Stelle ist keine Zusage, und `check` prüft dafür nichts am Körper. Eine Zusage `:umgebungsfrei` gibt es nicht ([[PURE-42]]). Welchen Befund ein solches Wort bekommt, sagt der Satz nicht. Es ist eine Angabe, die kern 2 Nr. 2 nicht nennt, und damit E-FORM-03 ([[DEFOP-21]], [[ADR-0068]]):

```fuga finding=E-FORM-03@1
(defop doppelt [(x Int)] -> Int :umgebungsfrei (* x 2))
(doppelt 3)
```
