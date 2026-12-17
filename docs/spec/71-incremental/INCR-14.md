---
type: rule
id: INCR-14
title: "Für Kleines ist nichts zugesagt"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
implementation: "kein eigener Code: Der Bericht schreibt für kleine Rechnungen keine Zeile ([[INCR-18]])"
---
# INCR-14 Für Kleines ist nichts zugesagt

> Für kleine Rechnungen ist nichts zugesagt.

Der erste Satz von kern 7 Nr. 15 nach der Überschrift, wörtlich ([[ADR-0085]]). Ob die Runtime etwas Kleines neu rechnet oder stehen lässt, wählt sie; der Bericht nennt es nicht. Hier ist alles klein, und der Bericht ist leer:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (if (< n 3) (* n 2) 0))')
```
