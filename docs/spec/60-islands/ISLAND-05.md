---
type: rule
id: ISLAND-05
title: "Gerechnet ab dem Beginn"
status: interpretation
source: "kern 7 Nr. 6 (\"der noch nicht gerechnet ist\"), gelesen mit den \"Eingängen des Ticks\" aus N1 (kern 7 Nummer 12)"
---
# ISLAND-05 Gerechnet ab dem Beginn

> Ein Tick gilt für die Zustellung als gerechnet, sobald er begonnen hat.

Eine Auslegung. [[ISLAND-03]] stellt an den ersten Tick zu, "der noch nicht gerechnet ist"; wann ein Tick als gerechnet gilt, der gerade rechnet, sagt kein Text. Die Frage entsteht erst, weil Islands parallel rechnen ([[ISLAND-04]]). Ein Tick liest die "Eingänge des Ticks" (N1, kern 7 Nummer 12), und [[ZS-10]] ruht darauf, dass sein Argument steht, die Eingänge eingeschlossen. Was kommt, während er rechnet, kann er nicht mehr lesen; es geht an den nächsten Tick. Die andere Lesart, gerechnet sei erst ein fertiger Tick, gäbe einer Nachricht einen Tick, dessen Eingänge schon feststehen.

Im Automaten liest ein Tick bei seinem Beginn, was ihm bis dahin zugestellt ist, und sendet bei seinem Ende. b hat Tick 1 begonnen, als Tick 0 von a endet; die Nachricht geht an b Tick 2:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> sides = (Side(), Side())
>>> for i in (0, 1, 1, 1):
...     sides = take_turn((a, b), sides, i)[1]
>>> sides
(Side(begun=1, busy=True, inbox=()), Side(begun=2, busy=True, inbox=()))
>>> happened, sides = take_turn((a, b), sides, 0)
>>> happened
('a', 0, 'ends', ((2, Message(sender='a', tick=0, n=0, sent=0)),))
>>> for _ in range(2):
...     happened, sides = take_turn((a, b), sides, 1)
...     print(happened)
('b', 1, 'ends', ())
('b', 2, 'begins', (Message(sender='a', tick=0, n=0, sent=0),))
>>> sides
(Side(begun=1, busy=False, inbox=()), Side(begun=3, busy=True, inbox=()))
```

Hat b Tick 1 noch nicht begonnen, als Tick 0 von a endet, liest b Tick 1 die Nachricht:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> sides = (Side(), Side())
>>> for i in (0, 1, 1, 0):
...     sides = take_turn((a, b), sides, i)[1]
>>> sides
(Side(begun=1, busy=False, inbox=()), Side(begun=1, busy=False, inbox=((1, Message(sender='a', tick=0, n=0, sent=0)),)))
>>> take_turn((a, b), sides, 1)
(('b', 1, 'begins', (Message(sender='a', tick=0, n=0, sent=0),)), (Side(begun=1, busy=False, inbox=()), Side(begun=2, busy=True, inbox=())))
```

## Modell

```python
def begin_tick(island, side):
    """The island begins its next tick, which reads what was delivered to it; from now on it counts as computed."""
    k = side.begun
    reading = in_order(tuple(m for j, m in side.inbox if j == k))
    rest = tuple((j, m) for j, m in side.inbox if j != k)
    return (island.name, k, 'begins', reading), Side(k + 1, True, rest)


def end_tick(island, side, receiver, other):
    """The island ends its tick; what the tick sends goes to the first tick of the receiver after the send time
    that has not begun."""
    k = side.begun - 1
    sent = tuple(message(island, k, n) for n in range(island.count(k)))
    delivered = tuple((deliver(receiver.rate, m.sent, other.begun), m) for m in sent)
    return (island.name, k, 'ends', delivered), replace(side, busy=False), replace(other, inbox=other.inbox + delivered)
```
