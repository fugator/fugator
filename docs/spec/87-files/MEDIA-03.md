---
type: rule
id: MEDIA-03
title: "Die Kurve eines Films"
status: proposed
decisions:
  - "[[ADR-0165]]"
implementation: "`linear` in [[FILE-38]]"
---
# MEDIA-03 Die Kurve eines Films

> Die Farben eines Films in BT.709 oder BT.601 rechnet der Host mit der Kurve von sRGB um.

Satz 3 von [[ADR-0165]]. Ein Film, unverändert ausgegeben, sieht damit aus wie in den üblichen Programmen zum Abspielen, und ein Standbild daraus ist genauso hell. Ein mittleres Grau, im Film 128 von 255, ist in `Color` 0.216 und nicht 0.262, wie es die Kurve der Kamera rückwärts gäbe, oder 0.191 wie auf einem Bildschirm im Studio (BT.1886):

```pycon
>>> round(linear(128), 3)
0.216
```

Nur die Kurve ist die von sRGB. Welche Farbe Rot, Grün und Blau sind und wie der Film sie in Helligkeit und Farbe zerlegt, sagt weiter der Film.
