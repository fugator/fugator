---
type: rule
id: PURE-35
title: "Ein Code je Stelle"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
implementation: "für den Startwert ([[PREV-06]], [[ENTER-09]], [[PREV-09]], [[DEFOP-18]]), den `fn` ([[FN-02]], [[FN-12]], [[FN-13]]), `:pure` ([[PURE-19]]) und Rekursion ([[PURE-27]]) je ein Code, gleich ob eine eigene Zelle, das Bit eines eigenen Zweigs oder ein Aufruf dorthin; eine Wirkung an diesen Stellen meldet es noch nicht und hält an ihr an (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-35 Ein Code je Stelle

> Im Startwert eines `prev`, im Körper eines `defop` mit `:pure`, in Ausdrücken und Delegates von Deklarationen, wo umgebungsfrei verlangt ist, und bei Rekursion hat ein Befund je Stelle einen Code, gleich ob dort Zustand, eine Wirkung oder Gelesenes steht.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „ein Code je Stelle, gleich ob Zustand, Wirkung oder Gelesenes.“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der erste Satz der Empfehlung zu P1 ([[ADR-0042]]), nach „Empfehlung, wie die zweite Probe:“. Eine Stelle ist ein Ort, an dem Reinheit verlangt ist; `kern.md` 9.1 zählt sie auf, und die Liste darunter gibt jeder ihren Code ([[PREV-10]], [[PURE-19]], [[PURE-13]], [[PURE-21]], [[PURE-27]], [[PURE-11]], [[PURE-12]]). Wo der Host eine Deklaration außerhalb eines Ticks auswertet, gilt `E-FREI-01` ([[PURE-58]]).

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
