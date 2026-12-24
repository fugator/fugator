---
type: rule
id: EVERY-09
title: "Events im Körper"
status: decided
source: "korpus/befunde.md E14"
decisions:
  - "[[ADR-0056]]"
diagnostic: E-TAKT-01
implementation: "`events_in_every_when` in [[61-ports]]: ein Leser von Events oder ein Name, der für Events steht, im Körper, in einem Operator, den er aufruft, oder in einer Funktion, deren Namen er liest"
---
# EVERY-09 Events im Körper

> Events direkt im Körper zu lesen ist ein Fehler (außen sammeln, `gather`).

Wortgleich aus E14, wie [[ADR-0056]] es unter Z1 zitiert (kern 7 Nr. 9). Der Code ist `E-TAKT-01`, wie in der Probe; was alles als Lesen im Körper zählt, sagen [[EVERY-10]] und [[EVERY-11]]. Was `gather` ergibt, sagt [[STATE-33]] ([[ADR-0113]]).

Das Beispiel aus Z13, mit der Island `ohr` aus den Fällen F30 und F31 der Probe:

```fuga finding=E-TAKT-01@2
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(every-when (< 0.5 (port ohr pegel)) (count (port ohr beat)))
```

Außen gezählt, darf die Zahl hinein:

```fuga clean value=0,0,0
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(let [n (count (port ohr beat))]
  (every-when (< 0.5 (port ohr pegel)) n))
```

Außen mit `gather` gesammelt (der Fall G05 der Probe):

```fuga clean value=0,0,0
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(let [c (< 0.5 (port ohr pegel))
      gesammelt (gather c (port ohr beat))]
  (every-when c (count gesammelt)))
```
