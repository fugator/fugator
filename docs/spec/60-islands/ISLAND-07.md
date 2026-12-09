---
type: rule
id: ISLAND-07
title: "Abgang am Ende des Ticks"
status: interpretation
source: "NE 6.6 Punkt 4 (ein gestrichener Tick: \"nichts wird gesendet\") und NE 8.2 Punkt 2 (die Zustellung im Journal \"als Nummer des sendenden Ticks\"), beide entschieden; den Satz selbst sagt keine Entscheidung"
---
# ISLAND-07 Abgang am Ende des Ticks

> Was ein Tick sendet, geht ab, wenn er fertig ist.

Eine Auslegung. Wann eine Nachricht die Island verlässt, die sie sendet, sagt kein entschiedener Text. Es kommt darauf an, weil Islands parallel rechnen ([[ISLAND-04]]): Welcher Tick des Empfängers eine Nachricht liest, hängt davon ab, wie viele seiner Ticks schon als gerechnet gelten, wenn sie abgeht ([[ISLAND-03]], [[ISLAND-05]]). Für das Ende des Ticks, und für alle seine Nachrichten zugleich, sprechen diese Stellen in `brainstorming/ne-abschluss.md`; keine sagt es als Satz:

- NE 6.6 Punkt 4 (entschieden am 02.12.2026): Streicht der Host einen Tick, der hängt, gilt "keine Zelle ändert sich, nichts wird gesendet, die Eingänge bleiben". Ginge eine Nachricht ab, während ihr Tick noch rechnet, wäre sie dann schon fort. Im selben Abschnitt steht unter "Vorgaben an andere Gruppen" für den Blueprint: "Eingänge erst mit dem Tick verbrauchen, Wirkungen und GPU-Arbeit erst danach hinausgeben".
- NE 8.2 Punkt 2 (entschieden am 03.12.2026): Für eine nicht exakte Island schreibt das Journal "die Zustellung von anderen Islands, als Nummer des sendenden Ticks". Eine Nummer je Tick genügt, wenn alle Nachrichten eines Ticks zusammen abgehen; gingen sie einzeln ab, müsste das Journal auch festhalten, welche davon schon fort waren. Die Prüfung V4, aus der dieser Punkt kommt, begründet ihn so: "Was eine nicht exakte Island von einer anderen Island sieht, hängt in Echtzeit daran, welcher Thread zuerst fertig war."

Die andere Lesart stützt sich auf K4 (`brainstorming/kern.md` 10.2, entschieden am 01.12.2026), in kern 2 Nr. 12: "Wirkungen geschehen in Textreihenfolge". Man kann darin lesen, dass ein `send` abgeht, sobald der Tick ihn ausführt; dann könnten zwei Nachrichten eines Ticks verschiedene Ticks des Empfängers erreichen. Diese Auslegung liest den Satz als die Reihenfolge der Wirkungen innerhalb des Ticks, nicht als den Augenblick, in dem eine Nachricht die Island verlässt.

Solange ein Tick rechnet, ist nichts fort, was er sendet. b beginnt und beendet zwei Ticks, während a Tick 0 rechnet; b Tick 1 liegt nach der Sendezeit und liest trotzdem nichts. Die Nachricht geht erst ab, wenn a Tick 0 fertig ist, und dann an b Tick 2:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> play((a, b), (0, 1, 1, 1, 1, 0))
[('a', 0, 'begins', ()),
 ('b', 0, 'begins', ()),
 ('b', 0, 'ends', ()),
 ('b', 1, 'begins', ()),
 ('b', 1, 'ends', ()),
 ('a', 0, 'ends', ((2, a0),))]
```

Alle Nachrichten eines Ticks gehen zugleich ab und erreichen denselben Tick des Empfängers. Welcher es ist, hängt davon ab, wie viele Schritte b tut, während a Tick 0 rechnet (`n` in der ersten Spalte):

```pycon
>>> a, b = Island('a', 120, (2,)), Island('b', 120)
>>> for n in range(5):
...     print(n, play((a, b), (0,) + (1,) * n + (0,))[-1])
0 ('a', 0, 'ends', ((1, a0), (1, a0.1)))
1 ('a', 0, 'ends', ((1, a0), (1, a0.1)))
2 ('a', 0, 'ends', ((1, a0), (1, a0.1)))
3 ('a', 0, 'ends', ((2, a0), (2, a0.1)))
4 ('a', 0, 'ends', ((2, a0), (2, a0.1)))
```

Fertig sein muss der Tick, der sendet, nicht die Island. Rechnet a schon Tick 1, liest b Tick 1 die Nachricht von a Tick 0:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> play((a, b), (0, 0, 0, 1, 1, 1))
[('a', 0, 'begins', ()),
 ('a', 0, 'ends', ((1, a0),)),
 ('a', 1, 'begins', ()),
 ('b', 0, 'begins', ()),
 ('b', 0, 'ends', ()),
 ('b', 1, 'begins', (a0,))]
```

Welcher Tick des Empfängers die Nachrichten eines Ticks liest, hängt also davon ab, wie die Schritte der beiden Islands ineinandergreifen; darum steht er im Journal (kern 7 Nr. 6, NE 8.2 Punkt 2; Kasten `journal`).

## Modell

```python
def end_tick(island, side, receiver, other):
    """The island ends its tick, and everything the tick sends leaves now: each message goes to the first tick
    of the receiver after its send time that does not count as computed yet."""
    k = side.begun - 1
    sent = tuple(message(island, k, n) for n in range(island.count(k)))
    delivered = tuple((deliver(receiver.rate, m.sent, computed(other)), m) for m in sent)
    return (island.name, k, 'ends', delivered), replace(side, busy=False), replace(other, inbox=other.inbox + delivered)
```
