---
type: rule
id: FADE-16
title: "Das gewichtete Mittel"
status: decided
source: "W9 Regel 3"
decisions:
  - "[[ADR-0070]]"
implementation: "`mean` in [[FADE-17]] mit `lerp` aus [[FADE-18]]"
---
# FADE-16 Das gewichtete Mittel

> das Ergebnis ist das gewichtete Mittel (`Lerp`)

Aus W9 Regel 3 ([[ADR-0070]], Z1.5); kern 8 Nr. 2 sagt „das Ergebnis ist das gewichtete Mittel und braucht `Lerp`“. Mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]):

```fuga clean value=1.0,1.0,0.8125,0.625,0.4375,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25)))
```

Ohne `Lerp` für den Typ der Zweige ist es ein Fehler ([[FADE-20]]).
