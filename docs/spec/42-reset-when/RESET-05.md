---
type: rule
id: RESET-05
title: "Ein Schlag im Körper eines Resets"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: W-HINWEIS-13
implementation: "`beat_in_reset` in [[63-transitions]], Abschnitt „Zwei Hinweise eines Cues“: es folgt den Namen zu ihren Werten und den Parametern zu ihren Argumenten"
---
# RESET-05 Ein Schlag im Körper eines Resets

> Liest die Bedingung eines `every-when` im Körper eines `reset-when`, auch in einem Operator, den der Körper aufruft, Zustand dieses Körpers, selbst oder über einen Namen, gibt `check` den Hinweis `W-HINWEIS-13`.

Die Antwort 1 auf [[NR-49]] ([[ADR-0070]], Karte 6). Ein Cue lässt allen Zustand im Körper neu beginnen ([[RESET-02]]), auch den, den die Bedingung liest; ein Schlag, den sie zählt, verschiebt sich. Der Hinweis zeigt darauf. `schlag` zählt in einem `defop` die Ticks, `schritt` die Schritte, und der Cue fällt in den sechsten Tick. Danach fällt der Schlag in den ungeraden Ticks; den Hinweis gibt `check` an der Zeile des `every-when`:

```fuga finding=W-HINWEIS-13@8 value=1,2,2,3,3,1,2,2
(defop schlag [(n Int)] -> Bool
  (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schritt [] -> Int
  (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)
      cue (= t 6)]
  (reset-when cue
    (every-when (schlag 2) (schritt))))
```

Wer den Schlag durchlaufen lassen will, bindet ihn außerhalb des Körpers. Dann liest die Bedingung keinen Zustand des Körpers, und es gibt keinen Hinweis:

```fuga clean value=1,2,2,3,3,1,1,2
(defop schlag [(n Int)] -> Bool
  (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schritt [] -> Int
  (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)
      puls (schlag 2)]
  (reset-when (= t 6)
    (every-when puls (schritt))))
```

Über einen Namen, den der Körper bindet, liest sie ihn ebenso:

```fuga finding=W-HINWEIS-13@8 value=1,2,2,3,3,1,2,2
(defop schlag [(n Int)] -> Bool
  (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schritt [] -> Int
  (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (let [puls (schlag 2)]
      (every-when puls (schritt)))))
```

In einem Operator, den der Körper aufruft, hier in Zeile 2, und über einen Parameter, dessen Argument im Körper zählt:

```fuga finding=W-HINWEIS-13@2 value=1,2,2,3,3,1,2,2
(defop szene [] -> Int
  (every-when (let [u (+ (prev u 0) 1)] (= (mod u 2) 0))
    (let [s (+ (prev s 0) 1)] (mod s 4))))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6) (szene)))
```

```fuga finding=W-HINWEIS-13@4 value=1,2,2,3,3,1,2,2
(defop schlag [(n Int)] -> Bool
  (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schrittfolge [(b Bool)] -> Int
  (every-when b (let [s (+ (prev s 0) 1)] (mod s 4))))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6) (schrittfolge (schlag 2))))
```

Kommt das Argument von außen, beginnt der Schlag nicht neu, und es gibt keinen Hinweis:

```fuga clean value=1,2,2,3,3,1,1,2
(defop schlag [(n Int)] -> Bool
  (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schrittfolge [(b Bool)] -> Int
  (every-when b (let [s (+ (prev s 0) 1)] (mod s 4))))
(let [t (+ (prev t 0) 1)
      puls (schlag 2)]
  (reset-when (= t 6) (schrittfolge puls)))
```

Ein Operator ohne Zustand in der Bedingung liest keinen Zustand, auch wo er sich selbst aufruft; ein `prev` auf einen Namen außerhalb des Körpers ebenso wenig ([[RESET-04]]):

```fuga clean value=1,1,1
(defop zaehl [(n Int)] -> Int (if (< n 1) 0 (zaehl (- n 1))))
(reset-when false
  (every-when (= (zaehl 2) 0) 1))
```

```fuga clean value=1,2,2,3,3,1,1,2
(defop schritt [] -> Int
  (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (every-when (= (mod (prev t 0) 2) 1) (schritt))))
```

