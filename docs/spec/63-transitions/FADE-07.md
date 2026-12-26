---
type: rule
id: FADE-07
title: "Woher Gewichte kommen"
status: decided
source: "kern 8 Nr. 3 (W9 Regel 2 und 3)"
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]; die Gewichte eines Enum-Controls im Übergang gibt [[CUE-27]] über `WEIGHED` in [[63-transitions]]"
---
# FADE-07 Woher Gewichte kommen

> Gewichte kommen von der Show-Engine (ein Enum-Control im Übergang; Vorgabe an NK) oder aus dem Programm (`:time t`)

kern 8 Nr. 3, wörtlich ohne die Quelle in Klammern ([[ADR-0070]], Z1.11). Aus dem Programm kommen sie vom Operator hinter `:time` ([[FADE-29]]):

```fuga clean value=1.0,1.0,0.8125,0.625
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25)))
```

Wie ein Enum-Control im Übergang seine Gewichte gibt (W9 Regel 2), sagt seit [[ADR-0170]] [[CUE-27]]; bewegt es kein Cue, ist sein Wert ein bloßer Wert, und `xfade` wählt mit ihm hart ([[FADE-06]]). Was W9 sonst an NK gibt, steht im Kasten `show-engine` ([[63-transitions]]).
