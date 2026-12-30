---
type: rule
id: INCR-41
title: "Wann zwei Pools bitweise derselbe Wert sind"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "`Pool` in [[48-for-each]]: Was er als Text schreibt, ist, was zählt"
---
# INCR-41 Wann zwei Pools bitweise derselbe Wert sind

> Zwei Pools sind bitweise derselbe Wert, wenn jeder Platz in beiden dasselbe zeigt und gleich oft belegt worden ist, ihre Elemente in derselben Reihenfolge hineinkamen und ihr `:overflow` dasselbe ist.

Die Antwort auf #642 ([[ADR-0168]]). Ein Pool hält mehr, als er zeigt: wie oft jeder Platz belegt wurde ([[COLL-24]]), welcher am längsten belegt ist ([[COLL-26]]) und was er tut, wenn er voll ist ([[COLL-25]]). Bekommt ein Platz denselben Wert noch einmal, sieht ein `for-each` darüber dort ein neues Element und beginnt es von vorn ([[EACH-14]], [[COLL-24]]). Darum ist der Pool dann ein anderer Wert ([[INCR-10]], [[STATE-06]]).

Jeder Schlag legt einen Funken in einen Pool mit einem Platz, und jedes Mal ist es dieselbe Zahl. Gezeigt wird immer `<1>`, und doch ist der Pool in jedem Tick ein anderer:

```fuga clean value=false,true,true
(let [p (append (prev p (pool Int :capacity 1 :domain :cpu :overflow :ring)) [1])]
  (changed? p))
```

Ohne neuen Funken bleibt er derselbe:

```fuga clean value=false,false,false
(let [p (prev p (append (pool Int :capacity 1 :domain :cpu) [1]))]
  (changed? p))
```

Der `for-each` über dem ersten zählt darum nie weiter, der über dem zweiten schon:

```fuga clean value=<1>,<1>,<1>
(let [p (append (prev p (pool Int :capacity 1 :domain :cpu :overflow :ring)) [1])]
  (for-each [x p] (let [n (+ (prev n 0) x)] n)))
```

```fuga clean value=<1>,<2>,<3>
(let [p (prev p (append (pool Int :capacity 1 :domain :cpu) [1]))]
  (for-each [x p] (let [n (+ (prev n 0) x)] n)))
```

`a` und `b` zeigen beide `<1|2>`, jeder Platz ist zweimal belegt worden, und die `1` kam vor der `2` hinein; nur was davor geschah, ist nicht dasselbe. Davon sieht kein Programm etwas, und es ist derselbe Wert:

```fuga clean value=false,false
(let [t    (+ (prev t 0) 1)
      leer (pool Int :capacity 2 :domain :cpu)
      a    (append (filter (append leer [1 2]) (fn [x] false)) [1 2])
      b    (append (filter (append (append (filter (append leer [1]) (fn [x] false)) [1]) [2])
                           (fn [x] (= x 1)))
                   [2])]
  (changed? (if (= t 1) a b)))
```

Hier ist jeder Platz gleich oft belegt worden, aber in `c` kam die `1` zuerst hinein und in `d` die `2`. Ein voller Ring ersetzte also nicht denselben Platz ([[COLL-26]]):

```fuga clean value=false,true
(let [t    (+ (prev t 0) 1)
      leer (pool Int :capacity 2 :domain :cpu)
      c    (append (filter (append leer [1 2]) (fn [x] false)) [1 2])
      d    (append (filter (append (filter (append leer [1 2]) (fn [x] (= x 1))) [2]) (fn [x] (= x 2))) [1])]
  (changed? (if (= t 1) c d)))
```

Auch wo nur `:overflow` ein anderes ist:

```fuga clean value=false,true
(let [t (+ (prev t 0) 1)]
  (changed? (if (= t 1)
              (pool Int :capacity 2 :domain :cpu)
              (pool Int :capacity 2 :domain :cpu :overflow :ring))))
```

Es zählt jeder Platz, der da ist. Hier nimmt der Swap `q` einen Platz, der einmal belegt worden ist; der Pool, der bleibt, ist derselbe Wert wie `r`, das nie einen zweiten hatte. Kommt der Platz mit einem späteren Swap wieder, beginnt ein Element dort trotzdem neu ([[SWAP-31]]):

```fuga clean value=[2|0],[2|0],[1|0],[1|0],[1|0]
(let [t (+ (prev t 0) 1)
      q (append (prev q (pool Int :capacity 2 :domain :cpu)) (if (= t 1) [1 1] []))
      r (append (pool Int :capacity 1 :domain :cpu) [1])]
  [(count q) 0])
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)
      q (append (prev q (pool Int :capacity 1 :domain :cpu)) (if (= t 1) [1 1] []))
      r (append (pool Int :capacity 1 :domain :cpu) [1])]
  [(count q) (if (changed? (if (= (mod t 2) 0) q r)) 1 0)])
```
