---
type: rule
id: LETTER-19
title: "Die Höhe einer Zeile"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`line_step` in [[LETTER-20]]: In der Probeschrift (T1, [[LETTER-24]]) ist eine Zeile so hoch wie `:size`, und die nächste steht ebenso weit unter ihr"
---
# LETTER-19 Die Höhe einer Zeile

> Wie hoch eine Zeile ist und wie weit die nächste unter ihr steht, sagt die Schrift.

Satz N19 zu P4 ([[ADR-0161]]). In der Probeschrift ist eine Zeile eine Schriftgröße hoch, und die nächste steht eine tiefer:

```pycon
>>> first_value(r'(extent (layout "a\nb" :size 0.5))')
'(0.5 1.0)'
```
