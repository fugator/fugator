---
type: rule
id: EVERY-10
title: "Events durch Operatoren und Funktionen"
status: decided
source: "kern 7 Nr. 9, Nachtrag vom 03.12.2026"
decisions:
  - "[[ADR-0056]]"
diagnostic: E-TAKT-01
implementation: "`events_in_every_when` in [[61-ports]]: ein Leser von Events oder ein Name, der für Events steht, im Körper, in einem Operator, den er aufruft, oder in einer Funktion, deren Namen er liest"
---
# EVERY-10 Events durch Operatoren und Funktionen

> Der Fehler gilt durch Operatoren hindurch (ein aufgerufener Operator, der Events liest) und für eine Funktion von außen, die Events liest oder einfängt und im Körper aufgerufen wird.

Wortgleich aus kern 7 Nr. 9, Nachtrag vom 03.12.2026, wie [[ADR-0056]] es unter Z1 zitiert. Der Fehler ist der aus [[EVERY-09]], `E-TAKT-01`, an der Stelle des Aufrufs.

Der Fall F30 der Probe, ohne `module`, `use`, `output` und `fill`: `schlaege` liest Events. Die Probe meldet: „Aufruf von 'schlaege' im Koerper eines every-when; 'schlaege' liest Events. Sammle sie aussen mit gather.“

```fuga finding=E-TAKT-01@3
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(defop schlaege [] -> Int (count (port ohr beat)))
(every-when (< 0.5 (port ohr pegel)) (schlaege))
```

Der Fall F31: Die Funktion `zaehle` von außen fängt die Events `beats` ein:

```fuga finding=E-TAKT-01@4
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(let [beats  (port ohr beat)
      zaehle (fn [] (count beats))
      n      (every-when (< 0.5 (port ohr pegel)) (zaehle))]
  n)
```

Ein Operator, der keine Events liest, darf im Körper stehen:

```fuga clean value=1,1,1
(defop eins [] -> Int 1)
(every-when true (eins))
```
