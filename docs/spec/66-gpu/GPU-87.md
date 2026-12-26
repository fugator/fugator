---
type: rule
id: GPU-87
title: "Wie oft die Engine eine verlorene GPU neu öffnet"
status: proposed
decisions:
  - "[[ADR-0150]]"
---
# GPU-87 Wie oft die Engine eine verlorene GPU neu öffnet

> Geht die GPU verloren, öffnet die Engine sie sofort neu; hielten die letzten beiden Versuche keine Minute, versucht sie es in `:installation` erst nach fünf Minuten wieder, sonst erst auf Befehl.

Satz N16 ([[ADR-0150]]), Karte zu Issue #534. Dass die Engine sie von selbst neu öffnet, aber in kurzer Zeit nur wenige Male, ist seit dem 02.12.2026 entschieden (`ne-abschluss.md` 6.4 L3); offen waren die Zahlen. In einer Minute sind es so höchstens zwei Versuche und mit dem ersten Verlust drei Resets des Treibers. Windows beendet in der Vorgabe das ganze System, wenn es in einer Minute mehr als fünf sind. Ein Neustart des Hosts zählt als Versuch mit, wie es dort steht. Was der Ausgang inzwischen zeigt, steht in 6.3 und 6.4.

Die erste Zahl sagt, wie viele Sekunden die GPU bis zum ersten Verlust lief, die anderen, wie lange jeder Versuch hielt; das Ergebnis, wie lange die Engine jedes Mal wartet. Zwei Versuche folgen sofort, dann alle fünf Minuten einer. Der fünfte hält eine Viertelstunde, und danach geht es wieder sofort:

```pycon
>>> closed_for([3600, 5, 0, 0, 0, 900, 30, 30], ':installation')
[0, 0, 300, 300, 300, 0, 0, 300]
```

In den anderen Modi wartet sie auf einen Menschen; `None` heißt: bis jemand es befiehlt.

```pycon
>>> [closed_for([3600, 5, 0, 900, 30], mode) for mode in (':develop', ':rehearsal', ':show')]
[[0, 0, None, 0, 0], [0, 0, None, 0, 0], [0, 0, None, 0, 0]]
```

Es zählt jeder der beiden letzten Versuche: Hielt einer davon eine Minute, folgt der nächste sofort. Wie lange die GPU vor dem ersten Verlust lief, zählt nicht:

```pycon
>>> closed_for([0, 59, 60, 59, 59], ':show')
[0, 0, 0, 0, None]
```

## Modell

```python
def closed_for(lasted, mode):
    """How many seconds the engine waits before it opens the GPU again, for each time it was lost; None: until someone
    asks for it. lasted: how many seconds the GPU ran before the first loss, then after each opening."""
    waits = 300 if mode == ':installation' else None
    return [waits if k >= 2 and max(lasted[k - 1:k + 1]) < 60 else 0 for k in range(len(lasted))]
```