`(every n k)` zählt mit `pulse-every` die Aktivierungen ([[EVERY-14]]) und bekommt den Hinweis deshalb im Körper jedes `reset-when`:

```fuga finding=W-HINWEIS-13@2 value=1,1,3,3,5,6,6,8
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6) (every 2 t)))
```

Ebenso in einem Zweig unter `:inactive :reset`, der für `(reset-when (entered?) k)` steht ([[FADE-25]]), obwohl der Schlag dort mit dem Eintritt von vorn beginnen soll. Das kostet der Hinweis ([[ADR-0070]]):

```fuga finding=W-HINWEIS-13@5 value=1.0,1.0,0.0,0.0,5.0,5.0
(defenum Seite (A) (B))
(let [t (+ (prev t 0) 1)
      u (+ (prev u 0.0) 1.0)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s :inactive :reset ((A) (every 2 u)) ((B) 0.0)))
```

`(entered?)` in der Bedingung liest das Bit des Kontexts, in dem das `every-when` steht. Liegt dieser Kontext im Körper, hier der Zweig des `if`, löscht der Cue seine Vorgeschichte ([[ENTER-06]]), und es gibt den Hinweis; ist es ein Kontext außen, ist das `reset-when` darin durchsichtig ([[ENTER-07]]), und es gibt keinen:

```fuga finding=W-HINWEIS-13@3 value=0,2,2,4
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4)
    (if (< 1 t) (every-when (entered?) t) 0)))
```

```fuga clean value=1,1,1,4,4,4
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4)
    (every-when (entered?) t)))
```

Steht das `every-when` in einem Operator, liest `(entered?)` dort das Bit des Kontexts, in dem der Operator aufgerufen wird ([[DEFOP-17]]); liegt der Aufruf in einem Zweig im Körper, gibt es den Hinweis:

```fuga finding=W-HINWEIS-13@1 value=0,2,2,4,4,4
(defop szene [(t Int)] -> Int (every-when (entered?) t))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4)
    (if (< 1 t) (szene t) 0)))
```

```fuga clean value=1,1,1,4,4,4
(defop szene [(t Int)] -> Int (every-when (entered?) t))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (szene t)))
```

Der bloße Name eines Operators, der liest, liest dort, wo er steht ([[FN-16]]); steht er in der Bedingung in einem Zweig, ist es dessen Bit, und es gibt den Hinweis:

```fuga finding=W-HINWEIS-13@4 value=1,2,3,4
(defop frisch [] -> Bool (entered?))
(defop wende [(g (Fn [] Bool))] -> Bool (g))
(let [t (+ (prev t 0) 1)]
  (reset-when true (every-when (if (< 0 t) (wende frisch) false) t)))
```

Das Bit eines Elements ist Zustand im Körper des `for-each` ([[EACH-39]]), also im Körper des Resets, und es gibt den Hinweis. Mit dem Cue in Tick 2 ist jedes Element wieder neu:

```fuga finding=W-HINWEIS-13@4 value=[2|3],[2|3],[4|5],[4|5]
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (for-each [x [1 2]]
      (every-when (entered?) (+ x t)))))
```

Was das Muster einer Gruppe in einem `states` bindet, ist ein Teil von dessen Zustand ([[STATES-09]]), und der steht hier im Körper:

```fuga finding=W-HINWEIS-13@6 value=0,1,1,0
(defenum Z (A) (C Int))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4)
    (match (states (A)
             ((A) (to (C 1) :when true))
             ((C v) (to (A) :when (every-when (= v 2) (> t 5)))))
      ((A) 0) ((C v) v))))
```

Was das Muster hinter `:on` bindet, kommt aus den Events, hier von außen; es bleibt bei dem Fehler, dass dort kein Zustand steht ([[STATES-25]]):

```fuga finding=E-REIN-01@7
(defenum Z (A) (C Int))
(defenum T (Go Int))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go 2) -> op))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4)
    (match (states (A) :events (port pult op)
             ((A) (to (C 1) :on (Go v) :when (every-when (= v 2) (> t 5)))))
      ((A) 0) ((C v) v))))
```
