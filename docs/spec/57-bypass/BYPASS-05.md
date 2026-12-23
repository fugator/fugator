---
type: rule
id: BYPASS-05
title: "Kein Segment der Stelle"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`as_written` in [[57-bypass]], gelesen von [[69-swap]] und [[RAND-02]]"
---
# BYPASS-05 Kein Segment der Stelle

> Die Bindung und der Zweig, die ein `bypass` schreibt, sind kein Segment der Stelle und kein Teil der Aufrufstelle.

Satz S5 ([[ADR-0132]]), eine Ausnahme von [[REWRITE-02]], [[SWAP-09]] und [[RAND-02]]. Ihr Vorbild ist die Ergänzung zu N8 in `nd-abschluss.md`: „`catch` ist kein Segment der Stelle, wie `reset-when`.“ Legt man ein `bypass` um einen Aufruf oder nimmt es weg, behält alles darin seine Stelle ([[SWAP-08]]) und findet seinen Zustand wieder. Nach Tick 2 kommt hier das `bypass` mit `true` um `hall`, nach Tick 4 schaltet `false` ihn wieder ein, und nach Tick 6 ist es wieder weg. Der Hall macht weiter, wo er stand:

```fuga clean value=8.0,4.0,0.0,0.0,2.0,1.0,0.5,0.25
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (hall ton))
;; === swap 2
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass true (hall ton)))
;; === swap 4
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass false (hall ton)))
;; === swap 6
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (hall ton))
```

Auch der erste Eingang behält seine Stelle, obwohl er in der Bindung steht, die das `bypass` schreibt. Hier klingt der Hall weiter, während das Glied danach überbrückt ist:

```fuga clean value=25.0,13.0,3.0,2.0,1.5
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (|> (hall ton) (* 3.0) (+ 1.0)))
;; === swap 2
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (|> (hall ton) (bypass true (* 3.0)) (+ 1.0)))
```

Zwei `bypass` in einer Kette stören sich nicht:

```fuga clean value=24.0,12.0,6.0,3.0,1.5
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (|> (hall ton) (* 3.0)))
;; === swap 2
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (|> (bypass false (hall ton)) (bypass false (* 3.0))))
```

Die Aufrufstelle für `random` bleibt ebenso ([[RAND-02]]): Mit und ohne `bypass` ist es dieselbe Zahl. In einem Zweig eines `if` ist es eine andere:

```fuga clean value=1.6306047439575195
(+ 1.0 (random 1))
```

```fuga clean value=1.6306047439575195
(bypass false (+ 1.0 (random 1)))
```

```fuga clean value=1.2136873006820679
(let [x 1.0] (if false x (+ x (random 1))))
```

Auch die Nummer des Aufrufs zählt am Text, wie er dasteht, mit der Bedingung vor dem Aufruf; das zeigt [[RAND-02]].

## Modell

Für die Stelle liest der Swap die Bäume so, wie `as_written` in [[57-bypass]] sie wieder zusammenlegt (`side_of` in [[69-swap]]), und für die Aufrufstelle überspringt `labels_of` in [[RAND-02]] beides.
