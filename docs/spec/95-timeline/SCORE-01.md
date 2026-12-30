---
type: rule
id: SCORE-01
title: "Die Partitur"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "die Klasse `Score` in [[95-timeline]]; dass sie keine feste Größe hat, weiß `unfixed` in [[54-types]]"
---
# SCORE-01 Die Partitur

> Eine Partitur ist ein unveränderlicher Wert aus Clips.

Karte 3 des Pakets ([[ADR-0195]]): „Ja, in der Bibliothek“. Ein Programm schreibt sie mit, spielt sie und ändert sie; gehalten wird sie von einem `prev` oder einem `Stored`, das im Programm steht, denn keine ihrer Formen hat Zustand. Keine Form ändert eine Partitur; `edit` gibt eine neue, und die alte ist, wie sie war:

```fuga clean value=[2|1]
(let [a (score [(clip 1 (seconds 0)) (clip 2 (seconds 4))])
      b (edit a [(Remove 0)])]
  [(count (clips a)) (count (clips b))])
```

Wie eine Animation ([[ANIM-01]]) hat sie keine feste Größe. Ein `if` kann zwei verschieden lange geben, ein Pool trägt keine ([[COLL-15]]):

```fuga clean value=1,2
(let [n (+ (prev n 0) 1)
      s (if (= n 1) (score [(clip 1 (seconds 0))]) (score [(clip 1 (seconds 0)) (clip 2 (seconds 4))]))]
  (count (clips s)))
```

```fuga finding=E-TYP-09@1
(count (pool (Score Int) :capacity 2 :domain :cpu))
```
