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

Eine Zelle ohne eigenen Namen trägt den Namen der Bindung, deren ganzer Wert sie ist ([[SWAP-18]]). Wo derselbe Name an derselben Stelle zweimal gebunden wird, sagt kein Text, welche Zelle welche ist ([[NR-60]]):

```fuga clean open=NR-60 ticks=4
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
;; === swap 3
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 20)] x))
```

Ebenso, wo nur eine der beiden Fassungen den Namen an derselben Stelle zweimal bindet:

```fuga clean open=NR-60 ticks=4
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
;; === swap 3
(let [x (+ (prev x 0) 1)] x)
```

```fuga clean open=NR-60 ticks=4
(let [x (+ (prev x 0) 1)] x)
;; === swap 3
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
```

Eine Instanz unter `_` hat keine Bindung, die ihre Stelle nennen könnte ([[NR-42]]):

```fuga clean open=NR-42 ticks=4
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

## Modell

`found` gibt zu einer Stelle in A die in B: dieselbe ([[SWAP-08]]), sonst die mit demselben Namen, wo der Name im Körper auf beiden Seiten eindeutig ist ([[SWAP-10]]).

```python
def found(key, p):
    """The Stelle in B of a name that A binds at this Stelle; None where B has none."""
    if '_' in key[1:]:
        raise Unspecified('NR-42', 'eine Zelle unter _ hat keine Bindung, die ihre Stelle nennt')
    if any(name and name[:1] == '[' for name in key[1:]):
        raise Unspecified('NR-120', 'eine Zelle in dem Ausdruck, dessen Paar ein Vektor zerlegt, hat keine Bindung mit einem Namen')
    a, b = p.stellen(p.a), p.stellen(p.b)
    if len(a[key]) > 1 or len(b.get(key, ())) > 1:
        unclear(f'Die Zelle von {key[2]}')
    if key in b:
        return key
    same_a, same_b = [k for k in a if k[2] == key[2]], [k for k in b if k[2] == key[2]]
    return same_b[0] if len(same_a) == len(same_b) == 1 else None
```
