---
type: rule
id: COND-03
title: "Jeder Fall ist ein Kontext"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`eval_cond` und `goes_on` in [[36-cond]]; der Prüfer fragt `goes_on` in [[ENTER-09]], [[FN-18]], [[EACH-14]] und [[INCR-01]]"
---
# COND-03 Jeder Fall ist ein Kontext

> Jeder Fall eines `cond`, auch der letzte, ist ein Kontext für `(entered?)`; sein umgebender Kontext ist der, in dem das `cond` steht, und den liest auch ein `(entered?)` in einer Bedingung, außer wo ein Ablauf sie rechnet (STEP-37).

S3 des Pakets ([[ADR-0135]], Punkt „Wurzel“). Was ein Kontext ist und wann er eintritt, sagen [[ENTER-01]] und [[ENTER-02]]. Die Fälle liegen nebeneinander wie die Zweige eines `match` ([[ENTER-16]]): Kommt einer dran, der gerade nicht dran war, tritt er ein, gleich ob vorher ein Fall über ihm oder einer unter ihm galt. Szene 2 zählt ihre Bilder und beginnt bei `(entered?)` mit 1. Die Show springt 2, 2, 1, 2, 3, 2:

```fuga clean value=1,2,10,1,30,1
(let [t     (+ (prev t 0) 1)
      szene (cond ((= t 3) 1) ((= t 5) 3) :else 2)]
  (cond ((= szene 1) 10)
        ((= szene 2) (let [n (if (entered?) 1 (+ (prev n 0) 1))] n))
        :else        30))
```

In einer Treppe aus `if` liegt Szene 2 im letzten Zweig von Szene 1. Gilt Szene 1, hält sie ihn an, und danach geht es weiter statt von vorn; Tick 4 gibt 3:

```fuga clean value=1,2,10,3,30,1
(let [t     (+ (prev t 0) 1)
      szene (cond ((= t 3) 1) ((= t 5) 3) :else 2)]
  (if (= szene 1)
    10
    (if (= szene 2)
      (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)
      30)))
```

Auch der erste und der letzte Fall treten jedes Mal ein, wenn sie drankommen:

```fuga clean value=1,2,30,1,2,30
(let [t (+ (prev t 0) 1)]
  (cond ((= (mod t 3) 0) 30)
        :else            (if (entered?) 1 2)))
```

```fuga clean value=1,20,30,1,20,30
(let [t (+ (prev t 0) 1)]
  (cond ((= (mod t 3) 1) (if (entered?) 1 2))
        ((= (mod t 3) 2) 20)
        :else            30))
```

Eine Bedingung liegt in keinem Fall. `(entered?)` liest dort den Kontext um das `cond`, hier die oberste Ebene. Sie trat in Tick 1 ein, auch wenn in Tick 1 der erste Fall galt und niemand danach fragte:

```fuga clean value=10,30,30
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1)   10)
        ((entered?) 20)
        :else       30))
```

```fuga clean value=20,30,30
(cond (false      10)
      ((entered?) 20)
      :else       30)
```

Steht das `cond` in einem Zweig, ist es dessen Bit. Der Zweig tritt in Tick 3 ein:

```fuga clean value=0,0,20,30
(let [t (+ (prev t 0) 1)]
  (if (< t 3)
    0
    (cond (false      10)
          ((entered?) 20)
          :else       30)))
```

Ebenso im Fall eines anderen `cond`; hier gilt in Tick 2, in dem er eintritt, der erste Fall innen:

```fuga clean value=0,10,30,30
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 0)
        :else    (cond ((= t 2)    10)
                       ((entered?) 20)
                       :else       30)))
```

Geht ein Ablauf durch das `cond`, ist jede Bedingung, zu der er kommt, für `(entered?)` ein eigener Kontext wie die eines `if` ([[STEP-37]]), und er tritt jedes Mal ein. Steht das `cond` in einem Schritt, liest die Bedingung den Kontext dieses Schritts; er tritt ein, wenn der Schritt beginnt:

```fuga clean value=1,1,1
(sequence
  (repeat
    (cond (false      (stay 0 :for 0.0))
          ((entered?) (stay 1 :for 0.0))
          :else       (stay 2 :for 0.0))))
```

```fuga clean value=1,2,2,1,2,2
(sequence (repeat (stay (cond (false 0) ((entered?) 1) :else 2) :for 0.05)))
```

Auch die Rate von `(entered?)` ([[INCR-38]]) hängt in einer Bedingung nicht an den Bedingungen davor, in einem Fall schon:

```fuga clean value=0,0
(cond ((< (seconds now) 1.0)        0)
      ((< 0 (count [(entered?)])) 1)
      :else                       2)
```

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2 value=0,0
(cond ((< (seconds now) 1.0) 0)
      (true                  (count [(entered?)]))
      :else                  2)
```

Deshalb darf ein `(entered?)` in einer Bedingung im Startwert eines `prev` stehen; in einem Fall ist es dort ein eigener Zweig und ein Fehler ([[ENTER-09]]):

```fuga clean value=2,2,2
(let [x (prev x (cond (false 1) ((entered?) 2) :else 3))]
  x)
```

```fuga finding=E-REIN-05@3
(let [x (prev x (cond
                  (false 1)
                  (true  (if (entered?) 2 3))
                  :else  4))]
  x)
```

```fuga finding=E-REIN-05@3
(let [x (prev x (cond
                  (false 1)
                  :else (if (entered?) 2 3)))]
  x)
```

Im Element-Körper eines `for-each` liest die Bedingung das Bit des Elements, und das ist im Startwert ein Fehler ([[EACH-39]]):

```fuga finding=E-REIN-05@2
(let [a (prev a (for-each [x [1 2]]
                  (cond (false 1) ((entered?) 2) :else 3)))]
  a)
```

Ein `fn` liest das Bit dort, wo er steht. Aufgerufen in einer Bedingung ist das derselbe Kontext, aufgerufen in einem Fall ein anderer, und der Prüfer sagt es ([[FN-18]]):

```fuga clean value=2,3,3
(let [f (fn [] (entered?))]
  (cond (false 1) ((f) 2) :else 3))
```

```fuga finding=W-HINWEIS-03@3 value=2,3,3
(let [f (fn [] (entered?))]
  (cond (false 1)
        (true  (if (f) 2 3))
        :else  4))
```
