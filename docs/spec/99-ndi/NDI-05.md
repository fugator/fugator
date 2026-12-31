---
type: rule
id: NDI-05
title: "Was die Show selbst schickt"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`source_meant` in [[NDI-04]]"
---
# NDI-05 Was die Show selbst schickt

> Was das Programm selbst schickt, zählt für seine `NdiIn` nicht zu den Quellen.

Satz N5 zu P2 ([[ADR-0204]]). Sonst nähme `(NdiIn regie :device "Kamera")` womöglich das eigene Bild, wenn der Rechner `KAMERA-PC` heißt, und ohne `:device` oder mit einer Nummer hinge es davon ab, wie der eigene Rechner heißt. Wer sein letztes Bild noch einmal will, liest es mit `prev`.

```pycon
>>> own = [seen_as(d, 'KAMERA-PC') for d in read('(NdiOut sende) (NdiOut titel :name "Titel")')]
>>> netz = [*own, 'REGIE (Kamera 2)']
>>> [source_meant(read(f'(NdiIn a{d})')[0], netz, own) for d in ('', ' :device 0', ' :device "Kamera"', ' :device "KAMERA"')]
[['REGIE (Kamera 2)'], ['REGIE (Kamera 2)'], ['REGIE (Kamera 2)'], []]
```

Auch ihr ganzer Name hilft nicht, das Gerät ist dann nicht da:

```pycon
>>> source_meant(read('(NdiIn a :device "KAMERA-PC (Titel)")')[0], ['KAMERA-PC (Titel)', 'REGIE (Kamera 2)'], ['KAMERA-PC (Titel)'])
[]
```
