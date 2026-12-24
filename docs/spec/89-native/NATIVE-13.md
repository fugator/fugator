---
type: rule
id: NATIVE-13
title: "Die Zeit vom Regler"
status: decided
implementation: "`step_delay` in [[NATIVE-06]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-13 Die Zeit vom Regler

> In `(delay x t :max m)` ist t ein beliebiger Ausdruck vom Typ `Float`, und ist er größer als m, gilt m.

Satz N13, die Antwort A auf Karte 2 ([[ADR-0131]]). Hier springt die Zeit in Tick 9 von 0.05 auf 0.1, von drei Ticks auf sechs: Das Bild springt zurück und läuft weiter.

```fuga clean value=1,1,1,1,2,3,4,5,3,4,5,6,7
(let [t (+ (prev t 0) 1)]
  (delay t (if (< t 9) 0.05 0.1) :max 0.2))
```

Und zurück, von sechs auf drei:

```fuga clean value=1,1,1,1,1,1,1,2,6,7,8
(let [t (+ (prev t 0) 1)]
  (delay t (if (< t 9) 0.1 0.05) :max 0.2))
```

Am Regler, wie in `28-ledraum`. Im Drehbuch steht er bei 5/120 s auf 0.0; der vierte Tick, bei 6/120 s, liest es als erster, und dann kommt der jetzige Wert:

```fuga clean value=1,1,1,4,5,6
(Control versatz :default 0.03 :range [0.0 0.2])
(let [t (+ (prev t 0) 1)]
  (delay t (control versatz) :max 0.2))
;; @ 5 versatz 0.0
```

Mehr als m gibt es nicht:

```fuga clean value=1,1,1,1,2,3
(let [t (+ (prev t 0) 1)
      z 5.0]
  (delay t z :max 0.05))
```

Unter 0 liegt die jetzige Aktivierung am nächsten ([[NATIVE-06]]):

```fuga clean value=1,2,3,4,5,6
(let [t (+ (prev t 0) 1)]
  (delay t -1.0 :max 0.2))
```

Ein Ausdruck von einem anderen Typ passt nicht:

```fuga finding=E-TYP-09@2
(let [t (+ (prev t 0) 1)]
  (delay t t :max 0.2))
```
