---
type: chapter
title: "Bilder über NDI"
status: draft
date: 2026-12-30
needs:
  - "[[68-lag]]"
  - "[[87-files]]"
---
# Bilder über NDI

NDI® ist eine Marke von Vizrt NDI AB (<https://ndi.video>). Es schickt Bilder über das Netzwerk von einem Programm zum anderen: Die Regie gibt der Show das Bild ihrer Kamera, und die Show gibt der Regie ihr eigenes. Das Kapitel bringt die Regeln des Pakets „NDI“ ([[ADR-0204]]). Hier geht das Bild der Regie auf den Beamer und als „Fugator Programm“ zurück ins Netzwerk:

```fuga clean value=(),() size=1x1
(NdiIn  regie :device "Kamera 2" :size [1 1])
(NdiOut sende :name "Fugator Programm")
(output main  (port regie image))
(output sende (port regie image))
;; @ 1 regie image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))
```

Beide sind Geräte; ihre Angaben stehen in der Tabelle in [[86-devices]], und was dort für jedes Gerät gilt, gilt auch hier. Ton über NDI bringt das Paket nicht.

## Hinein

Eine Quelle nennt NDI mit ihrem Rechner und ihrem Namen, etwa `REGIE (Kamera 2)`.

![[NDI-01]]

![[NDI-02]]

![[NDI-03]]

![[NDI-04]]

![[NDI-05]]

![[NDI-06]]

![[NDI-07]]

![[NDI-08]]

## Hinaus

Was ein `NdiOut` für einen Punkt schickt, zeigt `as_sent` ([[NDI-13]]): Rot, Grün, Blau und wie viel er verdeckt, je 0 bis 255.

![[NDI-09]]

![[NDI-10]]

![[NDI-11]]

![[NDI-12]]

![[NDI-13]]

![[NDI-14]]

![[NDI-15]]

![[NDI-16]]

![[NDI-18]]

![[NDI-19]]

![[NDI-20]]
