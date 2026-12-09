---
type: rule
id: ISLAND-07
title: "Abgang am Ende des Ticks"
status: interpretation
source: "N1 (nd-abschluss.md Block 1, entschieden): die Schrittfunktion ergibt \"neuer Zustand und Wirkungen\", die Runtime \"führt Wirkungen aus\"; dazu NE 6.6 Punkt 4 (\"nichts wird gesendet\") und NE 8.2 Punkt 2 (\"als Nummer des sendenden Ticks\"), beide entschieden. Den Satz selbst sagt keine Entscheidung."
---
# ISLAND-07 Abgang am Ende des Ticks

> Was ein Tick sendet, geht ab, wenn er fertig ist.

Eine Auslegung, nahe an entschiedenem Text. N1 (`brainstorming/nd-abschluss.md` Block 1, entschieden am 01.12.2026) macht jede Island zu einer reinen Schrittfunktion: "aus Zustand, Eingängen des Ticks und Werten werden neuer Zustand und Wirkungen". Die Wirkungen sind also, was ein Tick ergibt, und ausgeführt werden sie nicht von ihm: "Die Runtime hält den Zustand, führt Wirkungen aus und schaltet um." So liest auch NE den Vertrag (`brainstorming/ne-abschluss.md` 5.2): "Wirkungen sind Daten, die die Schrittfunktion zurückgibt, und werden erst nach dem Tick ausgeführt." Ein `send` geht demnach nicht ab, solange sein Tick rechnet. Offen lässt N1, ob die Runtime die Nachrichten eines Ticks ausführt, sobald er fertig ist, oder erst später, und ob alle zugleich; das legt dieser Satz fest.

Es kommt darauf an, weil Islands parallel rechnen ([[ISLAND-04]]): Welcher Tick des Empfängers eine Nachricht liest, hängt davon ab, wie viele seiner Ticks schon als gerechnet gelten, wenn sie abgeht ([[ISLAND-03]], [[ISLAND-05]]). Für das Ende des Ticks, und für alle seine Nachrichten zugleich, sprechen außerdem diese Stellen in `brainstorming/ne-abschluss.md`:

- NE 6.6 Punkt 4 (entschieden am 02.12.2026): Streicht der Host einen Tick, der hängt, gilt "keine Zelle ändert sich, nichts wird gesendet, die Eingänge bleiben". Ginge eine Nachricht ab, während ihr Tick noch rechnet, wäre sie dann schon fort. Im selben Abschnitt steht unter "Vorgaben an andere Gruppen" für den Blueprint: "Eingänge erst mit dem Tick verbrauchen, Wirkungen und GPU-Arbeit erst danach hinausgeben".
- NE 8.2 Punkt 2 (entschieden am 03.12.2026): Für eine nicht exakte Island schreibt das Journal "die Zustellung von anderen Islands, als Nummer des sendenden Ticks". Eine Nummer je Tick genügt, wenn alle Nachrichten eines Ticks zusammen abgehen; gingen sie einzeln ab, müsste das Journal auch festhalten, welche davon schon fort waren. Die Prüfung V4, aus der dieser Punkt kommt, begründet ihn so: "Was eine nicht exakte Island von einer anderen Island sieht, hängt in Echtzeit daran, welcher Thread zuerst fertig war."

Eine andere Lesart könnte sich auf K4 stützen ([[ADR-0003]]; in kern 2 Nr. 12: "Wirkungen geschehen in Textreihenfolge"): Ein `send` ginge ab, sobald der Tick an ihm ankommt, und zwei Nachrichten eines Ticks könnten verschiedene Ticks des Empfängers erreichen. Sie widerspricht N1, nach dem der Tick seine Wirkungen ergibt und die Runtime sie ausführt. K4 sagt dann die Reihenfolge der Wirkungen, die ein Tick ergibt, nicht den Augenblick, in dem eine Nachricht die Island verlässt.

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
