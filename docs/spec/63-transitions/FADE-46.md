---
type: rule
id: FADE-46
title: "`:key` und `:for` sind Pflicht"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: E-AUFRUF-01
implementation: "`call_with` in [[54-types]] mit der Signatur `RETAIN` aus [[FADE-42]]"
---
# FADE-46 `:key` und `:for` sind Pflicht

> Ohne `:key` oder ohne `:for` ist `retain` `E-AUFRUF-01`.

Aus P13 ([[ADR-0070]]); `E-AUFRUF-01` ist der Code, den das Paket Typen einem fehlenden benannten Parameter gibt ([[ADR-0063]]):

```fuga finding=E-AUFRUF-01@1
(retain [1 2] :for 1.0)
```

```fuga finding=E-AUFRUF-01@1
(retain [1 2] :key (fn [x] x))
```

Mit beiden ist der Aufruf gültig; im ersten Tick steht jedes Element mit `alive` wahr und dem Gewicht 1.0 darin ([[FADE-43]], [[FADE-44]]):

```fuga clean value=[true|true]
(for-each [r (retain [1 2] :key (fn [x] x) :for 1.0)] r.alive)
```

```fuga clean value=[1.0|1.0]
(for-each [r (retain [1 2] :key (fn [x] x) :for 1.0)] r.weight)
```

Ebenso ein Argument, das `retain` nicht nimmt, wie im früheren Beispiel von [[EACH-19]], `(for-each [x (retain [1 2 3] (fn [x] (< 1 x)))] (prev x 0))`; dort fehlen auch `:key` und `:for`, und `check` meldet `E-AUFRUF-01` einmal für die Zeile:

```fuga finding=E-AUFRUF-01@1
(retain [1 2 3] (fn [x] (< 1 x)))
```

Im ganzen früheren Beispiel ist `x` dazu ein `Retained`, und dazu passt der Startwert 0 von `prev` nicht (`E-TYP-05`, [[PREV-12]]); wie lang die Sammlung ist, weiß der Prüfer dort nicht, und das Modell hält zudem an [[NR-54]].
