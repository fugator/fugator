---
type: rule
id: PLUG-05
title: "Die Farben einer Kamera"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Das Bild einer Kamera rechnet der Host um, bevor das Gerät es liefert"
---
# PLUG-05 Die Farben einer Kamera

> Die Farben einer Kamera rechnet der Host mit der Kurve und den Grundfarben von sRGB in Licht um.

Zu #912, Punkt 4 ([[ADR-0176]]). Eine `Color` ist Licht ([[DEVICE-34]] sagt, dass `image` eine `(Texture Color)` ist). Was eine Kamera schickt, ist mit einer Kurve gespeichert, meist mit der von BT.709 oder BT.601. Für Filme gilt dort die von sRGB, die sich davon kaum unterscheidet ([[MEDIA-03]]); mit derselben Kurve sieht ein Bild gleich aus, ob es live kommt oder aus einem Film derselben Kamera. Welche Farbe Rot, Grün und Blau genau sind, sagt ein Film ([[MEDIA-03]]), eine Kamera ihrem Rechner aber selten; darum gelten auch dafür die von sRGB.

Ein mittleres Grau, das die Kamera als 128 von 255 schickt, ist im Programm darum 0.216 und nicht 0.5:

```pycon
>>> round(((128 / 255 + 0.055) / 1.055) ** 2.4, 3)
0.216
```

```fuga clean value=true
(Camera cam)
(ok? cam)
```
