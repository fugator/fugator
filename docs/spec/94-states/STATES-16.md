---
type: rule
id: STATES-16
title: "Ein Pfeil auf sich selbst"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.leads` in [[94-states]]"
---
# STATES-16 Ein Pfeil auf sich selbst

> Eine Zeile `(to ziel …)` mit `:on` oder `:after`, deren Ziel der Zustand ist, der schon gilt, lässt nur seine Zeit von vorn beginnen und zählt als Wechsel; eine, hinter der nur `:when` steht, trifft dann nicht zu.

S14 des Pakets ([[ADR-0145]], P6). Jeder Tipp lässt die Zeit in `(B)` neu beginnen. Er kommt in Tick 2, und nach drei Ticks geht es in Tick 5 weiter, nicht in Tick 3:

```fuga clean value=2,2,2,2,2,1
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (B) :events (port pult op)
         ((B) (to (B) :on (Tipp)) (to (A) :after 0.05)))
  ((A) 1) ((B) 2))
;; @ 3 pult op (Tipp)
```

Als Wechsel zählt es: Das zweite Event wartet einen Tick ([[STATES-13]]).

```fuga clean value=2,2,1
(defenum Z (A) (B))
(defenum T (Tipp) (Aus))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (B) :events (port pult op)
         ((B) (to (B) :on (Tipp)) (to (A) :on (Aus))))
  ((A) 1) ((B) 2))
;; @ 1 pult op (Tipp)
;; @ 1 pult op (Aus)
```

Mit `:when` allein begänne die Zeit in jedem Tick neu; darum trifft die Zeile nicht zu, und die nächste gilt:

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(match (states (A) (_ (to (A) :when true)) ((A) (to (B) :after 0.05))) ((A) 1) ((B) 2))
```

Mit `:after` beginnt sie neu, auch wo `:when` daneben steht. Hier käme die zweite Zeile nie an die Reihe:

```fuga clean value=1,1,1,1,1
(defenum Z (A) (B))
(match (states (A) (_ (to (A) :after 0.03 :when true)) ((A) (to (B) :after 0.05))) ((A) 1) ((B) 2))
```

Der Zustand, der schon gilt, ist der mit demselben Payload:

```fuga clean value=1,2,2,2
(defenum Z (Zahl Int))
(match (states (Zahl 1) (_ (to (Zahl 2) :when true))) ((Zahl k) k))
```

Ob zwei Pools darin derselbe Wert sind, sagt [[INCR-41]]. `a` und `b` sind es: Beide zeigen `<1|2>`, jeder Platz ist zweimal belegt worden, und die `1` kam vor der `2` hinein. Die Zeit geht also weiter:

```fuga finding=W-HINWEIS-29@7 value=0.0,0.01666666753590107,0.03333333507180214
(let [t    (+ (prev t 0) 1)
      leer (pool Int :capacity 2 :domain :cpu)
      a    (append (filter (append leer [1 2]) (fn [x] false)) [1 2])
      b    (append (filter (append (append (filter (append leer [1]) (fn [x] false)) [1]) [2])
                           (fn [x] (= x 1)))
                   [2])
      s    (states (Some a) ((Some _) (to (Some (if (= t 1) a b)) :when true)))]
  (seconds (state-time s)))
```

Ist jeder Platz in `b` einmal öfter belegt worden, ist es ein anderer Zustand, auch wenn beide dasselbe zeigen. In Tick 2 geht es nach `b` und in Tick 3 zurück nach `a`:

```fuga finding=W-HINWEIS-29@4 value=0.0,0.0,0.0,0.01666666753590107
(let [t (+ (prev t 0) 1)
      a (append (pool Int :capacity 2 :domain :cpu) [1 2])
      b (append (filter a (fn [x] false)) [1 2])
      s (states (Some a) ((Some _) (to (Some (if (= t 2) b a)) :when true)))]
  (seconds (state-time s)))
```
