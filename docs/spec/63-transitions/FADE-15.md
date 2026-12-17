---
type: rule
id: FADE-15
title: "Umschreibung auf `if` und `lerp`"
status: decided
source: "W9 Regel 3"
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]] und `mean` in [[FADE-17]]"
---
# FADE-15 Umschreibung auf `if` und `lerp`

> Umschreibung auf `if` pro Zweig und `lerp`.

Aus W9 Regel 3 ([[ADR-0070]], Z1.8); kern 1.2 sagt: „ein `if` pro Zweig (läuft bei Gewicht über 0) und das gewichtete Mittel über `lerp`“. Wie die Kette bei mehr als zwei Zweigen geht, sagt [[FADE-17]]. Im dritten Tick des Beispiels von [[FADE-29]] ist der Wert `(lerp 1.0 0.25 0.25)`:

```fuga clean value=0.8125
(lerp 1.0 0.25 0.25)
```

```fuga clean value=1.0,1.0,0.8125
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25)))
```
