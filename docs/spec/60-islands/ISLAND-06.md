---
type: rule
id: ISLAND-06
title: "Reihenfolge nach der Sendezeit"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-06 Reihenfolge nach der Sendezeit

> Nachrichten derselben Island liest ein Tick in der Reihenfolge ihrer Sendezeit.

Entschieden durch [[ADR-0056]] (Z3), so wie der Satz bis dahin als Auslegung stand: Er folgt aus F2 und F3, weil die Sendezeiten einer Island mit ihren Ticks steigen ([[ISLAND-02]], [[ISLAND-24]]). E15 setzt für eine Island, die sendet, eine Ordnung nach der Zeit voraus: `:latest` liest den "letzten Wert vor dem eigenen Tick", `:all` gibt "Events mit Sendezeit". v0.2 ordnete die Nachrichten anderer Islands "nach Island-ID des Senders und Sendereihenfolge" (nicht entschieden); für eine einzige Island ist das dieselbe Ordnung, solange die Sendezeiten verschieden sind. Wie ein Tick zwei Nachrichten liest, die ein Tick mit derselben Sendezeit gesendet hat, und Nachrichten von mehr als einer Island, sagt [[ISLAND-08]] ([[ADR-0041]]): die eines Ticks in der Folge des Sendens, die mehrerer Islands nach der Island des Senders. Nach ihrem Namen ([[ISLAND-25]]), so beantwortet [[ADR-0056]] die Frage [[NR-46]]. Der Code unten trägt alle drei Regeln.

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
def tick_order(message):
    """The position of a message in the tick order: by the name of the sending island (ISLAND-25), the messages of
    one island by send time, and those of one tick in the order in which it sent them (ISLAND-08)."""
    return (message.sender, message.sent, message.n)


def in_order(messages):
    """What a tick reads, in the order in which it reads it: by their positions in the tick order."""
    return tuple(sorted(messages, key=tick_order))
```
