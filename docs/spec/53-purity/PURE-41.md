---
type: rule
id: PURE-41
title: "Es bleibt bei zwei Zusagen"
status: proposed
source: "kern 3 Nr. 2 (Nachtrag vom 03.12.2026, NF Schritt 2)"
implementation: "kein eigener Code: Als Zusage kennt der Prüfer nur `:pure` ([[PURE-16]]); an jedem anderen Wort zwischen Ergebnistyp und Körper hält er an (Kasten `options` in [[52-defop]])"
---
# PURE-41 Es bleibt bei zwei Zusagen

> Es bleibt bei diesen zwei Zusagen.

Der Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 2 (NF Schritt 2); „diese zwei“ sind `:pure` und `:gpu` ([[PURE-40]]). `kern.md` 2 Nr. 2 nennt als Angaben am `defop` außerdem `:where`, das keine Zusage ist. Ein anderes Wort an dieser Stelle ist keine Angabe, die [[DEFOP-01]] nennt.

Der Satz verlangt: Ein anderes Wort an dieser Stelle ist keine Zusage, und `check` prüft dafür nichts am Körper. Eine Zusage `:umgebungsfrei` gibt es nicht ([[PURE-42]]). Welchen Befund ein solches Wort bekommt, sagt der Satz nicht. Ist es eine Angabe, ist der `defop` nicht so geschrieben, wie sein Kapitel es nennt, und [[FORM-01]] gibt E-FORM-03. Ein Keyword kann aber auch ein Wert sein (`kern.md` 10.2 Nr. 2) und den Körper beginnen. Das Modell hält an jedem Wort an, das es an dieser Stelle nicht kennt:

```fuga open=options
(defop doppelt [(x Int)] -> Int :umgebungsfrei (* x 2))
(doppelt 3)
```
