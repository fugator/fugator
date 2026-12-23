---
type: rule
id: FADE-44
title: "Das Gewicht eines Elements"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_retain` in [[FADE-43]]"
---
# FADE-44 Das Gewicht eines Elements

> Dazu hat jedes Element das Feld `weight`: 1, solange es in `xs` steht, danach in jedem Tick um die Zeit von `tick-dt` in Sekunden geteilt durch t weniger; bei 0 fällt es weg.

Die Antwort B auf Karte 4 ([[ADR-0070]], F3); die Empfehlung war A, ohne dieses Feld. Mit `:for 0.06666667` ist der Schritt in `main` 0.25, wie bei `:time` ([[FADE-29]]). Ab dem dritten Tick fehlt die 1:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.75],[1.0|0.5],[1.0|0.25]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.weight))
```

Kommt sie wieder, springt ihr Gewicht auf 1; in einer Island mit `:tick 4`, `:replicate :exact` und `:for 1.0` ist sie im sechsten Tick wieder da. Die Sitzung rechnet ohne den Prüfer:

```pycon
>>> island_values('(defisland licht :tick 4 :replicate :exact\n  (let [t (+ (prev t 0) 1)\n        xs (if (< t 3) [1 2] (if (< t 6) [2] [2 1]))]\n    (for-each [r (retain xs :key (fn [x] x) :for 1.0) :key r.value]\n      r.weight)))', 'licht', 6)
[(1.0, 1.0), (1.0, 1.0), (1.0, 0.75), (1.0, 0.5), (1.0, 0.25), (1.0, 1.0)]
```

Mit `:for 0.5` fällt sie im vierten Tick weg, in dem auch ihre Zeit nach [[FADE-43]] endet:

```pycon
>>> island_values('(defisland licht :tick 4 :replicate :exact\n  (let [t (+ (prev t 0) 1)\n        xs (if (< t 3) [1 2] [2])]\n    (for-each [r (retain xs :key (fn [x] x) :for 0.5)]\n      r.weight)))', 'licht', 5)
[(1.0, 1.0), (1.0, 1.0), (1.0, 0.5), (1.0,), (1.0,)]
```

Rundet binary32 so, dass das Gewicht nicht im selben Tick 0 erreicht, in dem die Zeit nach [[FADE-43]] endet, fällt das Element mit der Zeit weg ([[FADE-50]]), und sein Gewicht wird nie kleiner als 0 ([[FADE-51]]).
