---
type: rule
id: COLL-56
title: "Kein Hinweis, wenn je Element etwas stehen bleibt"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-56 Kein Hinweis, wenn je Element etwas stehen bleibt

> `:key` ohne Zustand im Körper gibt `W-HINWEIS-01`, außer im Körper bleibt etwas je Element stehen.

Der erste Satz von Z4 ([[ADR-0052]]), nach dem Nachtrag vom 03.12.2026 zu kern 9.3: „W05 gilt nicht, wenn im Körper etwas je Element stehen bleibt.“ Stehen bleibt, was nicht klein ist (kern 7 Nr. 14 und 15); auf der CPU ist nichts klein, was über eine Sammlung läuft. Hier läuft im Körper ein `fold` über eine Sammlung; sein Wert bleibt je Element stehen, und der Satz verlangt keinen Hinweis. Der zweite Satz von Z4 sagte, dass das Modell dort anhält, bis es „klein“ kennt; seit [[ADR-0085]] leitet das Modell „klein“ ab ([[INCR-18]]):

```fuga clean value=[0|1]
(for-each [x [1 2] :key x]
  (fold 0 (range x) (fn [a i] (+ a i))))
```

Ebenso `take` aus der Bibliothek ([[INCR-17]]):

```fuga clean value=[[1]|[1|2]]
(let [xs [1 2 3]] (for-each [x [1 2] :key x] (take xs x)))
```

Ebenso steht die Stimme eines `audio` je Element: Ohne `:key` spränge sie, wenn ein anderes geht ([[MEDIA-09]]).

Ohne `:key` gibt es den Hinweis nicht:

```fuga clean value=[0|1]
(for-each [x [1 2]]
  (fold 0 (range x) (fn [a i] (+ a i))))
```

Ohne Zustand im Körper, und wo im Körper nichts steht, das nicht klein ist, gibt `check` den Hinweis `W-HINWEIS-01` (dieses und das übernächste Beispiel kamen mit [[ADR-0080]] von [[COLL-55]], das danach mit [[ADR-0085]] vom Kasten `smallness` in [[64-collections]]):

```fuga finding=W-HINWEIS-01@1 value=[2|4]
(for-each [x [1 2] :key x] (* x 2))
```

```fuga finding=W-HINWEIS-01@1 value=[2|3]
(for-each [x [1 2] :key x] (+ x 1))
```

Ob etwas je Element stehen bleibt, sieht der Prüfer auch im Körper eines Operators, den der Körper aufruft ([[INCR-18]]):

```fuga clean value=[0|1]
(defop summe [(k Int)] -> Int (fold 0 (range k) (fn [a i] (+ a i))))
(for-each [x [1 2] :key x] (summe x))
```

Auch dann, wenn daneben ein Bild den Operator aufruft, in dem dieselbe Schleife klein ist ([[INCR-15]]):

```fuga clean size=2x1 value=2x1[3.0;4.0]
(defop summe [(k Int)] -> Int (iterate k 3 (fn [a i] (+ a i))))
(let [ys (for-each [x [1 2] :key x] (summe x))]
  (generate (rel 1.0) (fn [p] (float (summe p.px.x)))))
```

Mit Zustand im Körper gibt es keinen Hinweis:

```fuga clean value=[0|0],[1|2]
(for-each [x [1 2] :key x] (prev x 0))
```

Steht im Körper etwas, das falsch geschrieben ist, sagt der Prüfer nicht, dass Zustand fehlt; vielleicht steht er dort ([[FIND-12]]):

```fuga finding=E-FORM-03@2
(for-each [x [5 6] :key x]
  (let [a] (prev x 0)))
```

```fuga finding=E-ZUSTAND-02@2
(for-each [x [5 6] :key x]
  (let [n (+ (prev n) x)] n))
```

Ebenso, wo der Körper einen Operator aufruft, in dem etwas steht, das das Modell nicht kennt. Ob es klein ist, weiß es nicht, und es gibt keinen Hinweis ([[INCR-18]]):

```fuga clean open=library
(defop g [(x Int)] -> Int (punkte x))
(for-each [x [1 2] :key x] (g x))
```

Ebenso, wo der Körper mit einem eigenen Rechenzeichen rechnet, dessen `defop` falsch geschrieben ist ([[FIND-12]]) oder das das Modell nicht liest ([[84-own-signs]]):

```fuga finding=E-FORM-03@2
(defrecord V (x Float))
(defop + [(a V) (b)] -> V (V :x (+ a.x b.x)))
(for-each [x [1 2] :key x] (+ (V :x 1.0) (V :x 2.0)))
```

```fuga clean open=options
(defrecord V (x Float))
(defop + [(a V) (b V)] -> V :gpu (V :x (+ a.x (sum [b.x]))))
(for-each [x [1 2] :key x] (+ (V :x 1.0) (V :x 2.0)))
```

Ebenso, wo das falsch Geschriebene im Körper eines Operators, einer Methode oder eines `fn` steht, die der Körper aufruft:

```fuga finding=E-FORM-03@1
(defop g [(x Int)] -> Int (let [a] x))
(for-each [x [1 2] :key x] (g x))
```

```fuga finding=E-FORM-03@2
(definterface Wert [t] (wert [(a t)] -> t))
(instance Wert Int (wert [a] (let [b] a)))
(for-each [x [1 2] :key x] (wert x))
```

```fuga finding=E-FORM-03@1
(let [f (fn [k] (let [a] k))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga finding=E-FORM-03@1
(let [f (fn [k] (let [a] k))
      g f]
  (for-each [x [1 2] :key x] (g x)))
```

```fuga finding=E-FORM-03@2
(defrecord V (x Float))
(defop + [(a V) (b)] -> V (V :x (+ a.x b.x)))
(defop g [(x Int)] -> V (+ (V :x 1.0) (V :x 2.0)))
(for-each [x [1 2] :key x] (g x))
```

Was nur die Sammlung oder das `:key` aufruft, ändert am Körper nichts, und der Hinweis kommt:

```fuga finding=E-FORM-02@1,W-HINWEIS-01@2
(defop g [] -> (List Int) (if true))
(for-each [x (g) :key x] x)
```

```fuga finding=E-FORM-02@1,W-HINWEIS-01@2
(defop g [(y Int)] -> Int (if true))
(for-each [x [1 2] :key (g x)] x)
```

Bindet der Körper den Namen einer falsch geschriebenen Definition selbst, meint er nicht sie, und der Hinweis kommt:

```fuga finding=E-FORM-03@1,W-HINWEIS-01@2
(defop h [(x)] -> Int x)
(for-each [x [1 2] :key x] (let [h 3] (+ h x)))
```

## Modell

Ob etwas je Element stehen bleibt, sagt [[71-incremental]] über die Liste `STANDING` in [[64-collections]] ([[INCR-18]]). Der Code kam mit [[ADR-0080]] von [[COLL-55]]; seit [[ADR-0085]] gibt er den Hinweis, statt anzuhalten.

```python
@rule('COLL-56')
def key_without_state(facts):
    for node in facts.notes.get('for-eachs', []):
        with place(facts):
            if ':key' in each_parts(node)[1] and not lasts_per_element(node, facts) and not any(stands(node, facts) for stands in STANDING):
                yield Finding('W-HINWEIS-01', node.line, 'der Körper hat keinen Zustand, und nichts bleibt je Element stehen; :key ändert hier nichts')
```
