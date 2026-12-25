---
type: chapter
title: "Ton links und rechts"
status: draft
date: 2026-12-24
needs:
  - "[[87-files]]"
---
# Ton links und rechts

Wie ein Programm einen Ton zwischen zwei Lautsprecher legt, und das Sample für zwei Lautsprecher, `Stereo`. Die Sätze stehen in [[ADR-0161]]; die Nummer einer Regel `STEREO-n` ist die ihres Satzes Nn dort. Satz N55 steht als [[FILE-20]] bei den anderen Rechnungen mit Ton.

`(pan x p)` legt einen Ton an die Stelle `p`: −1.0 ist ganz links, 0.0 die Mitte, 1.0 ganz rechts, wie x im Bild. In `main` und jeder anderen Island ohne Sample-Takt ist `x` ein `Audio`, eine Reihe von Stimmen ([[86-devices]]); der Wert sagt dann, wohin jede gelegt ist, und der Host rechnet die Samples. In einer Island im Sample-Takt ist `x` ein Sample und das Ergebnis ein `Stereo`. Wie viele Kanäle eine Datei hat, weiß das Modell nicht; was aus einem Kanal oder zweien wird, zeigen Sitzungen.

## Der Ort

![[STEREO-47]]

![[STEREO-48]]

![[STEREO-49]]

![[STEREO-50]]

![[STEREO-51]]

![[STEREO-52]]

![[STEREO-53]]

![[STEREO-54]]

![[STEREO-62]]

## `Stereo`

![[STEREO-56]]

![[STEREO-57]]

![[STEREO-58]]

![[STEREO-59]]

![[STEREO-60]]

![[STEREO-61]]
