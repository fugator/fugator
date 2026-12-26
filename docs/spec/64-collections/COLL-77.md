---
type: rule
id: COLL-77
title: "min-of und max-of lassen NaN weg"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`pick` in [[COLL-62]]"
---
# COLL-77 min-of und max-of lassen NaN weg

> Ist im Baum von `min-of` oder `max-of` eine der beiden verglichenen Zahlen NaN und die andere nicht, kommt das Element mit der anderen heraus.

Satz N28 zu P4 ([[ADR-0162]]), wie `min` und `max` es an zwei Zahlen tun ([[LIB-14]], [[LIB-15]]). Ohne ihn hinge es vom Platz ab, ob NaN herauskommt, denn `<` ist mit NaN immer falsch ([[NUM-18]]):

```fuga clean value=[3.0|3.0]
(let [x (/ 0.0 0.0)] [(max-of [x 3.0] :else 0.0) (max-of [3.0 x] :else 0.0)])
```

```fuga clean value=[2.0|2.0]
(let [x (/ 0.0 0.0)] [(min-of [x 3.0 2.0] :else 0.0) (min-of [2.0 x 3.0] :else 0.0)])
```

Sind beide NaN, ist keine „die andere“, und das Ergebnis ist NaN, gleich welches Element es gibt:

```fuga clean value=NaN
(let [x (/ 0.0 0.0)] (max-of [x x] :else 0.0))
```
