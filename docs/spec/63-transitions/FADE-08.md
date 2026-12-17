---
type: rule
id: FADE-08
title: "Wer den Payload hält"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]] hält je Fall den letzten Wert; `eval_xfade` in [[63-transitions]] schreibt keine Zelle"
---
# FADE-08 Wer den Payload hält

> Den Payload eines ausblendenden Zweigs hält, wer die Gewichte macht; `xfade` selbst hat keinen Zustand.

Die Antwort A auf Karte 1 ([[ADR-0070]], F1). Im dritten Tick springt `m` auf `(Schwarz)`; der Operator hinter `:time` hält den Eintrag von `(Farbe 0.8)`, und `c` bleibt 0.8, bis sein Gewicht 0 ist. Mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]):

```fuga clean value=0.800000011920929,0.800000011920929,0.6000000238418579,0.4000000059604645,0.20000000298023224,0.0
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (< t 3) (Farbe 0.8) (Schwarz))]
  (xfade m :time 0.06666667 ((Farbe c) c) ((Schwarz) 0.0)))
```

Ohne `:time` hält niemand etwas, und `xfade` hat keinen Zustand: in einem `fn` steht es ohne Befund ([[FADE-37]]).
