---
type: rule
id: STEP-50
title: "Ein fertiger Ablauf beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`eval_sequence` und `go` in [[91-sequences]], `kept_by_sequences` in [[STEP-43]]"
---
# STEP-50 Ein fertiger Ablauf beim Swap

> Ein fertiger Ablauf geht nach einem Swap mit dem weiter, was in der neuen Fassung hinter dem Partner seines letzten Schritts kommt; hat dieser keinen oder endet er nicht, ist die Stelle ein Verlust.

