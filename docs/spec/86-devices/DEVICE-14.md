---
type: rule
id: DEVICE-14
title: "Ein Knopf nimmt jede Nachricht"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`taken` in [[DEVICE-04]]"
---
# DEVICE-14 Ein Knopf nimmt jede Nachricht

> An einen Eintrag vom Typ `(Events Unit)` und an einen Fall ohne Felder passt jede Nachricht, gleich welche Argumente sie hat.

Satz N14 zu F9 ([[ADR-0124]]). Was der Sender mitschickt, zählt nicht:

```pycon
>>> trees = read('(defenum Befehl (Go))\n(OscIn pult :port 8000 :out [(op (Events Befehl) :at "/pult") (go (Events Unit))])')
>>> [[str(v) for name, v in delivered(trees, '/pult/Go', args)] for args in ([], [1], ['jetzt'], [0, 0])]
[['(Go)'], ['(Go)'], ['(Go)'], ['(Go)']]
>>> [len(delivered(trees, '/go', args)) for args in ([], [1], ['jetzt'], [0, 0])]
[1, 1, 1, 1]
```
