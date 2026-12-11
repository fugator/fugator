---
type: rule
id: EFFECT-13
title: "Blick und Probelauf führen nichts aus"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung und hält an ihr an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# EFFECT-13 Blick und Probelauf führen nichts aus

> Ein Blick und ein Probelauf führen keine Wirkung aus.

Bestätigt als Z7 ([[ADR-0041]]), aus der vierten Invariante zu N1 (`brainstorming/nd-abschluss.md`): "Ein Probelauf schreibt keinen Zustand des laufenden Programms und führt keine Wirkung aus.", und aus NE 7 Punkt 1 (c) (`brainstorming/ne-abschluss.md`): "Hinsehen verbraucht nichts: keine Events, keine Frames einer Quelle, keine Zufallszahlen; es führt keine Wirkung aus." Der Wert, den ein Beispiel mit `value=` festhält, ist ein solcher Blick (P1 in [[ADR-0041]]).

Wer auf `n` blickt, sieht 1, 2, 3; an `p` geht dadurch nichts zusätzlich hinaus, und ein Probelauf dieses Programms sendet nichts. Das Modell hält heute an `send` an:

```fuga clean open=library
(let [n (+ (prev n 0) 1)]
  (send n -> p)
  n)
```
