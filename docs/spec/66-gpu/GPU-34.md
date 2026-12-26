---
type: rule
id: GPU-34
title: "fold über einen GPU-Pool"
status: decided
diagnostic: E-GPU-09
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-34 fold über einen GPU-Pool

> Ein `fold` über einen GPU-Pool ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`fold` über einen GPU-Pool“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 9 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-09`; der Ausweg ist ein Aggregat oder `:domain :cpu` (F58). Im Dokument liest der Delegate `p.pos.x`; hier hält der Pool Zahlen:

```fuga finding=E-GPU-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (fold 0.0 ps (fn [acc p] (+ acc p))))
```

```fuga clean value=gpu[3.0]
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (sum (for-each [p ps] p)))
```

Auch ein Pool, den ein Operator über einen Parameter bekommt, ist einer. Der Fehler steht am `fold`, wie der zum `:key` am `for-each` steht ([[COLL-19]]):

```fuga finding=E-GPU-09@1
(let [f (fn [xs] (fold 0.0 xs (fn [acc p] (+ acc p))))]
  (readback (sum (for-each [p (pool Float :capacity 2)] p)) (f (pool Float :capacity 2))))
```

```fuga clean value=3.0
(let [f (fn [xs] (fold 0.0 xs (fn [acc p] (+ acc p))))]
  (f (pool Float :capacity 2 :domain :cpu :init (fn [i] 1.5))))
```

Kann ein Loch noch einen Pool auf der CPU bringen, gibt es keinen Befund ([[FIND-17]]); in den beiden ersten Programmen steht es an seiner Stelle, im dritten bringt es der Aufruf:

```fuga clean unfinished=2 value=_
(let [g (pool Int :capacity 2)
      xs _
      ys (if true xs g)]
  (fold 0 xs (fn [a x] (+ a x))))
```

```fuga clean unfinished=2 value=_
(let [g (pool Int :capacity 2)]
  (fold 0 (prev g _) (fn [a x] (+ a x))))
```

```fuga clean unfinished=3 value=_
(let [g (pool Int :capacity 2)
      f (fn [xs] (let [a (if true xs g)] (fold 0 xs (fn [a x] (+ a x)))))]
  (f _))
```

Ein Loch, dessen Inhalt hier nicht ankommt, ändert nichts, und was auch immer hineinkommt, der Fehler bleibt ([[FIND-18]]):

```fuga finding=E-GPU-09@2 unfinished=1
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (pool Int :capacity 2)))
```

```fuga finding=E-GPU-09@2 unfinished=1,3,4,4
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))
      zahl _]
  (+ zahl _ (f (append (pool Int :capacity 2) [_]))))
```

Ein `_`, das ein Muster oder ein Name ist, ist kein Loch:

```fuga finding=E-GPU-09@3 unfinished=1
(let [h _
      gib (fn [_] (match (Some (pool Int :capacity 2)) ((Some p) (do p)) (_ (pool Int :capacity 3))))
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (gib 1)))
```

```fuga finding=E-GPU-09@2 unfinished=1
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (for-each [_ (pool Int :capacity 2)] 1)))
```

Ruft ein zweiter Aufruf die Funktion mit dem Loch auf, kommt er dort an:

```fuga clean unfinished=1 value=_
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (+ (f (pool Int :capacity 2)) (f h)))
```

Ebenso durch einen Operator, der sein Argument weitergibt, und aus dem Ergebnis eines Aufrufs:

```fuga clean unfinished=5 value=0
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))
      g (fn [ys] (f ys))
      h (fn [n] (if n
        (pool Int :capacity 2)
        _))]
  (g (h true)))
```

Auch in einem `defop` steht es, wo es ankommen kann, und hinter einem Operator, der noch fehlt:

```fuga finding=E-GPU-09@4 unfinished=2
(defop gib [(x t)] -> t x)
(defop leer [(x t)] -> t _)
(let [k (leer 1)
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (gib (pool Int :capacity 2))))
```

```fuga clean unfinished=1 value=_
(defop leer [(x t)] -> t _)
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (leer (pool Int :capacity 2))))
```

```fuga clean unfinished=2 value=_
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (+ (f (pool Int :capacity 2)) (f (_ 1))))
```

Geht ein `fn` an einen Operator, der ihn aufruft, verfolgt der Prüfer nicht, was er bekommt, und ein Loch kann es sein:

```fuga clean unfinished=2 value=_
(let [g (pool Int :capacity 2)]
  (count (iterate g 2 (fn [s i] (if (= 0 (fold 0 s (fn [a x] (+ a x)))) _ s)))))
```

## Modell

```python
@rule('GPU-34')
def fold_on_the_gpu(facts):
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'fold' and len(node.items) == 4 and pool_kind(node.items[2], facts) == 'gpu-pool':
            yield Finding('E-GPU-09', node.line, 'fold über einen Pool auf der GPU; ein Aggregat oder :domain :cpu')
```
