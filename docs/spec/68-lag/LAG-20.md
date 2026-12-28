---
type: rule
id: LAG-20
title: "Wenn der Rechner schläft"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-20 Wenn der Rechner schläft

> Schläft der Rechner, steht die Show-Zeit.

Satz Z7 ([[ADR-0181]]). Wer den Laptop in der Probe zuklappt und nach dem Essen wieder öffnet, findet die Show dort, wo sie war, wie nach einem Neustart mit `:resume` (E6: „Die Show-Zeit läuft weiter, wo sie stand.“). Anders als bei einem Hänger läuft dabei auch keine Musik weiter, und niemand erwartet, dass die Show ohne den Rechner weitergegangen ist.

Zwei Stunden nach dem Start, eine davon zugeklappt, steht die Show bei einer Stunde; klappt sie gerade zu, bleibt sie, wo sie ist:

```pycon
>>> [show_time(t, [(1800, 5400)]) for t in (900, 1800, 3600, 5400, 7200)]
[900, 1800, 1800, 1800, 3600]
```

## Modell

Welche Uhr das leistet, wählt der Host; Betriebssysteme haben solche, die im Schlaf stehen, und solche, die weitergehen.

```python
def show_time(since, slept):
    """The show time so many seconds after the start; slept: from when to when the computer slept, in the same seconds."""
    return since - sum(max(0, min(since, wakes) - sleeps) for sleeps, wakes in slept)
```
