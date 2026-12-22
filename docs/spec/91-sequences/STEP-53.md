---
type: rule
id: STEP-53
title: "Namen und Runden beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`kept_by_sequences` in [[STEP-43]]"
---
# STEP-53 Namen und Runden beim Swap

> Einen Namen und die Runden eines `repeat :times` übernimmt ein Swap nur, wenn der laufende Schritt auch in der neuen Fassung hinter der Bindung des Namens und in diesem `repeat` steht; sonst sind sie ein Verlust.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 4), zu S35. Der Swap setzt das Warten vor das `repeat`, in dem es stand; dieses kommt erst noch, mit all seinen Runden, und die alte Zahl hat keinen Platz mehr:

```fuga clean effects=1->p,-,1->p,-,2->p,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0333)) (send 2 -> p))
;; === swap 1
(sequence (wait 0.0333) (repeat :times 2 (send 1 -> p) (wait 0.0)) (send 2 -> p))
```

```fuga clean effects=1->p,-,1->p,1->p,2->p,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0333)) (send 2 -> p))
;; === swap 1 confirm
(sequence (wait 0.0333) (repeat :times 2 (send 1 -> p) (wait 0.0)) (send 2 -> p))
```

Ebenso ein Name, dessen `let` der Ablauf nach dem Swap noch vor sich hat; mit der Bestätigung bleibt der Ablauf, wo er war, und rechnet den Namen, wenn er ankommt:

```fuga clean effects=-,-,-,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (let [x n] (wait 0.05) (send x -> p))))
;; === swap 1
(let [n (+ (prev n -1) 1)]
  (sequence (wait 0.05) (let [x n] (wait 0.0) (send x -> p))))
```

```fuga clean effects=-,-,-,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (let [x n] (wait 0.05) (send x -> p))))
;; === swap 1 confirm
(let [n (+ (prev n -1) 1)]
  (sequence (wait 0.05) (let [x n] (wait 0.0) (send x -> p))))
```

Steht der laufende Schritt in demselben `let`, aber vor der Bindung, ist es dasselbe:

```fuga clean effects=-,-,-,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (let [x n] (wait 0.05) (send x -> p))))
;; === swap 1
(let [n (+ (prev n -1) 1)]
  (sequence (let [_ (wait 0.05) x n] (wait 0.0) (send x -> p))))
```

```fuga clean effects=-,-,-,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (let [x n] (wait 0.05) (send x -> p))))
;; === swap 1 confirm
(let [n (+ (prev n -1) 1)]
  (sequence (let [_ (wait 0.05) x n] (wait 0.0) (send x -> p))))
```
