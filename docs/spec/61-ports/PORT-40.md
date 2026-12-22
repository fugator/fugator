---
type: rule
id: PORT-40
title: "Das :init eines Lesers bei jedem Lesen"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`read_port` in [[PORT-04]] ruft vor der ersten Nachricht bei jedem Lesen `start` auf, das den Startwert des Lesers rechnet; ebenso `control_start` in [[PORT-26]] für ein Control"
---
# PORT-40 Das `:init` eines Lesers bei jedem Lesen

> Vor der ersten Nachricht rechnet ein Leser sein `:init` bei jedem Lesen neu.

Aus F4, Antwort 2 ([[ADR-0099]], ohne Karte; beantwortet [[NR-74]]): Ein Port hält nur, was ihm zugestellt ist. Das `:init` am Leser gilt wie der Startwert eines `prev` ([[PORT-31]]), und der ist „ohne eigenen Zustand“ und wird berechnet, „wenn ein Leser keinen vorigen Wert findet“ ([[PREV-06]]); vor der ersten Nachricht findet ein Port keinen. So hält auch ein `fn`, der einen Port mit `:init` liest, keinen Zustand ([[FN-02]]). „was es zuletzt gelesen hat“ in [[PORT-04]] gilt damit ab der ersten Nachricht.

In allen Beispielen sendet `a` erst in seinem Tick 3, und `main` liest die Nachricht in Tick 4.

Das `:init` liest `(entered?)`, das in Tick 0 von `main` wahr ist und danach falsch ([[ENTER-09]]):

```fuga clean value=true,false,false,false,true
(defisland a :tick 60 :out [(n Bool)]
  (let [t (+ (prev t 0) 1)] (if (< 3 t) (do (send true -> n) 0) 0)))
(port a n :init (entered?))
```

Ein `prev` auf einen Namen, der außen gebunden ist ([[PORT-31]]):

```fuga clean value=0,1,2,3,100
(defisland a :tick 60 :out [(n Int)]
  (let [t (+ (prev t 0) 1)] (if (< 3 t) (do (send 100 -> n) 0) 0)))
(let [k (+ (prev k 0) 1)]
  (port a n :init (prev k 0)))
```

Derselbe Leser in einem `fn`, zweimal mit verschiedenen Argumenten gerufen: Jedes Lesen rechnet sein `:init`, und der `fn` hält nichts:

```fuga clean value=3,3,3,3,200
(defisland a :tick 60 :out [(n Int)]
  (let [t (+ (prev t 0) 1)] (if (< 3 t) (do (send 100 -> n) 0) 0)))
(let [f (fn [x] (port a n :init x))]
  (+ (f 1) (f 2)))
```

Wo das `:init` in jedem Tick dasselbe gibt, merkt man es nicht:

```fuga clean value=60.0,60.0,60.0,60.0,1.0
(defisland a :tick 60 :out [(n Float)]
  (let [t (+ (prev t 0) 1)] (if (< 3 t) (do (send 1.0 -> n) 0) 0)))
(port a n :init tick-rate)
```
