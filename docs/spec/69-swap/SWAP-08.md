---
type: rule
id: SWAP-08
title: "Gleiche Stelle"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
---
# SWAP-08 Gleiche Stelle

> Zellen innerhalb eines zugeordneten Körpers: (a) gleiche Stelle.

Aus Schritt 4, Satz 1 ([[ADR-0074]], Satz N39). Die Stelle einer Zelle in einem zugeordneten Körper nennt die Zweige zu ihr, die äußerste Bindung, in deren Ausdruck sie steht, und den Namen ihrer Bindung (N8: „Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name“; [[SWAP-09]]); der Körper eines `let`, eines `reset-when` und eines `every-when` gibt ihr kein eigenes Stück. Die Reihenfolge der Bindungen zählt nicht:

```fuga clean value=11,22,33,44,55,66
(let [a (+ (prev a 0) 1)
      b (+ (prev b 0) 10)]
  (+ a b))
;; === swap 3
(let [b (+ (prev b 0) 10)
      a (+ (prev a 0) 1)]
  (+ a b))
```

Zwei Zellen `n` im Ausdruck zweier Bindungen haben verschiedene Stellen, `[main a n]` und `[main b n]`, und jede findet ihre wieder, auch wenn die Bindungen die Plätze tauschen:

```fuga clean value=11,22,27,36
(let [a (let [n (+ (prev n 0) 1)] n)
      b (let [n (+ (prev n 0) 10)] n)]
  (+ a b))
;; === swap 2
(let [b (let [n (+ (prev n 0) 10)] n)
      a (let [n (+ (prev n 0) 1)] n)]
  (- b a))
```

Die Bindung der Stelle ist die äußerste: Benennt Fassung B die innere Bindung `m` in `k` um, bleibt die Stelle von `n` `[main a n]`:

```fuga clean value=11,22,27,36
(let [a (let [m (let [n (+ (prev n 0) 1)] n)] m)
      b (let [n (+ (prev n 0) 10)] n)]
  (+ a b))
;; === swap 2
(let [a (let [k (let [n (+ (prev n 0) 1)] n)] k)
      b (let [n (+ (prev n 0) 10)] n)]
  (- b a))
```

Eine Zelle ohne eigenen Namen trägt den Namen der Bindung, deren ganzer Wert sie ist ([[SWAP-18]]). Wo derselbe Name an derselben Stelle zweimal gebunden wird, unterscheidet die Stelle die Zellen nicht; dann ordnet [[SWAP-19]] die Formen, die sie binden, hier nach der Reihenfolge, und die zweite zählt in Zwanzigerschritten weiter:

```fuga clean value=11,22,33,54
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
;; === swap 3
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 20)] x))
```

Bindet ihn Fassung B dort nur noch einmal, findet eine der beiden Zellen keine Form, und ohne `confirm` lehnt der Swap ab ([[SWAP-12]]); Fassung A rechnet weiter:

```fuga clean value=11,22,33,44
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
;; === swap 3
(let [x (+ (prev x 0) 1)] x)
```

Bindet ihn erst Fassung B dort zweimal, hält die erste Form die Zelle, und die zweite beginnt neu ([[SWAP-13]]):

```fuga clean value=1,2,3,14
(let [x (+ (prev x 0) 1)] x)
;; === swap 3
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
```

Eine Instanz unter `_` hat keine Bindung, die ihre Stelle nennen könnte; ihre Stelle ist die, die sie ohne Bindung hätte ([[SWAP-23]]):

```fuga clean value=1,1,1,2
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [_ (schritte 1)]
  1)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [_ (schritte 1)]
  2)
```

Dass ein Modul dazukommt oder in ein Modul eine Definition, ändert keine Stelle. Das `let` in der Island bindet `k` wie vorher, auch wenn `buehne` jetzt einen `defop` dieses Namens hat, und ebenso heißt ein Eingang, wie er hieß:

```fuga clean value=0,1,2,3,40,50
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defisland welt :tick 60 :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send k -> n)))
;; === swap 3
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop k [] -> Int 1)
(defisland welt :tick 60 :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send (* 10 k) -> n)))
```

```fuga clean value=0,99,0,1,20,30
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defisland a :tick 60 :out [(cmd Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send k -> cmd)))
(defisland welt :tick 60 :in [(cmd Int :from a)] :out [(n Int :init 0)]
  (send (prev cmd 99) -> n))
;; === swap 3
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop cmd [] -> Int 1)
(defisland a :tick 60 :out [(cmd Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send k -> cmd)))
(defisland welt :tick 60 :in [(cmd Int :from a)] :out [(n Int :init 0)]
  (send (* 10 (prev cmd 99)) -> n))
```

Ebenso bleibt eine Typvariable, was sie ist ([[TYPE-08]]):

```fuga clean value=1,1,10,10
(module haupt)
(use buehne)
(let [t (+ (prev t 0) 1)] (erster t))
;; ---
(module buehne)
(defop erster [(x s)] -> s (let [y (prev y x)] y))
;; === swap 2
(module haupt)
(use buehne)
(let [t (+ (prev t 0) 1)] (* 10 (erster t)))
;; ---
(module buehne)
(defop s [] -> Int 1)
(defop erster [(x s)] -> s (let [y (prev y x)] y))
```

Hier steht ein neues Modul vor dem alten. `summe` aus `fx.summe` ist derselbe Operator, auch wenn sein Körper sich zugleich ändert, und `q` hält weiter die 6:

```fuga clean value=1,3,6,140,240,360
(module haupt)
(use fx.summe)
(let [j (+ (prev j 0) 1)
      p (summe j)]
  p.n)
;; ---
(module fx.summe)
(defrecord P (n Int))
(defop summe [(x Int)] -> P
  (let [q (P :n (+ (let [r (prev q (P :n 0))] r.n) x))] q))
;; === swap 3
(module haupt)
(use neu fx.summe)
(let [j (+ (prev j 0) 1)
      p (summe j)]
  (* 10 p.n))
;; ---
(module neu)
(defop k [] -> Int 1)
;; ---
(module fx.summe)
(defrecord P (n Int))
(defop summe [(x Int)] -> P
  (let [q (P :n (+ (let [r (prev q (P :n 0))] r.n) (* 2 x)))] q))
```

Und hier bekommt ein Programm aus einem Modul sein zweites:

```fuga clean value=1,3,6,140,240,360
(defrecord P (n Int))
(defop summe [(x Int)] -> P
  (let [q (P :n (+ (let [r (prev q (P :n 0))] r.n) x))] q))
(let [j (+ (prev j 0) 1)
      p (summe j)]
  p.n)
;; === swap 3
(module haupt)
(use neu)
(defrecord P (n Int))
(defop summe [(x Int)] -> P
  (let [q (P :n (+ (let [r (prev q (P :n 0))] r.n) (* 2 x)))] q))
(let [j (+ (prev j 0) 1)
      p (summe j)]
  (* 10 p.n))
;; ---
(module neu)
(defop k [] -> Int 1)
```

## Modell

`found` gibt zu einer Stelle in A die in B: dieselbe ([[SWAP-08]]), sonst die mit demselben Namen, wo der Name im Körper auf beiden Seiten eindeutig ist ([[SWAP-10]]).

```python
def found(key, a, b):
    """The Stelle in B of a name that A binds at this Stelle, each given by its names; None where B has none."""
    if key in b:
        return key
    same_a, same_b = ([q for k in names if k[2] == key[2] for q in names[k]] for names in (a, b))
    return next(k for k in b if k[2] == key[2]) if len(same_a) == len(same_b) == 1 else None
```
