---
type: rule
id: PLUG-07
title: "Ein Touch ohne Ausgang"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Auf welchem Bild ein Finger liegt, weiß der Host"
---
# PLUG-07 Ein Touch ohne Ausgang

> Ein Gerät der Art `Touch` ohne `:output` liefert jeden Finger auf einem Bild des Programms, das zu sehen ist.

Zu #912, Punkt 7 ([[ADR-0176]]). [[DEVICE-33]] sagt im Text dahinter, ohne Angabe sei es der erste Ausgang. Zeigt das Fenster gerade einen anderen, kämen dann keine Finger an, und niemand sagte warum. Mit `:output` zählen nur die auf diesem Bild. Wo ein Finger ist, sagt in beiden Fällen [[DEVICE-33]], in der Welt des Bilds, auf dem er liegt.

```fuga clean value=0,1
(use core input)
(Touch tisch)
(count (port tisch held))
;; @ 1 tisch held (list (TouchPoint :id 1 :pos (vec2 0.0 0.5)))
```
