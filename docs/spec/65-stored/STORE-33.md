---
type: rule
id: STORE-33
title: "Der erste Tick nach einem Neustart"
status: decided
decisions:
  - "[[ADR-0183]]"
implementation: "`begin` mit `first_from` in [[65-stored]], gerufen von `restart`"
---
# STORE-33 Der erste Tick nach einem Neustart

> Beginnt eine Island nach einem Neustart neu, ist ihr erster Tick der erste ihres Takts, der mit dem Neustart oder später beginnt.

Satz 5 von [[ADR-0183]]. Die Zeit der Show läuft über einen Neustart weiter ([[STORE-23]]), und der k-te Tick einer Island beginnt k Schritte nach ihrem Anfang ([[ISLAND-01]]). So bleibt eine Island im Takt des Tons mit ihm gleich, und die Zeit ihrer Ticks hängt nicht daran, wann der Rechner wieder hochkam. Bis zu ihrem ersten Tick liest `main` das `:init` ihrer Ports.

Der Neustart nach Tick 4 von `main` liegt hier bei 4/60 s. Mit `:tick 20` beginnt der nächste Tick von `a` bei 6/60 s, und `main` liest ihn in ihrem Tick danach:

```fuga clean value=0,1,1,1,0,0,0,1,1,1,2
(defisland a :tick 20
  :out [(o Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> o)))
(port a o)
;; === restart 4
```

Eine Island, die wieder aufnimmt, rechnet daneben weiter, als hätte sie nicht angehalten ([[STORE-23]]):

```fuga clean value=[0|0],[1|1],[2|1],[3|1],[0|0],[5|0],[6|0],[7|1]
(defisland a :tick 60 :resume true :out [(n Int :init 0)]
  (send (let [k (+ (prev k 0) 1)] k) -> n))
(defisland b :tick 20 :out [(n Int :init 0)]
  (send (let [k (+ (prev k 0) 1)] k) -> n))
[(port a n) (port b n)]
;; === restart 4
```

Liest `b` die Zeit der Show, liegt sein erster Tick nach dem Neustart bei 6/60 s, also bei 100 ms, nicht bei null:

```fuga clean value=-1,0,0,0,-1,-1,-1,100
(defisland b :tick 20 :out [(ms Int :init -1)]
  (send (round-int (* 1000.0 (seconds now))) -> ms))
(port b ms)
;; === restart 4
```
