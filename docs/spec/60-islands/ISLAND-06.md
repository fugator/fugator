---
type: rule
id: ISLAND-06
title: "Reihenfolge nach der Sendezeit"
status: interpretation
source: "E15 (`:latest` ist der \"letzte Wert vor dem eigenen Tick\", `:all` gibt \"Events mit Sendezeit\"); v0.2, Zustellung zwischen Islands (\"nach Island-ID des Senders und Sendereihenfolge\", nicht entschieden)"
---
# ISLAND-06 Reihenfolge nach der Sendezeit

> Nachrichten derselben Island liest ein Tick in der Reihenfolge ihrer Sendezeit.

Eine Auslegung. E15 setzt für eine Island, die sendet, eine Ordnung nach der Zeit voraus: `:latest` liest den "letzten Wert vor dem eigenen Tick", `:all` gibt "Events mit Sendezeit". v0.2 ordnete die Nachrichten anderer Islands "nach Island-ID des Senders und Sendereihenfolge" (nicht entschieden); für eine einzige Island ist das dieselbe Ordnung, solange die Sendezeiten verschieden sind. Offen bleiben zwei Nachrichten mit derselben Sendezeit und Nachrichten von mehr als einer Island: [[NR-16]].

b rechnet im Takt 50 und hat Tick 0 begonnen, während a im Takt 120 die Ticks 0, 1 und 2 rechnet. Alle drei Nachrichten liegen vor b Tick 1, und b Tick 1 liest sie nach ihrer Sendezeit:

```pycon
>>> a, b = Island('a', 120, (1, 1, 1)), Island('b', 50)
>>> sides = (Side(), Side())
>>> for i in (1, 0, 0, 0, 0, 0, 0, 1):
...     sides = take_turn((a, b), sides, i)[1]
>>> take_turn((a, b), sides, 1)[0]
('b', 1, 'begins', (Message(sender='a', tick=0, n=0, sent=0), Message(sender='a', tick=1, n=0, sent=2116800000),
                    Message(sender='a', tick=2, n=0, sent=4233600000)))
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
    """What a tick reads, in the order in which it reads it."""
    if len({m.sender for m in messages}) > 1:
        open_question('NR-16', 'Nachrichten von mehr als einer Island im selben Tick')
    times = [m.sent for m in messages]
    if len(set(times)) < len(times):
        open_question('NR-16', 'zwei Nachrichten mit derselben Sendezeit im selben Tick')
    return tuple(sorted(messages, key=lambda m: m.sent))
```
