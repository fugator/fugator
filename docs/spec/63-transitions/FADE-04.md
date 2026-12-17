---
type: rule
id: FADE-04
title: "`xfade` hat keine eigene Uhr"
status: decided
source: "W9 Regel 3"
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]: Es rechnet nur mit den Gewichten, die es bekommt; Zeit liest nur `timed` in [[FADE-29]]"
---
# FADE-04 `xfade` hat keine eigene Uhr

> `xfade` blendet nach Gewichten, die es bekommt, und hat keine eigene Uhr.

Der erste Satz von W9 Regel 3 ([[ADR-0070]], Z1.3); kern 8 Nr. 2 sagt ihn ohne „und hat keine eigene Uhr“. Bekommt `xfade` einen bloßen Wert, ist das ein Gewicht 1 auf seinem Fall ([[FADE-06]]), und es wählt hart:

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l ((Hell) 1.0) ((Dunkel) 0.25)))
```

Die Uhr hat, wer die Gewichte macht, etwa der Operator hinter `:time` ([[FADE-29]]).
