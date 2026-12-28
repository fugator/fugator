---
type: rule
id: LAG-32
title: "Wann `play` es meldet"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-32 Wann `play` es meldet

> Die Meldung kommt, wenn in drei Sekunden nacheinander Ticks ausfallen, dann höchstens einmal in der Minute, solange es anhält, und einmal, wenn eine Minute lang keiner mehr ausfiel.

Satz M2 ([[ADR-0181]]). Ein einzelner Ruckler oder Hänger gibt keine Meldung, er wird gezählt: „einzelne Ticks oder Bilder kommen nicht rechtzeitig | nichts; gezählt“ (6.6 Punkt 2).

Hier fallen in jeder Sekunde so viele Ticks aus, wie die Liste sagt; das Ergebnis nennt die Sekunden, nach denen etwas gemeldet wird, und ob die Island zurückliegt. Zwei Sekunden nacheinander sind noch keine Meldung, drei sind eine:

```pycon
>>> reports([0, 300, 0, 5, 5, 0, 5, 5, 5, 5])
[(8, True)]
```

Dauert es an, kommt sie nach einer Minute wieder; hört es auf, eine Minute nach dem letzten ausgefallenen Tick, und danach nichts mehr:

```pycon
>>> reports([5] * 130 + [0] * 200)
[(2, True), (62, True), (122, True), (189, False)]
```

Fällt zwischendurch ein paar Sekunden lang nichts aus, hält es noch an:

```pycon
>>> reports([5, 5, 5] + [0] * 59 + [5] + [0] * 60)
[(2, True), (62, True), (122, False)]
```

## Modell

```python
def reports(left):
    """When play says something about an island: (second, whether it lags), from the ticks it leaves out in each second."""
    out, said = [], None                                  # the second of the last report while it lasts
    for now, n in enumerate(left):
        if n and (min(left[max(0, now - 2):now + 1]) > 0 and now >= 2 if said is None else now - said >= 60):
            said = now
            out.append((now, True))
        elif said is not None and not any(left[max(0, now - 59):now + 1]):
            said = None
            out.append((now, False))
    return out
```
