---
type: rule
id: BYPASS-08
title: "Beim Zuordnen nicht mitgelesen"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`masked` und `by_text` in [[SWAP-05]]"
---
# BYPASS-08 Beim Zuordnen nicht mitgelesen

> Für die Zuordnung eines Swaps zählt ein `bypass` nicht zum Text eines Aufrufs oder einer Form.

Satz S8 ([[ADR-0132]]), eine Ausnahme von [[SWAP-05]] und [[SWAP-19]]; er kam mit einem Nachtrag in das Dokument des Pakets, der Bau hat ihn gebraucht. [[SWAP-05]] und [[SWAP-19]] ordnen, was sonst nur eine Nummer unterscheidet, erst über den unveränderten Text zu und dann über die Reihenfolge. Zählte ein `bypass` dabei mit, sähe ein Aufruf mit einem überbrückten Argument geändert aus, und sein gleich geschriebener Nachbar bekäme seinen Zustand. Hier klingen zwei Aufrufe von `hall` mit 8 und 16 aus, und der Wert ist ihr Unterschied. Der Swap legt ein `bypass` um das Argument des ersten, und jeder behält seinen Zustand; mitgelesen gäbe Tick 3 die 2.0 statt der -2.0:

```fuga clean value=-8.0,-4.0,-2.0,-1.0
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (- (hall (* ton 1.0)) (hall (* ton 2.0))))
;; === swap 2
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (- (hall (bypass false (* ton 1.0))) (hall (* ton 2.0))))
```

Ebenso bei Formen, hier zwei `prev` ohne Namen ([[PREV-05]]); mit den vertauschten Zellen gäbe Tick 3 die 20:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@2,W-ZUSTAND-03@5,W-ZUSTAND-03@5 value=0,-10,-20,-30
(let [t (+ (prev t 0) 1)]
  (- (prev (* t 10) 0) (prev (* t 20) 0)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (- (prev (bypass false (* t 10)) 0) (prev (* t 20) 0)))
```

Auch das Bit eines `bypass` findet der Swap nicht über das `bypass`, sondern über den Aufruf, um den es steht ([[BYPASS-06]]). Im Beispiel verschwindet das erste von zwei. Der Aufruf im zweiten ist über seinen Text wiederzufinden und tritt nicht ein; über die Reihenfolge der `bypass` bekäme es das Bit des ersten, dessen Aufruf überbrückt war:

```fuga clean value=102,2,2,2
(let [t (+ (prev t 0) 1)]
  (+ (bypass true (+ 1 (if (entered?) 10 0)))
     (bypass (= t 9) (+ 1 (if (entered?) 100 0)))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (+ (+ 1 (if (entered?) 10 0))
     (bypass (= t 9) (+ 1 (if (entered?) 100 0)))))
```

Der Satz gilt für die Zuordnung. Ob ein Swap den Körper eines `every-when` geändert hat, sagt [[EVERY-20]], und dort zählt ein `bypass` wie jeder andere Code: Ein reiner Körper läuft einmal, wenn eines dazukommt oder umschaltet ([[EVERY-16]]).

Hier hält der Körper die 2 aus Tick 1; nach dem Swap läuft er in Tick 4 und gibt überbrückt `t`:

```fuga clean value=2,2,2,4,4
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (* t 2)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (bypass true (* t 2))))
```
