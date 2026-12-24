---
type: rule
id: FAIL-37
title: "Hinweis: Hier kann etwas scheitern, und dann bleibt etwas stehen"
status: decided
diagnostic: W-HINWEIS-30
decisions:
  - "[[ADR-0125]]"
---
# FAIL-37 Hinweis: Hier kann etwas scheitern, und dann bleibt etwas stehen

> Kann an einer Stelle etwas scheitern, ein Aufruf ([[FAIL-34]]) oder die Verknüpfung zweier Raster, deren Größe erst zur Laufzeit feststeht, und bliebe dann eine Zelle, eine Wirkung, ein Ausgang oder ein Port ohne Wert, gibt `check` dort einen Hinweis und nennt, was ohne Wert bliebe.

Satz S10a zu P10 ([[ADR-0125]]), aus `ne-abschluss.md` 5.2a, „`check` dazu“. Er steht an der Stelle, die scheitern kann, und nicht dort, wo etwas stehen bleibt:

```fuga finding=W-HINWEIS-30@2 value=1,2,3 effects=2->p,-,-
(let [i (+ (prev i 0) 1)]
  (send (at! [1 2] i) -> p)
  i)
```

Der Wert von `main` ist nur ein Blick auf das Programm ([[TICK-01]]); fehlt er, bleibt nichts stehen:

```fuga clean value=2
(let [x (at! [1 2] 1)] x)
```

Gefangen ist es kein Hinweis mehr:

```fuga clean value=1,2,3 effects=2->p,0->p,0->p
(let [i (+ (prev i 0) 1)]
  (send (try (at! [1 2] i) :else 0) -> p)
  i)
```

Eine Zelle behält ihren alten Wert, auch wenn weiter unten ein `try` fängt:

```fuga finding=W-HINWEIS-30@2 value=2,0,0
(let [t (+ (prev t 0) 1)
      z (+ (prev z 0) (at! [1 2] t))]
  (try z :else 0))
```

Der Hinweis nennt alles, was stehen bliebe, in der Folge des Textes, auch den Zustand, der hinter einer fehlenden Bedingung nicht läuft ([[FAIL-06]]):

```pycon
>>> p = '(let [t (+ (prev t 0) 1)\n      an (at! [true] t)]\n  (when an\n    (let [n (+ (prev n 0) 1)] (send n -> p))))'
>>> [f.text for f in fails_unseen(gather(read(p)))]
['hier kann etwas scheitern (at! in Zeile 2); dann bleibt ohne neuen Wert: die Zelle n, die Wirkung an p']
```

In einem `defop` nennt er, was der Körper selbst hält. Was mit seinem Ergebnis geschieht, steht am Aufruf, der dann selbst scheitern kann:

```fuga finding=W-HINWEIS-30@4 value=(),_ effects=1->p,-
(defop lies [(i Int)] -> Int
  (at! [1] i))
(let [t (+ (prev t -1) 1)]
  (send (lies t) -> p))
```

Zwei Raster, von denen der Text nicht zeigt, dass sie gleich groß sind, können an ihrer Größe scheitern ([[RASTER-24]]). Der Port bleibt dann stehen:

```fuga finding=W-HINWEIS-30@5 value=_ effects=- size=4x2
(let [k 0.25
      a (generate (rel k) (fn [p] 1.0))
      b (generate (rel 0.5) (fn [p] 1.0))]
  (send
    (+ a b) -> p))
```

Zeigt der Text, dass sie gleich groß sind, auch durch Namen hindurch, gibt es keinen Hinweis. Durch einen Operator, der sich selbst aufruft, folgt ihm `check` nicht:

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (let [q r] q))]
  z)
```

```fuga finding=W-HINWEIS-30@4 value=2x1[2.0;2.0],2x1[3.0;3.0]
(defop weiter [(r (Texture Float)) (n Int)] -> (Texture Float)
  (if (< n 1) r (weiter r (- n 1))))
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (weiter r 1))]
  z)
```

Auch die Zelle eines `prev` ohne Namen behält ihren Wert, und auch aus einem Zweig eines `xfade` kommt keiner:

```fuga finding=W-ZUSTAND-03@1,W-HINWEIS-30@2 value=0,2
(prev
  (at! [1 2] 1) 0)
```

```fuga finding=W-HINWEIS-30@5 value=0.0,1.0,1.0
(defenum Szene (Tag) (Nacht))
(let [t (+ (prev t 0) 1)
      hell (xfade (if (< t 2) (Tag) (Nacht))
             ((Tag) 1.0)
             ((Nacht) (at! [0.5] t)))]
  (prev hell 0.0))
```

Was an einen Parameter `_` geht, braucht niemand ([[FAIL-02]]), außer es ist ein Raster, aus dem der Aufruf seine Größe hat:

```fuga clean value=0,2
(defop zweiter [(_ Int) (x Int)] -> Int x)
(let [y (zweiter (at! [1] 1) 2)] (prev y 0))
```

```fuga clean value=0,2
(let [f (fn [_ x] x)
      y (f (at! [1] 1) 2)]
  (prev y 0))
```

```fuga finding=W-HINWEIS-30@4 value=2x1[1.0;1.0],2x1[1.0;1.0]
(defop zweiter [(_ Float) (x Float)] -> Float x)
(let [r (fill (pixels 2 1) 1.0)
      y (zweiter
          (at! [r] 1) 2.0)]
  (prev y r))
```

Rekursion ist kein Hinweis, obwohl sie an ihrer Grenze scheitern kann ([[PURE-59]]); fast kein Operator kommt je dorthin:

```fuga clean value=() effects=3->p
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(send (tief 3) -> p)
```

## Modell

```python
@rule('FAIL-37')
def fails_unseen(facts):
    places = [(call, what, False) for call, what in failing(facts).values()]
    places += [(n, f'{n.items[0].text} über zwei Raster, deren Größen der Text nicht zeigt', True) for n in loose_sizes(facts)]
    for node, what, outward in places:
        kept = kept_after(node.path, facts, outward=outward)
        if kept:
            yield Finding('W-HINWEIS-30', node.line, f'hier kann etwas scheitern ({what}); dann bleibt ohne neuen Wert: {", ".join(dict.fromkeys(k.name for k in kept))}')
```
