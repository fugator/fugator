---
type: rule
id: TICK-02
title: "Zellen wechseln am Ende"
status: proposed
source: "kern 4.1 Nr. 8, Nachtrag NE Schritt 1"
implementation: "in `tick` (TICK-01): Was ein Tick schreibt, liegt in `fresh` und kommt erst am Ende zu den Zellen"
---
# TICK-02 Zellen wechseln am Ende

> Eine Zelle behält ihren Wert, bis ihr neuer feststeht; auch `prev` mit nur einem Leser hält ihn bis zum Ende des Ticks.

Im Beispiel hat `n` im ersten Tick schon den Wert 1, und der Leser im Körper sieht trotzdem noch den Startwert.

```fuga clean value=0,1,2
(let [n (+ (prev n 0) 1)]
  (prev n 0))
```
