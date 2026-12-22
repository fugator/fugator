---
type: rule
id: SWAP-22
title: "Der Zweig eines `xfade`"
status: decided
decisions:
  - "[[ADR-0108]]"
implementation: "`branch_label` ([[69-swap]]) gibt dem Zweig eines `xfade` seinen Fall wie dem eines `match` (`case_of` in [[SWAP-21]])"
---
# SWAP-22 Der Zweig eines `xfade`

> Der Zweig eines `xfade` ist wie der eines `match` sein Fall.

Aus K2, Antwort „An seinem Fall, wie bei match“ ([[ADR-0108]]). [[SWAP-09]] sagt es für `match`, SWAP-21 für einen Zweig ohne Fall, der ihn allein nennt: `((Kommando (Weg id)) …)` heißt auch hier `(Kommando (Weg _))`. Der Rest eines `xfade` ist immer `_`, denn ein Name ist kein ganzes Muster ([[FADE-49]]).

`Drop` läuft und zählt sein Alter; der Swap ändert den Faktor in seinem Zweig, und das Alter zählt weiter (FP-06 aus SZ-01):

```fuga clean value=0.5,0.5,1.0,2.0,4.5,6.0,7.5
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.5 (alter))))
             ((Break) 0.25))]
  bild)
```

Der Swap fügt davor die Szene `Warmup` ein und baut den Zweig von `Drop` um; `Drop` findet sich über seinen Fall und läuft weiter (FP-07):

```fuga clean value=0.5,0.5,1.0,2.0,6.0,8.0,10.0
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4
(defenum Szene (Intro) (Warmup) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Warmup) 0.3)
             ((Drop)  (reset-when (entered?) (* 2.0 (+ 0.0 (alter)))))
             ((Break) 0.25))]
  bild)
```

Heißt der Fall in B anders, ist der Zweig ein anderer. `Drop` lief, und sein Bit ist verloren ([[SWAP-12]]); ohne `confirm` lehnt der Swap ab (FP-08):

```fuga clean value=0.5,0.5,1.0,2.0,3.0,4.0,5.0
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4
(defenum Szene (Intro) (Absturz) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Absturz))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Absturz)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
```

Mit `confirm` ist `Absturz` ein neuer Zweig und tritt ein ([[ENTER-14]]):

```fuga clean value=0.5,0.5,1.0,2.0,1.0,2.0,3.0
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4 confirm
(defenum Szene (Intro) (Absturz) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Absturz))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Absturz)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
```

Ein Zweig kommt dazu oder rückt, und die anderen bleiben. Der Swap fügt die Szene `Rauch` ein, während `Shader` läuft, und `Shader` läuft weiter (FP-09 aus `07-szenen`, hier ohne `:time`):

```fuga clean value=10.0,20.0,100.0,200.0,300.0,400.0,500.0,600.0,700.0
(defenum Szene (Malen) (Partikel) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Shader)   (shader)))]
  pic)
;; === swap 6
(defenum Szene (Malen) (Partikel) (Rauch) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop rauch [] -> Float (let [r (+ (prev r 0.0) 1000.0)] r))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Rauch)    (rauch))
              ((Shader)   (shader)))]
  pic)
```

Mit `:time` hält das `xfade` seine Gewichte in einer Zelle, und deren Typ ist das Enum `Szene` ([[FADE-29]]). Bekommt es einen Fall, entscheidet E17, ob die Zelle bleibt ([[SWAP-11]]); das kennt das Modell noch nicht und hält an:

```fuga clean open=shapes ticks=9
(defenum Szene (Malen) (Partikel) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :time 0.06666667 :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Shader)   (shader)))]
  pic)
;; === swap 6
(defenum Szene (Malen) (Partikel) (Rauch) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop rauch [] -> Float (let [r (+ (prev r 0.0) 1000.0)] r))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :time 0.06666667 :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Rauch)    (rauch))
              ((Shader)   (shader)))]
  pic)
```

Rückt `Shader` nur nach vorn, bleibt das Enum, und `Shader` läuft auch mit `:time` weiter (FP-10):

```fuga clean value=10.0,20.0,47.5,120.0,237.5,400.0,500.0,600.0,700.0
(defenum Szene (Malen) (Partikel) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :time 0.06666667 :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Shader)   (shader)))]
  pic)
;; === swap 6
(defenum Szene (Malen) (Partikel) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :time 0.06666667 :inactive :freeze
              ((Shader)   (shader))
              ((Malen)    (malen))
              ((Partikel) (partikel)))]
  pic)
```

Der Rest-Zweig heißt `_`; in der Blende ändert der Swap nur ihre Dauer, und sie läuft langsamer weiter (FP-05 aus SZ-11):

```fuga clean value=11.0,11.0,10.75,10.5,10.333333015441895,10.166666984558105,10.0,10.0 effects=1->saal,1->saal,1->saal,1->saal,1->saal,0->saal,0->saal,0->saal
(defenum Teil (Vorlauf) (Schleife) (Ende))
(let [n     (+ (prev n 0) 1)
      teil  (if (< n 3) (Schleife) (Ende))
      zeigt (xfade teil :time 0.06666667 ((Ende) 0.0) (_ 1.0))]
  (send (if (< n 6) 1 0) -> saal)
  (if (> n 0) (+ 10.0 zeigt) 0.0))
;; === swap 4
(defenum Teil (Vorlauf) (Schleife) (Ende))
(let [n     (+ (prev n 0) 1)
      teil  (if (< n 3) (Schleife) (Ende))
      zeigt (xfade teil :time 0.1 ((Ende) 0.0) (_ 1.0))]
  (send (if (< n 6) 1 0) -> saal)
  (if (> n 0) (+ 10.0 zeigt) 0.0))
```

Weil beide Zweige nach ihrem Fall heißen, hat ein Zweig dieselbe Stelle, wenn aus dem `match` ein `xfade` wird; `n` zählt weiter, obwohl der Name im Körper zweimal vorkommt:

```fuga clean value=1.0,2.0,3.0,13.0,23.0,33.0
(defenum Licht (Hell) (Dunkel))
(match (Hell)
  ((Hell) (let [n (+ (prev n 0.0) 1.0)] n))
  ((Dunkel) (let [n (+ (prev n 0.0) 5.0)] n)))
;; === swap 3
(defenum Licht (Hell) (Dunkel))
(xfade (Hell)
  ((Hell) (let [n (+ (prev n 0.0) 10.0)] n))
  ((Dunkel) (let [n (+ (prev n 0.0) 5.0)] n)))
```
