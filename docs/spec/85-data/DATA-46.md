---
type: rule
id: DATA-46
title: "Im GPU-Körper vergleichen, was eine Liste enthält"
status: proposed
diagnostic: E-GPU-03
decisions:
  - "[[ADR-0150]]"
implementation: "`compared_on_the_gpu` in [[DATA-38]]"
---
# DATA-46 Im GPU-Körper vergleichen, was eine Liste enthält

> Vergleicht ein GPU-Körper zwei Werte, in denen eine Liste oder eine Map steckt, ist es `E-GPU-03`.

Satz K7 ([[ADR-0150]]), die Antwort auf [[NR-123]]. Wer zwei Records vergleicht, liest jedes ihrer Felder, und eine Liste in einem Feld liest ein GPU-Körper nur über `bounded` ([[GPU-28]], [[GPU-70]]); am `=` ist dafür kein Platz:

```fuga finding=E-GPU-03@4 size=2x1
(defrecord Spur (nummer Int) (punkte (List Float)))
(derive Eq Spur)
(let [a (Spur :nummer 1 :punkte [0.5]) b (Spur :nummer 1 :punkte [0.5])]
  (generate (rel 1.0) (fn [p] (if (= a b) 1.0 0.0))))
```

Der Ausweg: Man vergleicht davor, auf der CPU, und das `Bool` geht in den Körper:

```fuga clean value=2x1[1.0;1.0] size=2x1
(defrecord Spur (nummer Int) (punkte (List Float)))
(derive Eq Spur)
(let [a (Spur :nummer 1 :punkte [0.5]) b (Spur :nummer 1 :punkte [0.5])
      gleich (= a b)]
  (generate (rel 1.0) (fn [p] (if gleich 1.0 0.0))))
```

Auch in einem Fall, in einem Paar und über ein `:where`, das `Eq` verlangt:

```fuga finding=E-GPU-03@3 size=2x1
(defenum Marke (Mit (punkte (List Int))) (Ohne))
(let [a (Mit [1]) b (Ohne)]
  (generate (rel 1.0) (fn [p] (if (not= a b) 1.0 0.0))))
```

```fuga finding=E-GPU-03@2 size=2x1
(let [xs [(pair 1 [0.5])] x (pair 1 [0.5])]
  (generate (rel 1.0) (fn [p] (if (contains? xs x) 1.0 0.0))))
```

```fuga finding=E-GPU-03@3 size=2x1
(defop gleich [(x t) (y t)] -> Bool :where [(Eq t)] (= x y))
(let [a (Some [0.5]) b (Some [0.5])]
  (generate (rel 1.0) (fn [p] (if (gleich a b) 1.0 0.0))))
```

Auch eine Liste, in der Listen stehen:

```fuga finding=E-GPU-03@2 size=2x1
(let [xs [[1]]]
  (generate (rel 1.0) (fn [p] (if (= xs xs) 1.0 0.0))))
```

In einer Liste von Zahlen steckt keine. Zeigt der Text ihre Länge, vergleicht der Körper sie ([[COLL-66]]), ebenso einen Record ohne Liste:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [xs [0.5 0.25] ys [0.5 0.25]]
  (generate (rel 1.0) (fn [p] (if (= xs ys) 1.0 0.0))))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defrecord Punkt (nummer Int) (x Float))
(derive Eq Punkt)
(let [a (Punkt :nummer 1 :x 0.5)]
  (generate (rel 1.0) (fn [p] (if (= a a) 1.0 0.0))))
```
