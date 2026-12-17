---
type: rule
id: GPU-25
title: "Die Grenzen gelten im Körper eines defop, der Fehler am Aufruf"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "reported in [[66-gpu]] und bounded_loops in [[GPU-43]]."
---
# GPU-25 Die Grenzen gelten im Körper eines defop, der Fehler am Aufruf

> Läuft ein `defop` in einem GPU-Körper, gelten die Grenzen für Schleifen in einem GPU-Körper für seinen Körper, und der Fehler steht am Aufruf und nennt den Weg.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Läuft ein `defop` in einem GPU-Körper, gelten diese Grenzen für seinen Körper, und der Fehler steht am Aufruf und nennt den Weg.“, aus [[ADR-0058]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Satz N31 zu P11 ([[ADR-0058]]). Mit `:gpu` steht der Fehler an der Definition (W7 Regel 4); „GPU-fähig“ gilt je Ausprägung (kern 9.4). `E-SCHLEIFE-02` steht am Aufruf, die Meldung nennt `zaehle` und `range`; auf der CPU ergibt `(zaehle 3)` 3.0:

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(generate (rel 1.0) (fn [p] (zaehle 3)))
```

```fuga clean value=3.0
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(zaehle 3)
```

Ruft ein `defop` einen anderen, steht der Fehler am Aufruf im GPU-Körper:

```fuga finding=E-SCHLEIFE-02@3 size=2x1
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(defop drei [(x Float)] -> Float (+ x (zaehle 3)))
(generate (rel 1.0) (fn [p] (drei p.uv.x)))
```
