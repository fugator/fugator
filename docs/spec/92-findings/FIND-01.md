---
type: rule
id: FIND-01
title: "Fehler neben einem Halt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "kein eigener Code: `check_text` ([[90-program]]) gibt die Befunde und die Halte nebeneinander, und `run_fuga` in `model/spec.py` erwartet sie so ([[ADR-0110]])"
---
# FIND-01 Fehler neben einem Halt

> Hat ein Programm einen Fehler, ist es falsch, auch wenn der Prüfer an einer anderen Stelle nicht bestimmt ist.

Satz S1a, die Karte zu P1 ([[ADR-0109]]). F01 aus dem Fehlerkorpus: `fill` und `output` kennt das Modell noch nicht ganz und hält daran an (Kästen `library` in [[20-expressions]] und `outputs` in [[62-effects]]). Der Kreis gilt trotzdem:

```fuga finding=E-KAUSAL-01@1 open=outputs size=2x1
(let [a (+ b 1.0)
      b (* a 0.5)]
  (output main (fill (rel 1.0) a)))
```

`punkte` steht hier und unten für einen Operator, den das Modell nicht kennt. Der Fehler in Zeile 1 gilt ([[COLL-65]]):

```fuga finding=E-SAMMLUNG-08@1 open=library
(let [zs (append (range 3) [1])
      xs (punkte 1)
      ys (append xs [1])]
  zs)
```

Ohne Fehler bleibt ein solches Programm „nicht bestimmt“:

```fuga clean open=library
(let [xs (punkte 1)]
  2)
```

Beim Lesen gilt es ebenso: Ein Lesefehler kommt vor allem anderen ([[READ-17]]).
