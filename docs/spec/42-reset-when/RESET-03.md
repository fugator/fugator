---
type: rule
id: RESET-03
title: "Der Körper läuft immer"
status: interpretation
source: "gefolgert; kern 4.3 sagt nur, was in einem Tick mit c wahr geschieht. Am nächsten stehen kern 7 Nr. 13 und ne-abschluss.md 5.2b Regel 3; so steht es nirgends"
implementation: "in `eval_reset_when` (RESET-02): Der Körper wird in jedem Fall ausgewertet, und sein Wert ist der Wert der Form"
---
# RESET-03 Der Körper läuft immer

> Ein `reset-when` lässt seinen Körper in jedem Tick laufen, in dem es selbst läuft, auch wenn `c` falsch ist, und hat dessen Wert.

kern 4.3 sagt nur, was in einem Tick mit `c` wahr geschieht. Am nächsten kommen zwei Sätze: "Eine Form braucht ihre Bedingung und nur den Zweig oder Körper, der läuft" (kern 7 Nr. 13, [[IF-02]]) und, für eine fehlende Bedingung, "Fehlt sie, hat die Form in diesem Tick keinen Wert; kein Zweig und kein Körper läuft, und nichts wird zurückgesetzt" (`ne-abschluss.md` 5.2b Regel 3). Beide setzen voraus, dass der Körper sonst läuft. Ausdrücklich steht es nirgends, und kern 1.1 zählt `reset-when` zu den Formen, die bestimmen, ob ein Teil des Programms läuft. Wer das wörtlich nimmt, könnte meinen, der Körper laufe nur, wenn `c` wahr ist.

```fuga clean value=5,5
(reset-when false 5)
```

```fuga clean value=5,5
(reset-when true 5)
```

Solange `c` falsch ist, läuft der Zustand im Körper wie ohne `reset-when`:

```fuga clean value=1,2,3
(reset-when false
  (let [n (+ (prev n 0) 1)]
    n))
```
