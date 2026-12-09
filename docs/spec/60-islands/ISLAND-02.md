---
type: rule
id: ISLAND-02
title: "Die Sendezeit"
status: interpretation
source: "E15: \"Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens.\" Für das Raster sagt es kein entschiedener Text."
---
# ISLAND-02 Die Sendezeit

> Eine Nachricht aus einer Island auf dem Raster trägt als Sendezeit die Zeit des Ticks, der sie sendet.

Eine Auslegung. Entschieden ist die Sendezeit nur für den Bildtakt (E15, oben in `source`); für das Raster nennt keine Entscheidung sie. Die Zeit des Ticks ist die Show-Zeit, für die er rechnet ([[ISLAND-01]]), und das Nächstliegende. v0.2 kannte daneben eine Sendezeit als Datenfeld (`:at`), "etwa um einen Beat innerhalb des Frames zu platzieren"; das ist nicht entschieden und gehört zur Schreibweise (Kasten `island-syntax`).

Die Sendezeit ist die Zeit des sendenden Ticks, nicht die des nächsten und nicht der Augenblick, in dem der Tick fertig wird:

```pycon
>>> a = Island('a', 165, (1,) * 7)
>>> message(a, 6, 0)
Message(sender='a', tick=6, n=0, sent=9236945454)
>>> [message(a, k, 0).sent for k in range(3)]
[0, 1539490909, 3078981818]
```

Zwei Nachrichten desselben Ticks tragen dieselbe Sendezeit. `n` unterscheidet sie nur und sagt nichts über ihre Reihenfolge ([[NR-16]]):

```pycon
>>> a = Island('a', 120, (2,))
>>> message(a, 0, 0) == message(a, 0, 1), message(a, 0, 0).sent == message(a, 0, 1).sent
(False, True)
```

## Modell

```python
@dataclass(frozen=True)
class Message:
    sender: str            # the island that sends it
    tick: int              # the tick that sends it
    n: int                 # tells the messages of one tick apart; says nothing about their order
    sent: int              # the send time


def message(island, k, n):
    return Message(island.name, k, n, tick_time(island.rate, k))
```
