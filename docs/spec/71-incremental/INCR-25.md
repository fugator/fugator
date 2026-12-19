---
type: rule
id: INCR-25
title: "Fehler bleiben nicht stehen"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 18"
implementation: "keiner: Scheitern und `try` kennt das Modell nicht (Kasten `failure` in [[50-fn]])"
---
# INCR-25 Fehler bleiben nicht stehen

> Fehler bleiben nicht stehen: Worin beim letzten Mal etwas ohne Wert blieb, auch gefangen, das wird beim nächsten Bedarf neu gerechnet.

kern 7 Nr. 18, wörtlich ([[ADR-0085]]). Von Hand, `nf-abschluss.md`, „Durchgespielt“: In `(try (teuer-nativ x) :else ersatz)` scheitert der native Operator an einem Defekt, etwa wenn das GPU-Gerät verloren geht, und ginge danach wieder; `x` ändert sich nicht. Solange etwas darin ohne Wert bleibt, wird bei jedem Bedarf neu gerechnet, und das Ergebnis kehrt von selbst zurück. So kehrt nach einem Defekt von selbst zurück, was wieder geht (`nf-abschluss.md` Punkt 8). Das Modell hält am Operator der Bibliothek an:

```fuga clean open=library
(let [x 1]
  (teuer-nativ x))
```
