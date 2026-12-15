---
type: rule
id: ISLAND-05
title: "Gerechnet ab dem Beginn"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-05 Gerechnet ab dem Beginn

> Ein Tick gilt für die Zustellung als gerechnet, sobald er begonnen hat.

Entschieden durch [[ADR-0056]] (Z2), so wie der Satz bis dahin als Auslegung stand. [[ISLAND-03]] stellt an den ersten Tick zu, "der noch nicht gerechnet ist"; wann ein Tick als gerechnet gilt, der gerade rechnet, sagt kein Text. Die Frage entsteht erst, weil Islands parallel rechnen ([[ISLAND-04]]). Ein Tick liest die "Eingänge des Ticks" (N1, kern 7 Nummer 12), und [[ZS-10]] ruht darauf, dass sein Argument steht, die Eingänge eingeschlossen. Was kommt, während er rechnet, kann er nicht mehr lesen; es geht an den nächsten Tick. Die andere Lesart, gerechnet sei erst ein fertiger Tick, gäbe einer Nachricht einen Tick, dessen Eingänge schon feststehen.

Die Voraussetzung, von der der Satz ausgeht, steht im Vorschlag zu NF Schritt 3, zweiter Teil (`brainstorming/nf-abschluss.md` Abschnitt 6, Punkt 2; vorgelegt am 03.12.2026, nicht entschieden), unter dem, was dort "aus Regeln, die schon gelten" folgt: "Während ein Tick läuft, stehen seine Eingänge fest." Die beiden anderen Lesarten widersprechen entschiedenem Text (Z2): "fertig" verlöre eine Nachricht, die ankommt, während ein Tick rechnet, der seine Eingänge schon gelesen hat (NE 6.6 Punkt 3: "Kein Eingang geht dabei verloren"); "warten" hielte den Empfänger auf (Punkt 10: "Eine Island hält keine andere auf.").

Gerechnet sind von einer Island so viele Ticks, wie begonnen haben, gleich ob der letzte davon noch rechnet:

```pycon
>>> computed(Side(begun=2, busy=True)), computed(Side(begun=2, busy=False)), computed(Side())
(2, 2, 0)
```

Im Automaten liest ein Tick bei seinem Beginn, was ihm bis dahin zugestellt ist; was er sendet, geht bei seinem Ende ab ([[ISLAND-07]]). b hat Tick 1 begonnen, als Tick 0 von a endet. b Tick 1 hat beim Beginn nichts gelesen, und die Nachricht geht an b Tick 2:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> play((a, b), (0, 1, 1, 1, 0, 1, 1))
[('a', 0, 'begins', ()),
 ('b', 0, 'begins', ()),
 ('b', 0, 'ends', ()),
 ('b', 1, 'begins', ()),
 ('a', 0, 'ends', ((2, a0),)),
 ('b', 1, 'ends', ()),
 ('b', 2, 'begins', (a0,))]
```

Hat b Tick 1 noch nicht begonnen, als Tick 0 von a endet, liest b Tick 1 die Nachricht:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> play((a, b), (0, 1, 1, 0, 1))
[('a', 0, 'begins', ()),
 ('b', 0, 'begins', ()),
 ('b', 0, 'ends', ()),
 ('a', 0, 'ends', ((1, a0),)),
 ('b', 1, 'begins', (a0,))]
```

## Modell

```python
def computed(side):
    """How many ticks of the island count as computed for delivery: every tick that has begun."""
    return side.begun


def begin_tick(island, side):
    """The island begins its next tick, which reads what was delivered to it; from now on it counts as computed."""
    k = side.begun
    reading = in_order(tuple(m for j, m in side.inbox if j == k))
    rest = tuple((j, m) for j, m in side.inbox if j != k)
    return (island.name, k, 'begins', reading), Side(k + 1, True, rest)
```
