---
type: rule
id: LAG-07
title: "Was verspätet heißt"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "keiner: Wann ein Schirm sein nächstes Bild zeigt und ein Block zu hören ist, weiß der Host"
---
# LAG-07 Was verspätet heißt

> Verspätet ist ein Bild, wenn bis zum nächsten Bild des Schirms schon ein neueres fertig ist, und ein Klang-Block, wenn er fertig wird, nachdem er zu hören gewesen wäre.

Satz R7 ([[ADR-0181]]). [[EFFECT-10]] sagt, dass die Runtime von einem verspäteten Tick nur Bilder und Klang-Blöcke verwirft, und nicht, was verspätet heißt. Hieße es „später als seine Zeit“, zeigte eine Island unter Überlast gar kein Bild mehr, denn sie ist dann immer spät. So bleibt das Bild und wird nur langsamer, wie 6.6 es an seinem Beispiel sagt („Das Bild wird langsamer, bleibt aber“), und nach einem Hänger blitzen die nachgeholten Bilder nicht auf.
