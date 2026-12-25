---
type: rule
id: FILE-38
title: "Farben einer Datei"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-38 Farben einer Datei

> Der Host rechnet die Farben einer Datei in den Raum von `Color` um; nennt sie keinen, sind sie sRGB.

Satz N38 zu P11 ([[ADR-0133]]). Ein Foto, unverändert ausgegeben, sieht damit aus wie in einem Bildprogramm, und ein Film wie in einem Programm zum Abspielen ([[MEDIA-03]]). `linear` rechnet den Kanal einer sRGB-Datei um, 0 bis 255, nach der Kurve der Norm (IEC 61966-2-1):

```pycon
>>> [round(linear(v), 2) for v in (0, 188, 255)]
[0.0, 0.5, 1.0]
>>> linear(10), linear(11)
(0.0030352699104696512, 0.0033465358428657055)
```

Nennt eine Datei einen anderen Farbraum, rechnet der Host mit dessen Kurve und Farben, bei einem Film in BT.709 oder BT.601 aber mit der Kurve von sRGB ([[MEDIA-03]]); das Modell kennt nur sRGB.

## Modell

```python
def linear(value):
    """A channel of a file with sRGB colours, 0 to 255, as the linear number that Color holds."""
    c = value / 255
    return single(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4)
```
