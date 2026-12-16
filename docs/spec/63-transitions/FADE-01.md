---
type: rule
id: FADE-01
title: "Wem ein Übergang gehört"
status: decided
source: "kern 8 Nr. 1 (W9 Regel 1)"
decisions:
  - "[[ADR-0070]]"
implementation: "folgt aus den Regeln dieses Kapitels: Das Modell blendet nur, wo ein Programm `xfade` schreibt ([[63-transitions]])"
---
# FADE-01 Wem ein Übergang gehört

> Ein Übergang gehört dem, der ihn auslöst.

Der erste Satz von kern 8 Nr. 1, wörtlich ([[ADR-0070]], Z1.1); W9 Regel 1 ersetzt damit Leitprinzip 3 von v0.2 („Werte morphen, Struktur crossfadet“). Im Programm löst ein Übergang aus, wer ein `xfade` schreibt ([[FADE-04]]); ohne `xfade` springt ein Wert, der wechselt:

```fuga clean value=1.0,1.0,0.25
(let [t (+ (prev t 0) 1)]
  (if (< t 3) 1.0 0.25))
```
