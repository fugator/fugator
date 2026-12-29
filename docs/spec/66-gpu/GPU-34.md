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

Auch nicht als Argument, das der Aufruf nicht weitergibt, und nicht als Zahl neben einer Liste von Pools:

```fuga finding=E-GPU-09@2 unfinished=2
(let [erst (fn [a b] a)]
  (fold 0 (erst (pool Int :capacity 2) _) (fn [a x] (+ a x))))
```

```fuga finding=E-GPU-09@1 unfinished=1
(fold 0 (at! [(pool Int :capacity 2)] _) (fn [a x] (+ a x)))
```

Ebenso nicht der Fall eines eigenen Enums, der neben dem Pool steht:

```fuga finding=E-GPU-09@4 unfinished=2
(defenum Farbe (Rot) (Blau))
(let [h _
      q (pair (pool Int :capacity 2) (Rot))]
  (fold 0 q.first (fn [a x] (+ a x))))
```

Auch nicht, wenn es neben dem Wert steht: in den Bindungen eines `let`, als das, was `append` anhängt, im Zweig ohne Pool oder neben einem Parameter mit Vorgabe:

```fuga finding=E-GPU-09@1 unfinished=2
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (let [h _] (pool Int :capacity 2))))
```

```fuga finding=E-GPU-09@1 unfinished=2
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (append (pool Int :capacity 2) _)))
```

```fuga finding=E-GPU-09@2 unfinished=3
(match (Some (pool Int :capacity 2))
  ((Some p) (fold 0 p (fn [a x] (+ a x))))
  ((None) _))
```

```fuga finding=E-GPU-09@4 unfinished=3
(defop wahl [(a t) :o (o (Option t) :default (None))] -> t
  (match o ((Some p) p) ((None) a)))
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (wahl (pool Int :capacity 2))))
```

Das gilt auch durch eine Zelle, die sich selbst liest, und durch das Muster eines `xfade`:

```fuga finding=E-GPU-09@2 unfinished=1
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))
      g (prev g (pool Int :capacity 2))]
  (f g))
```

```fuga finding=E-GPU-09@4 unfinished=1
(let [h _
      z (Some (pool Int :capacity 2))]
  (xfade z :time 1.0
    ((Some p) (float (fold 0 p (fn [a x] (+ a x)))))
    ((None) 0.0)))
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

Ruft ein zweiter Aufruf die Funktion mit dem Loch auf, kommt es dort an. Der Prüfer fragt, was der Name `xs` halten kann, und hält die Aufrufe nicht auseinander; darum sagt er hier nichts, auch wenn der erste ein Fehler bleibt:

```fuga clean unfinished=1 value=_
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (+ (f (pool Int :capacity 2)) (f h)))
```

Auch durch einen Port von `main` kann es ankommen, denn was dort liegt, sagt ein `send`:

```fuga clean unfinished=1 open=signatures
(send (Some _) -> p)
(let [g (pool Int :capacity 2)]
  (match (port main p :init (if true (None) (Some g)))
    ((Some q) (fold 0 q (fn [a x] (+ a x))))
    ((None) 0)))
```

Ebenso durch eine Funktion, die ihr Argument weitergibt, und aus dem Ergebnis eines Aufrufs:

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

```fuga clean unfinished=1 value=_
(defop oder [(a t) :b (b t :default _)] -> t b)
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (oder (pool Int :capacity 2))))
```

Ebenso durch jeden Zweig, als Anfang eines `append` und aus dem Aufruf eines Lochs, das einen Namen hat:

```fuga clean unfinished=2 value=_
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (if true _ (pool Int :capacity 2))))
```

```fuga clean unfinished=2 value=_
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (match (Some 1) ((Some n) _) ((None) (pool Int :capacity 2)))))
```

```fuga clean unfinished=2 value=_
(let [f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (f (append (if true _ (pool Int :capacity 2)) [1])))
```

```fuga clean unfinished=1 value=_
(let [h _
      f (fn [xs] (fold 0 xs (fn [a x] (+ a x))))]
  (+ (f (pool Int :capacity 2)) (f (h 1))))
```

Ebenso als Element einer Liste, durch den Zustand eines `states` und in einem `fn`, den erst das Loch aufruft:

```fuga clean unfinished=2 value=_
(let [g (pool Int :capacity 2)
      h _]
  (fold 0 (at! (append [g] [h]) 1) (fn [a x] (+ a x))))
```

```fuga clean unfinished=2 value=1
(let [g (pool Int :capacity 2)
      h _
      z (states (Some h)
          ((Some p) (to (None) :when (= 0 (fold 0 p (fn [a x] (+ a x))))))
          ((None) (to (Some g) :after 1.0)))]
  1)
```

```fuga clean unfinished=3 value=_
(let [g (pool Int :capacity 2)
      f (fn [xs] (if true (fold 0 xs (fn [a x] (+ a x))) (count (if true xs g))))]
  _)
```

Geht ein `fn` an einen Operator, der ihn aufruft, verfolgt der Prüfer nicht, was er bekommt, und ein Loch kann es sein:

```fuga clean unfinished=2 value=_
(let [g (pool Int :capacity 2)]
  (count (iterate g 2 (fn [s i] (if (= 0 (fold 0 s (fn [a x] (+ a x)))) _ s)))))
```

Woher ein Eingang einer Island seinen Wert hat, verfolgt er auch nicht; ein Loch irgendwo im Programm ändert daran nichts:

```fuga finding=W-HINWEIS-30@2 unfinished=3 value=_
(defisland a :tick 60 :in [(n Int :init 0)] :out [(m Int :init 0)]
  (send (sum (at! [(pool Int :capacity 2 :domain :cpu)] n)) -> m))
_
```

```fuga clean unfinished=3 open=island-rasters
(defisland a :tick 60 :in [(n (Option Int) :init (None))] :out [(m Int :init 0)]
  (send (let [q (pair (pool Int :capacity 2) n)] (fold 0 q.first (fn [a x] (+ a x)))) -> m))
_
```

## Modell

```python
@rule('GPU-34')
def fold_on_the_gpu(facts):
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'fold' and len(node.items) == 4 and pool_kind(node.items[2], facts) == 'gpu-pool':
            yield Finding('E-GPU-09', node.line, 'fold über einen Pool auf der GPU; ein Aggregat oder :domain :cpu')
```
