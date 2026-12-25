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
