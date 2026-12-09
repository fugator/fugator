---
type: rule
id: ISLAND-01
title: "Das Raster"
status: proposed
source: "korpus/befunde.md E13"
---
# ISLAND-01 Das Raster

> Die Formel "Tick k bei ⌊k·254.016.000.000/f⌋" gilt für das Raster.

Eine Sekunde Show-Zeit hat 254.016.000.000 Einheiten, f ist der Takt der Island in Ticks je Sekunde, und Tick 0 liegt bei 0. Die Zahl ist 2¹²·3⁴·5⁶·7², darum geht sie für die üblichen Bild- und Klangraten auf:

```pycon
>>> SECOND == 2**12 * 3**4 * 5**6 * 7**2 == 254016000000
True
>>> [SECOND % f for f in (24, 25, 30, 50, 60, 120, 44100, 48000, 96000, 192000)]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
>>> [tick_time(120, k) for k in range(4)]
[0, 2116800000, 4233600000, 6350400000]
>>> tick_time(120, 120), tick_time(48000, 48000), tick_time(48000, 1)
(254016000000, 254016000000, 5292000)
```

Geht f nicht auf, etwa bei 165, wird abgerundet, und zwar das Produkt, nicht der Abstand: Die Abstände wechseln um eine Einheit, und Tick 165 liegt genau bei einer Sekunde. Wer rundet statt abzurunden, bekommt bei den Ticks 6, 9 und 10 eine Einheit mehr; wer den abgerundeten Abstand k-mal nimmt, verliert bis Tick 165 fünfzehn Einheiten.

```pycon
>>> [tick_time(165, k) for k in (1, 2, 6, 9, 10, 11, 165)]
[1539490909, 3078981818, 9236945454, 13855418181, 15394909090, 16934400000, 254016000000]
>>> tick_time(165, 10) - tick_time(165, 9), tick_time(165, 11) - tick_time(165, 10)
(1539490909, 1539490910)
```

## Modell

```python
SECOND = 254016000000      # units of show time in one second (E13)


def tick_time(rate, k):
    return k * SECOND // rate
```
