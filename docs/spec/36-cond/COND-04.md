---
type: rule
id: COND-04
title: "Welcher Fall gilt"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`staircase` schreibt das `cond` beim Lesen in seine Treppe um, `eval_cond` rechnet es ([[36-cond]])"
---
# COND-04 Welcher Fall gilt

> `(cond (a x) (b y) … :else z)` steht für `(if a x (if b y … z))`, außer für `(entered?)` (COND-03) und die Typen (COND-06): Der erste Fall, dessen Bedingung wahr ist, gibt den Wert, und wenn keine wahr ist, der letzte.

S4 des Pakets ([[ADR-0135]], Punkt P1). Die zwei Ausnahmen stehen in [[COND-03]] und [[COND-06]].

```fuga clean value=0.5,1.0,0.5,0.0
(let [t (+ (prev t 0) 1)]
  (cond ((= t 2) 1.0) ((< t 4) 0.5) :else 0.0))
```

In Tick 1 sind beide Bedingungen wahr, und die erste gilt:

```fuga clean value=1,1,2,2,3
(let [t (+ (prev t 0) 1)]
  (cond ((< t 3) 1) ((< t 5) 2) :else 3))
```

Gerechnet wird wie bei `if` ([[IF-02]]) nur der Fall, der gilt; was in einem anderen steht, ruht. Der Zähler ruht in Tick 3:

```fuga clean value=1,2,10,3,4
(let [t (+ (prev t 0) 1)]
  (cond ((= t 3) 10)
        :else    (let [n (+ (prev n 0) 1)] n)))
```

Und nur die Bedingungen bis zur ersten wahren. Der Zähler in der zweiten ruht, wenn der erste Fall gilt; er zählt in Tick 1, 3 und 4 und steht in Tick 4 auf 3:

```fuga clean value=30,10,30,20
(let [t (+ (prev t 0) 1)]
  (cond ((= t 2) 10)
        ((< 2 (let [n (+ (prev n 0) 1)] n)) 20)
        :else 30))
```

Eine Bedingung ist ein `Bool` ([[IF-04]]), und der Prüfer liest jeden Fall, auch einen, der nie drankommt ([[IF-03]]):

```fuga finding=E-TYP-09@3
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        (t
          0.5)
        :else    0.0))
```

```fuga finding=E-KAUSAL-01@2
(cond (true  1)
      (false (let [a (+ a 1)] a))
      :else  2)
```

Auf der GPU rechnet ein `cond` wie seine Treppe. Bei 4 × 1 ist `p.uv.x` 0.125, 0.375, 0.625 und 0.875:

```fuga clean value=4x1[1.0;0.5;0.5;0.0] size=4x1
(generate (rel 1.0) (fn [p]
  (cond ((< p.uv.x 0.3) 1.0)
        ((< p.uv.x 0.7) 0.5)
        :else           0.0)))
```

Eine Bedingung, die ein Raster ist, ist derselbe Fehler wie bei `if` ([[GPU-30]]), in der Zeile ihres Falls:

```fuga finding=E-LIFT-01@4 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      b false]
  (cond (b         1.0)
        ((< 0.5 a) 2.0)
        :else      3.0))
```

Was für den Zweig eines `if` gilt, gilt für jeden Fall und für jede Bedingung nach der ersten, denn in der Treppe liegt auch sie in einem Zweig. Ein Operator mit Zustand an mehreren Stellen, eine davon dort, hält das Modell an wie bei `if` ([[DEFOP-04]]):

```fuga clean open=instances
(defop zahl [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (+ (zahl)
     (cond ((= t 1) 10) ((< 2 (zahl)) 20) :else 30)))
```

Dasselbe bei einem Operator der Bibliothek mit Zustand ([[83-state-operators]]):

```fuga clean open=instances
(let [t (+ (prev t 0) 1)
      a (rising (= t 2))]
  (cond (a                1)
        ((rising (= t 3)) 2)
        :else             3))
```

Ebenso der Hinweis zu Zustand aus Nachrichten von außen ([[ISLAND-37]]). In der ersten Bedingung einer Island auf dem Raster gibt es keinen, in der zweiten schon:

```fuga clean value=0,0,0,0
(Pen stift)
(defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
  (send (cond ((< 3 (let [s (+ (prev s 0) (count pen))] s)) 1)
              (true                                         0)
              :else                                         2) -> summe))
(port welt summe)
```

```fuga finding=W-HINWEIS-20@4 value=0,0,0,0
(Pen stift)
(defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
  (send (cond (false                                        2)
              ((< 3 (let [s (+ (prev s 0) (count pen))] s)) 1)
              :else                                         0) -> summe))
(port welt summe)
```

Was eine Bedingung sendet, geht nur hinaus, wenn das `cond` bis zu ihr kommt, und so hängt auch die Rate des Ports an den Bedingungen davor ([[INCR-36]]):

```fuga clean value=0,2,2 effects=-,2->p,3->p
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1)                  0)
        ((do (send t -> p) false) 1)
        :else                     2))
```

```fuga finding=W-KOSTEN-02@5,W-KOSTEN-02@5
(defisland a :tick 60 :out [(p Int :init 0)]
  (cond ((< (seconds now) 1.0)    (nothing))
        ((do (send 1 -> p) false) (nothing))
        :else                     (nothing)))
(count [(port a p)])
```

In den Fällen dürfen Schritte eines Ablaufs stehen ([[STEP-05]]), und eine Bedingung darf warten:

```fuga clean value=1,1,3,3,3
(let [t (+ (prev t 0) 1)]
  (sequence
    (repeat
      (stay 1 :for 0.0333)
      (cond ((= t 2) (stay 2))
            ((< t 9) (stay 3))
            :else    (stay 4)))))
```

```fuga clean value=(),(),(),() effects=-,-,2->p,-
(let [t (+ (prev t 0) 1)]
  (sequence
    (cond ((wait-for (= t 5) :timeout 0.0333) (send 1 -> p))
          ((= t 3)                            (send 2 -> p))
          :else                               (send 3 -> p))))
```

Wie die Treppe ist ein `cond` kein Schritt einer Kette ([[DEFOP-32]]); vorn darf es stehen:

```fuga clean value=3
(|> (cond (false 1) (true 2) :else 3) (+ 1))
```

```fuga finding=E-FORM-03@1,E-TYP-09@2
(|> 1
  (cond (false (+ true 1)) :else 3))
```

In der Deklaration, die eine Kette ausschreibt ([[DEFOP-31]]), liest der Leser ein `cond` wie überall:

```fuga clean value=6.0
(|> x (Control :default (|> 1.0 (+ (cond (false 1.0) (true 5.0) :else 2.0)))))
(control x)
```
