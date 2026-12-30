---
type: rule
id: NDI-06
title: "Die Folge der Quellen"
status: decided
decisions:
  - "[[ADR-0204]]"
---
# NDI-06 Die Folge der Quellen

> Die Quellen von NDI zählen in der Folge ihrer Namen, geordnet wie die Bilder eines Ordners.

Satz N6 zu W5 ([[ADR-0204]]), eine Ausnahme von [[PLUG-04]]. In welcher Folge sich die Sender im Netzwerk melden, ist nach jedem Einschalten anders; `:device 1` meint so an jedem Abend dieselbe Quelle, solange keine dazukommt. Wie die Bilder eines Ordners geordnet sind, sagt [[FILE-33]]: `Kamera 2` vor `Kamera 10`, ohne Rücksicht auf Groß und Klein.

```pycon
>>> in_turn(['REGIE (Kamera 10)', 'regie (Kamera 2)', 'ATEM (Programm)'])
['ATEM (Programm)', 'regie (Kamera 2)', 'REGIE (Kamera 10)']
```

## Modell

```python
def in_turn(names, own=()):
    """The sources of NDI in the order in which they count, without the ones the program sends itself."""
    return sorted((name for name in names if name not in own), key=in_order)
```
