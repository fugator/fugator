---
type: rule
id: HOLE-05
title: "Ein Loch, wo eine Zahl, ein Text oder ein Typ im Programm stehen muss"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`unwritten` in [[20-expressions]]; welche Stellen es sind, tragen die Regeln der Formen in `IN_TEXT` ein"
---
# HOLE-05 Ein Loch, wo eine Zahl, ein Text oder ein Typ im Programm stehen muss

> Steht ein Loch, wo ein Aufruf eine Zahl, einen Text oder einen Typ im Programm verlangt, ist der ganze Aufruf unfertig: Er hat keinen Wert, und nichts in ihm läuft.

Satz S4e, aus F3 in `ne-abschluss.md` 6.1a: „Steht die Baustelle, wo die Struktur von ihr abhängt (Größe, Takt, Typ; die Strukturstellen aus W8 Regel 4), ist das Kleinste, das sich noch übersetzen lässt, entsprechend größer: der Aufruf, die Definition, im äußersten Fall die Island; ihre Zellen frieren dann ein (F4), Wert-Ports behalten ihren Wert.“ Der Satz hier gilt dem Aufruf. Im Kopf einer Definition und einer Island steht kein Loch, sondern ein Fehler ([[HOLE-01]]).

Er macht eine Ausnahme von den Sätzen, nach denen alles andere an so einer Stelle ein Fehler ist: [[EVERY-21]], [[EVERY-24]], [[STATE-31]], [[STATE-35]], [[TEXT-13]], [[TIME-46]], [[GPU-43]], [[GPU-56]], [[RASTER-78]], [[NATIVE-12]] und [[NATIVE-14]]. Ein Loch ist nach `kern.md` 2 Nr. 13 „kein Fehler“; die Zahl fehlt nur noch:

```fuga clean value=_,_ unfinished=1
(every _ 1)
```

```fuga finding=E-FORM-03@2
(let [n 2]
  (every n 1))
```

An einem Loch, das ein gewöhnliches Argument ist, rechnen die anderen Argumente, weil „die Argumente eines Operators immer berechnet werden“ (`kern.md` 1.1, [[INCR-03]]). Hier läuft nichts, auch wo `history`, `format` und `pool` Operatoren sind, denn ohne die Zahl gibt es den Aufruf noch nicht. Der erste `send` geschieht, der zweite nicht:

```fuga clean value=_,_ effects=1->p,1->p unfinished=1
(+ _ (do (send 1 -> p) 2))
```

```fuga clean value=_,_ effects=-,- unfinished=1
(history (do (send 1 -> p) 2) :depth _)
```

Ebenso der Takt und die Verschiebung eines Pulses, seine Rate, das Muster eines Textes und der Typ eines Pools:

```fuga clean value=1 effects=- unfinished=1,2,3
(let [a (when (pulse-every _) (send 1 -> p))
      b (when (pulse-every 2 :phase _) (send 2 -> p))
      c (when (pulse-rate _) (send 3 -> p))]
  1)
```

```fuga clean value=_ effects=- unfinished=1
(format _ (do (send 1 -> p) 0.5))
```

```fuga clean value=_ effects=- unfinished=1
(format-time (do (send 1 -> p) 18:30) _)
```

```fuga clean value=_ effects=- unfinished=1
(pool _ :capacity (do (send 1 -> p) 2) :domain :cpu)
```

An `delay` steht die Zeit im Text oder, wo ein `:max` dabei ist, nur dieses ([[NATIVE-12]], [[NATIVE-14]]); die Zeit daneben ist dann ein gewöhnliches Argument:

```fuga clean value=_,_ effects=-,- unfinished=1
(delay (do (send 1 -> p) 2) _)
```

```fuga clean value=_,_ effects=-,- unfinished=1
(delay (do (send 1 -> p) 2) 0.05 :max _)
```

```fuga clean value=_,_ effects=1->p,1->p unfinished=1
(delay (do (send 1 -> p) 2) _ :max 0.1)
```

Auch das `:delay` eines `readback`, das `:resize` eines `prev` und die Schritte einer Schleife über ein Raster stehen im Text ([[GPU-56]], [[RASTER-78]], [[GPU-46]]). Über eine Zahl darf die Zahl der Schritte erst der Lauf sagen, und dort rechnen die anderen Argumente:

```fuga clean value=_ size=2x1 unfinished=1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay _)
```

```fuga clean value=_ size=2x1 unfinished=1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize _)] s)
```

```fuga clean value=_ size=2x1 unfinished=1
(let [art _
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize art)]
  s)
```

```fuga clean value=_ effects=- size=2x1 unfinished=1
(iterate (do (send 1 -> p) (generate (rel 1.0) (fn [p] 1.0))) _ (fn [t i] (* t 0.5)))
```

```fuga clean value=_ effects=- size=2x1 unfinished=1
(iterate-until (do (send 1 -> p) (generate (rel 1.0) (fn [p] 1.0))) (fn [t i] (* t 0.5)) (fn [t] false) :max _)
```

```fuga clean value=_ effects=1->p unfinished=1
(iterate (do (send 1 -> p) 1.0) _ (fn [t i] (* t 0.5)))
```

Im GPU-Körper hat mit der Schleife das ganze Raster keinen Wert ([[GPU-20]]):

```fuga clean value=_ size=2x1 unfinished=2
(let [a [1.0 2.0 3.0]]
  (generate (rel 1.0) (fn [p] (sum (bounded (|> a (filter (fn [x] (< 1.5 x)))) _)))))
```

Was in dem Aufruf steht, behält seinen Zustand ([[FAIL-03]]). Ein Swap findet ihn dort wieder. Das `every` zählt nach dem zweiten Swap weiter, wo es stand, und `history` hat behalten, was es schon kannte:

```fuga clean value=1,1,_,_,2,2 ticks=6 unfinished=3
(let [n (every 2 (+ (prev n 0) 1))] n)
;; === swap 2
(let [n (every _ (+ (prev n 0) 1))] n)
;; === swap 4
(let [n (every 2 (+ (prev n 0) 1))] n)
```

```fuga clean value=[1|1|1],[2|1|1],_,_,[5|2|1],[6|5|2] ticks=6 unfinished=5
(let [t (+ (prev t 0) 1)]
  (history t :depth 3))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (history t :depth _))
;; === swap 4
(let [t (+ (prev t 0) 1)]
  (history t :depth 3))
```

Bindet das Programm den Namen selbst, verlangt niemand etwas im Text ([[LET-08]]):

```fuga clean value=_ effects=1->p unfinished=2
(let [format (fn [a b] b)]
  (format _ (do (send 1 -> p) 2)))
```
