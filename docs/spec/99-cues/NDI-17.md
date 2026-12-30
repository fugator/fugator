---
type: rule
id: NDI-17
title: "Panic an einem NdiOut"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`goes_out` in [[CUE-49]], `coverage` in [[NDI-13]]"
---
# NDI-17 Panic an einem NdiOut

> Solange Panic an ist, schickt ein `NdiOut` ein ganz durchsichtiges Bild.

Satz N17 zu F2 ([[ADR-0204]]), eine Ausnahme von [[CUE-49]], nach dem jeder Ausgang für Bild Schwarz zeigt. Was die Show schickt, ist damit weg, und die Regie sieht, was sie dahinter hat. Panic ist von `k` = 2 bis `k` = 6 an, und wo kein Bild ist, geht ein durchsichtiges hinaus ([[NDI-16]]):

```pycon
>>> islands = run_until("""(NdiOut sende)
... (output sende (generate (pixels 1 1) (fn [p] 1.0)))
... ;; @ 2 (Panic)
... ;; @ 6 (Panic)""", 5)
>>> [str(goes_out(islands, 'sende', SHOW.time(k))) for k in (0, 2, 4, 6)]
['1x1[1.0]', 'None', 'None', '1x1[1.0]']
```
