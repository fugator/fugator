---
type: rule
id: SCORE-13
title: "Wo kein Clip gilt"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_play` in [[SCORE-12]], `laid_in_turn` in [[95-timeline]]"
---
# SCORE-13 Wo kein Clip gilt

> Gilt an `k` kein Clip von `s`, ist `(play s k f :else x)` `x`.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie an einer Spur ([[LINE-45]]).

```fuga clean value=[7.0|1.0|7.0]
(let [s (score [(clip 1.0 (seconds 1) :until (Some (seconds 2)))])]
  (for-each [k [0.0 1.0 2.0]] (play s (seconds k) (fn [x t] x) :else 7.0)))
```

Es ist ein Argument wie jedes andere, rechnet also in jedem Tick, und fehlt sein Wert, fehlt der von `play`, auch wo ein Clip gilt ([[FAIL-02]], wie [[LINE-47]] an einer Spur):

```fuga clean value="leer"
(match (catch (play (score [(clip 1.0 (seconds 0))]) (seconds 1) (fn [x t] x) :else (raise "leer")))
  ((Ok v) "da") ((Err f) f.text))
```

Es steht immer da und gibt denselben Typ wie `f`:

```fuga finding=E-AUFRUF-01@2,E-TYP-09@3
(let [s (score [(clip 1.0 (seconds 0))])
      a (play s (seconds 1) (fn [x t] x))
      b (play s (seconds 1) (fn [x t] x) :else (vec2 0.0 0.0))]
  1)
```
