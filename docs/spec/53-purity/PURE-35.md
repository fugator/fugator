---
type: rule
id: PURE-35
title: "Ein Code je Stelle"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "für den Startwert schon im Modell: [[PREV-06]] und [[ENTER-09]] melden eine eigene Zelle und das Bit eines eigenen Zweigs mit E-REIN-05; eine Wirkung im Startwert meldet es noch nicht und hält an ihr an (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-35 Ein Code je Stelle

> ein Code je Stelle, gleich ob Zustand, Wirkung oder Gelesenes.

Der erste Satz der Empfehlung zu P1 ([[ADR-0042]]), nach „Empfehlung, wie die zweite Probe:“. Eine Stelle ist ein Ort, an dem Reinheit verlangt ist; `kern.md` 9.1 zählt sie auf, und die Liste darunter gibt jeder ihren Code ([[PREV-10]], [[PURE-19]], [[PURE-13]], [[PURE-21]], [[PURE-27]], [[PURE-11]], [[PURE-12]]). Welcher Code gilt, wo der Host eine Deklaration außerhalb eines Ticks auswertet, fragt [[NR-47]].

Im Startwert ist es E-REIN-05, ob eine eigene Zelle ihn verletzt, das Bit eines eigenen Zweigs oder eine Wirkung. Die ersten beiden meldet das Modell schon:

```fuga finding=E-REIN-05@1
(let [a (prev a (let [b 1] (prev b 0)))]
  a)
```

```fuga finding=E-REIN-05@1
(let [a (prev a (if true (entered?) false))]
  a)
```

Für die Wirkung verlangt der Satz denselben Code in Zeile 1. Eine Wirkung meldet das Modell noch nicht als unrein; es hält an `Warn` an, das es nicht kennt (Kasten `library` in [[20-expressions]]), und am `emit` dort (Kasten `effect-purity` in [[62-effects]]):

```fuga open=library
(let [a (prev a (do (emit (Warn "start")) 0))]
  a)
```

Wo umgebungsfrei verlangt ist, gilt für Gelesenes, Zustand und Wirkung E-FREI-01; die Beispiele stehen in [[PURE-21]].
