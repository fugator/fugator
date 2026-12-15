---
type: rule
id: EFFECT-13
title: "Blick und Probelauf führen nichts aus"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "für den Blick kein eigener Code: `run_ticks` ([[TICK-01]]) gibt die Wirkungen eines Ticks als Daten zurück und führt keine aus; ein Beispiel blickt mit `value=` auf den Wert. Für den Probelauf noch keine: Einen Probelauf kennt das Modell nicht (Kasten `dry-run` in [[62-effects]])"
---
# EFFECT-13 Blick und Probelauf führen nichts aus

> Ein Blick und ein Probelauf führen keine Wirkung aus.

Bestätigt als Z7 ([[ADR-0041]]), aus der vierten Invariante zu N1 (`brainstorming/nd-abschluss.md`): "Ein Probelauf schreibt keinen Zustand des laufenden Programms und führt keine Wirkung aus.", und aus NE 7 Punkt 1 (c) (`brainstorming/ne-abschluss.md`): "Hinsehen verbraucht nichts: keine Events, keine Frames einer Quelle, keine Zufallszahlen; es führt keine Wirkung aus." Der Wert, den ein Beispiel mit `value=` festhält, ist ein solcher Blick (P1 in [[ADR-0041]]).

Wer auf `n` blickt, sieht 1, 2, 3; an `p` geht dadurch nichts zusätzlich hinaus, und ein Probelauf dieses Programms sendet nichts. Ein Tick sendet seinen Wert an `p`; `p` ist ein Ausgang von `main` ([[PORT-32]]):

```fuga clean value=1,2,3 effects=1->p,2->p,3->p
(let [n (+ (prev n 0) 1)]
  (send n -> p)
  n)
```

Der Blick auf den Wert und die Wirkungen sind zwei Teile dessen, was der Tick zurückgibt; wer den Wert liest, ändert an den Wirkungen nichts:

```pycon
>>> run_ticks(read('(let [n (+ (prev n 0) 1)]\n  (send n -> p)\n  n)'), 3)
[(1, [('p', 1, 2)]), (2, [('p', 2, 2)]), (3, [('p', 3, 2)])]
```
