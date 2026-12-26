---
type: rule
id: PORT-53
title: "Was ein Wert-Port annimmt"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`sent_on` in [[98-finite]]"
---
# PORT-53 Was ein Wert-Port annimmt

> Ein Wert-Port einer Island nimmt an, was eine Zelle mit Schutz annähme; `:nan-guard false` ändert daran nichts.

Satz N8 zu W3 ([[ADR-0162]]); eine Zelle mit Schutz beschreibt [[98-finite]]. Ist gar nichts Neues daran, wird nichts gesendet. Die Island `a` sendet 1.0, `inf`, -1.0, -0.5; `main` liest es einen Tick später ([[ISLAND-07]]):

```fuga clean value=0.0,1.0,1.0,-1.0,-0.5
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [k (+ (prev k 0) 1)] (send (/ 1.0 (- 2.0 (float k))) -> n)))
(port a n)
```

Ebenso, wenn noch nie etwas hinausging und nur das `:init` darin stünde:

```fuga clean value=[],[],[]
(defrecord P (a Float))
(defisland a :tick 60 :out [(p P :init (P :a 7.0))] (send (P :a (/ 1.0 0.0)) -> p))
(port a p :read :all)
```

Auch wenn das `:init` scheitert: Dann ist gar nichts da, und wer liest, bekommt weiter keinen Wert ([[FAIL-38]]):

```fuga finding=W-HINWEIS-30@1 value=_,_,_
(defisland a :tick 60 :out [(n Float :init (at! [1.0] 3))] (send (/ 0.0 0.0) -> n))
(port a n)
```

`:read :all` sieht dann auch keine Nachricht ([[PORT-03]]):

```fuga clean value=[],[1.0],[],[-1.0]
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [k (+ (prev k 0) 1)] (send (/ 1.0 (- 2.0 (float k))) -> n)))
(port a n :read :all)
```

An einer Liste bleibt nur das Element stehen, das nicht endlich ist; das andere läuft weiter, und es geht eine Nachricht hinaus:

```fuga clean value=[0.0],[1.0|5.0],[2.0|5.0],[3.0|5.0]
(defisland a :tick 60 :out [(xs (List Float) :init [0.0])]
  (let [k (+ (prev k 0) 1)] (send [(float k) (if (= k 2) (/ 0.0 0.0) 5.0)] -> xs)))
(port a xs)
```

Auch wenn der endliche Teil derselbe ist wie zuletzt, ist es eine Nachricht, wie bei jedem Wert, der zweimal gesendet wird:

```fuga clean value=[],[[1.0|5.0]],[[1.0|5.0]]
(defisland a :tick 60 :out [(xs (List Float) :init [0.0])]
  (let [k (+ (prev k 0) 1)] (send [1.0 (if (= k 2) (/ 0.0 0.0) 5.0)] -> xs)))
(port a xs :read :all)
```

Was zuletzt hinausging, gehört zum Zustand der Island, und mit `:resume true` rechnet sie nach einem Neustart weiter, als hätte sie nicht angehalten ([[STORE-23]]); ohne `:resume` beginnt auch der Port neu, und der Teil kommt aus dem `:init` ([[PORT-54]]):

```fuga clean value=[0.0],[1.0|1.0],[0.0],[3.0|1.0],[4.0|1.0]
(defisland a :tick 60 :resume true :out [(xs (List Float) :init [0.0])]
  (let [k (+ (prev k 0) 1)] (send [(float k) (if (= k 1) 1.0 (/ 0.0 0.0))] -> xs)))
(port a xs)
;; === restart 2
```

```fuga clean value=[0.0],[1.0|2.0],[0.0],[4.0|0.0]
(Stored lauf :type Int :else 1)
(defisland a :tick 60 :out [(xs (List Float) :init [0.0])]
  (Save lauf 2)
  (send (if (= (stored lauf) 1) [1.0 2.0] [4.0 (/ 0.0 0.0)]) -> xs))
(port a xs)
;; === restart 2
```

Ein Swap ändert daran nichts:

```fuga clean value=[0.0],[1.0|2.0],[4.0|2.0],[5.0|2.0]
(defisland a :tick 60 :out [(xs (List Float) :init [0.0])]
  (let [k (+ (prev k 0) 1)] (send (if (= k 1) [1.0 2.0] [4.0 (/ 0.0 0.0)]) -> xs)))
(port a xs)
;; === swap 2
(defisland a :tick 60 :out [(xs (List Float) :init [0.0])]
  (let [k (+ (prev k 0) 1)] (send [5.0 (/ 0.0 0.0)] -> xs)))
(port a xs)
```

`:nan-guard false` schaltet den Schutz der Zellen ab ([[ISLAND-43]]), nicht den der Ports. `x` ist hier in jedem Tick Unendlich oder NaN:

```fuga clean value=7.0,7.0,7.0,7.0
(defisland a :tick 60 :nan-guard false :out [(n Float :init 7.0)]
  (let [x (- (/ 1.0 0.0) (prev x 0.0))] (send x -> n)))
(port a n)
```

Dasselbe gilt für einen Ausgang von `main` ([[PORT-32]]); in Tick 2 geht nichts hinaus:

```fuga clean value=(),(),() effects=1.0->p,-,-1.0->p
(let [t (+ (prev t 0) 1)]
  (send (/ 1.0 (- 2.0 (float t))) -> p))
```

Was ein Gerät mit einer solchen Zahl macht, sagen [[DEVICE-97]] bis [[DEVICE-99]].
