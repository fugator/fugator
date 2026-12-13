---
type: rule
id: ISLAND-06
title: "Reihenfolge nach der Sendezeit"
status: interpretation
source: "E15 (`:latest` ist der \"letzte Wert vor dem eigenen Tick\", `:all` gibt \"Events mit Sendezeit\"); v0.2, Zustellung zwischen Islands (\"nach Island-ID des Senders und Sendereihenfolge\", nicht entschieden)"
---
# ISLAND-06 Reihenfolge nach der Sendezeit

> Nachrichten derselben Island liest ein Tick in der Reihenfolge ihrer Sendezeit.

Eine Auslegung. E15 setzt für eine Island, die sendet, eine Ordnung nach der Zeit voraus: `:latest` liest den "letzten Wert vor dem eigenen Tick", `:all` gibt "Events mit Sendezeit". v0.2 ordnete die Nachrichten anderer Islands "nach Island-ID des Senders und Sendereihenfolge" (nicht entschieden); für eine einzige Island ist das dieselbe Ordnung, solange die Sendezeiten verschieden sind. Wie ein Tick zwei Nachrichten liest, die ein Tick mit derselben Sendezeit gesendet hat, und Nachrichten von mehr als einer Island, sagt [[ISLAND-08]] ([[ADR-0041]]): die eines Ticks in der Folge des Sendens, die mehrerer Islands nach der Island des Senders. Nach welcher festen Kennung, fragt [[NR-46]]. Der Code unten trägt beide Regeln.

b rechnet im Takt 50 und hat Tick 0 begonnen, während a im Takt 120 die Ticks 0, 1 und 2 rechnet. Alle drei Nachrichten liegen vor b Tick 1, und b Tick 1 liest sie nach ihrer Sendezeit:

```pycon
>>> a, b = Island('a', 120, (1, 1, 1)), Island('b', 50)
>>> steps = play((a, b), (1, 0, 0, 0, 0, 0, 0, 1, 1))
>>> steps[-1], [m.sent for m in steps[-1][3]]
(('b', 1, 'begins', (a0, a1, a2)), [0, 2116800000, 4233600000])
```

Die Reihenfolge kommt von der Sendezeit, nicht von der Folge, in der die Nachrichten ankamen:

```pycon
>>> a = Island('a', 120, (1, 1))
>>> m0, m1 = message(a, 0, 0), message(a, 1, 0)
>>> in_order((m1, m0)) == (m0, m1), in_order((m0, m1)) == (m0, m1), in_order((m1,)) == (m1,), in_order(())
(True, True, True, ())
```

## Modell

```python
def in_order(messages):
    """What a tick reads, in the order in which it reads it: by send time, and the messages of one tick
    in the order in which it sent them (ISLAND-08)."""
    if len({m.sender for m in messages}) > 1:
        open_question('NR-46', 'Nachrichten von mehr als einer Island im selben Tick')
    return tuple(sorted(messages, key=lambda m: (m.sent, m.n)))
```
