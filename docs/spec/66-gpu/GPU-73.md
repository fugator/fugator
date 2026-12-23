---
type: rule
id: GPU-73
title: "Ein Wert auf der GPU, wo einer der CPU erwartet wird"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
---
# GPU-73 Ein Wert auf der GPU, wo einer der CPU erwartet wird

> Steht auf oberster Ebene ein `(GpuValue T)`, wo ein `T` erwartet wird, ist es `E-TYP-09`, außer der Operator wird geliftet oder eine andere Regel nennt den Code.

TODO
