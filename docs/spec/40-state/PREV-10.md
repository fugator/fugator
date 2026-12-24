---
type: rule
id: PREV-10
title: "Ein Code für den Startwert"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
implementation: "keine eigene: Eigenen Zustand im Startwert meldet [[PREV-06]], einen Operator mit Zustand [[PREV-09]]; eine Wirkung im Startwert meldet das Modell noch nicht und hält an ihr an (Kasten `effect-purity` in [[62-effects]])"
---
# PREV-10 Ein Code für den Startwert

> Was im Startwert eines `prev` nicht rein ist, ist `E-REIN-05`, auch ein Operator mit Zustand und eine Wirkung.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Startwert eines `prev`: E-REIN-05, auch für einen Operator mit Zustand und für eine Wirkung (Probe F55, F71, F72).“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der erste Punkt der Liste zu P1 ([[ADR-0042]]): ein Code je Stelle, für den Startwert E-REIN-05, gleich ob dort eigener Zustand entsteht ([[PREV-06]]), ein Operator mit Zustand aufgerufen wird ([[PREV-09]]) oder eine Wirkung steht. Rein heißt ohne Zustand und ohne Wirkung ([[PURE-05]]); welche Formen Wirkungen sind, sagt [[PURE-06]]. F55, F71 und F72 sind Fälle der Probe unter `probe/v2/neu/fehler/`.

Wie in F72 ist der Lauf-Zustand eines `every-when` eigener Zustand ([[EVERY-03]]), und das meldet das Modell schon:

```fuga finding=E-REIN-05@1
(let [a (prev a (every-when true 1))]
  a)
```

F71 ohne seine Kopfzeilen: Der Satz verlangt E-REIN-05 am `send` in Zeile 3. Das Modell prüft nicht, ob an einer Stelle eine Wirkung stehen darf, und hält am `send` an (Kasten `effect-purity` in [[62-effects]]):

```fuga open=effect-purity size=2x1
(defisland welt :tick 60
  :out [(zahl Float :init 0.0) (start (Events Float))]
  (let [a (prev a (do (send 1.0 -> start) 0.0))]
    (send (+ a 1.0) -> zahl)))

(output main (fill (rel 1.0) (port welt zahl)))
```

Über einen Aufruf gilt derselbe Code ([[PURE-08]]); mit `warne` aus [[FN-14]] verlangt der Satz E-REIN-05 am Aufruf in Zeile 2:

```fuga open=library
(defop warne [(text String)] -> Unit (emit (Warn text)))
(let [a (prev a (do (warne "neu") 0))]
  a)
```
