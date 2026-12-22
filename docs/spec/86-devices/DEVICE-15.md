---
type: rule
id: DEVICE-15
title: "Die 0 eines Knopfs ist kein Event"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-15 Die 0 eines Knopfs ist kein Event

> An einem Eintrag vom Typ `(Events Unit)` und an einem Fall ohne Felder ist eine Nachricht, deren einziges Argument 0, 0.0 oder falsch ist, kein Event.

Satz N15 zu F9 ([[ADR-0124]]). Deine Antwort „Ein Go, die 0 zählt nicht“ auf Karte 9: Ein Taster schickt 1 beim Drücken und 0 beim Loslassen, und ein Druck ist ein Event. Wer die 0 hören will, liest `(go (Events Float) :at "/go")`.

```pycon
>>> trees = read('(defenum Befehl (Go))\n(OscIn pult :port 8000 :out [(op (Events Befehl) :at "/pult") (go (Events Unit)) (zahl (Events Float) :at "/go")])')
>>> [delivered(trees, '/pult/Go', [v]) for v in (0, 0.0, False)]
[[], [], []]
>>> delivered(trees, '/go', [0])
[('zahl', 0.0)]
```

## Modell

```python
def counts(args):
    """Is a message for an event without a value one: not where its only argument is 0, 0.0 or false."""
    return not (len(args) == 1 and type(args[0]) in (bool, int, float) and args[0] == 0)
```
