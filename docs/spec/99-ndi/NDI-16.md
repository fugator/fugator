---
type: rule
id: NDI-16
title: "Vor dem ersten Bild geht nichts zu sehen hinaus"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`coverage` in [[NDI-13]]"
---
# NDI-16 Vor dem ersten Bild geht nichts zu sehen hinaus

> Vor dem ersten Bild schickt ein `NdiOut` ein ganz durchsichtiges.

Satz N16 zu F2 ([[ADR-0204]]), eine Ausnahme von [[DEVICE-69]]. Die Regie sieht ihre Kamera, bis die Show etwas zeigt:

```pycon
>>> islands = run_until("""(NdiOut sende)
... (when (> (seconds now) 0.0) (output sende (generate (pixels 1 1) (fn [p] 1.0))))""", 3)
>>> [leaves(islands, 'sende', i) if i == 0 else str(leaves(islands, 'sende', i)) for i in (0, 1)], as_sent(None)
([None, '1x1[1.0]'], (0, 0, 0, 0))
```
