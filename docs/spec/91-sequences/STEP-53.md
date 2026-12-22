---
type: rule
id: STEP-53
title: "Namen und Runden beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`kept_by_sequences` in [[STEP-43]]"
---
# STEP-53 Namen und Runden beim Swap

> Einen Namen und die Runden eines `repeat :times` übernimmt ein Swap nur, wenn der laufende Schritt auch in der neuen Fassung hinter der Bindung des Namens und in diesem `repeat` steht; sonst sind sie ein Verlust.
