---
type: rule
id: GPU-70
title: "Ein Listenfeld über bounded"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "`field_on_the_gpu` in [[GPU-28]] meldet eine Liste unter `bounded` nicht"
---
# GPU-70 Ein Listenfeld über bounded

> Eine Liste in einem Feld eines Records ist in einem GPU-Körper über `(bounded r.f n)` lesbar; `E-GPU-03` ist es nur, wo der Körper das Feld ohne `bounded` liest.

Satz N7 ([[ADR-0129]]), Karte zu [[NR-85]]. `bounded` gibt der Liste die Grenze, die ein Feld fester Größe von sich aus hat, und woher die Liste kommt, macht für [[GPU-42]] keinen Unterschied. Für diese Stelle geht der Satz [[GPU-28]] vor:

```fuga clean value=2x1[3.0;3.0] size=2x1
(defrecord S (xs (List Float)) (y Float))
(let [s (S :xs [1.0 2.0] :y 1.0)]
  (generate (rel 1.0) (fn [p] (sum (bounded s.xs 4)))))
```

Mehr als `n` Elemente liest der Körper nicht ([[COLL-12]]):

```fuga clean value=2x1[1.0;1.0] size=2x1
(defrecord S (xs (List Float)) (y Float))
(let [s (S :xs [1.0 2.0] :y 1.0)]
  (generate (rel 1.0) (fn [p] (sum (bounded s.xs 1)))))
```

Ohne `bounded` bleibt es ein Fehler, auch neben einem Lesen über `bounded`:

```fuga finding=E-GPU-03@4 size=2x1
(defrecord S (xs (List Float)) (y Float))
(let [s (S :xs [1.0 2.0] :y 1.0)]
  (generate (rel 1.0) (fn [p] (+ (sum (bounded s.xs 4))
                                 (sum s.xs)))))
```

Ebenso das Feld eines Elements, das der Körper selbst über `bounded` liest:

```fuga clean value=2x1[6.0;6.0] size=2x1
(defrecord S (xs (List Float)))
(let [ss [(S :xs [1.0 2.0]) (S :xs [3.0])]]
  (generate (rel 1.0) (fn [p] (sum (for-each [s (bounded ss 4)] (sum (bounded s.xs 4)))))))
```

Der Feldpfad muss dabei ganz unter `bounded` stehen. Er darf durch mehrere Records gehen:

```fuga clean value=2x1[3.0;3.0] size=2x1
(defrecord S (xs (List Float)))
(defrecord T (s S))
(let [t (T :s (S :xs [1.0 2.0]))]
  (generate (rel 1.0) (fn [p] (sum (bounded t.s.xs 4)))))
```

Bindet der Körper erst den inneren Record, liest er dort ein Feld wechselnder Größe ohne `bounded`, denn der Record trägt die Liste ([[GPU-28]]):

```fuga finding=E-GPU-03@4 size=2x1
(defrecord S (xs (List Float)))
(defrecord T (s S))
(let [t (T :s (S :xs [1.0 2.0]))]
  (generate (rel 1.0) (fn [p] (let [s t.s] (sum (bounded s.xs 4))))))
```

Eine Kurve ist keine Liste und geht nicht über `bounded` ([[COLL-12]]):

```fuga finding=E-GPU-03@3,E-TYP-07@3 size=2x1
(defrecord S (k (Curve Vec2)) (y Float))
(let [s (S :k (curve [(vec2 1.0 2.0)]) :y 1.0)]
  (generate (rel 1.0) (fn [p] (sum (for-each [v (bounded s.k 4)] v.x)))))
```
