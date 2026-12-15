---
type: rule
id: ISLAND-22
title: "Die Island im Sample-Takt"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "die Uhr mit `block` in [[60-islands]] (`clock_of` in [[ISLAND-20]]): Die Ticks eines Blocks beginnen zusammen, und `run_islands` in [[61-ports]] rechnet sie nacheinander, wenn der Block beginnt"
---
# ISLAND-22 Die Island im Sample-Takt

> In einer Island mit `:tick f :block n` ist jedes Sample ein Tick; die n Ticks eines Blocks beginnen zusammen, wenn der Block beginnt, und was ein Tick sendet, geht ab, wenn er fertig ist.

Aus Z8 ([[ADR-0056]]). E13 sagt: "Sample-Takt wird in Blöcken ausgeführt; das Gerät zieht nur die Ausführung. Innerhalb der Island ändert die Blockgröße nichts am Ergebnis; zwischen Islands bestimmt sie, wann Nachrichten ankommen." Dass was ein Tick sendet abgeht, wenn er fertig ist, ist [[ISLAND-07]] je Sample; dass die Ticks eines Blocks zusammen beginnen, ist Lesart. Jede Nachricht trägt die Zeit ihres Samples ([[ISLAND-02]], F2 in [[ADR-0056]]).

Die Island `klang` sendet in jedem Sample dessen Nummer. Block 6 (Samples 1536 bis 1791) beginnt bei 32,0 ms; `main` liest in Tick 2 (33,333 ms) den Wert aus Sample 1599, dem letzten, dessen Zeit davor liegt. Sample 1600 liegt genau bei 33,333 ms und geht an Tick 3 ([[ISLAND-03]]):

```fuga clean value=-1,799,1599
(defisland klang :tick 48000 :block 256 :out [(n Int :init -1)]
  (let [s (+ (prev s -1) 1)]
    (send s -> n)))
(port klang n)
```

Innerhalb der Island ändert die Blockgröße nichts; mit Blöcken von 64 liest `main` dasselbe:

```fuga clean value=-1,799,1599
(defisland klang :tick 48000 :block 64 :out [(n Int :init -1)]
  (let [s (+ (prev s -1) 1)]
    (send s -> n)))
(port klang n)
```
