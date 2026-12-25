---
type: rule
id: REWRITE-03
title: "`hold-when`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# REWRITE-03 `hold-when`

> `(hold-when c k :init start)` ist `(let [v (if c k (prev v start))] v)`, mit einem Namen `v`, der sonst nirgends steht.

Satz N38 zu P11 ([[ADR-0113]]). `kern.md` 1.2 schreibt „`(hold-when c k)` mit Startwert“ und sagt nicht, wo er steht; `:init` ist das Wort, das an einem Eingang den Wert vor der ersten Nachricht nennt ([[PORT-02]]). Solange `c` wahr ist, rechnet `k`; sonst bleibt der letzte Wert stehen, und `k` steht in der Pause ([[EVERY-13]]):

```fuga clean value=1,2,2,2,3,4
(defop zaehl [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (hold-when (not (or (= t 3) (= t 4))) (zaehl) :init 0))
```

Der Startwert gilt, solange `c` noch nie wahr war:

```fuga clean value=0,0,1,2,3,4
(defop zaehl [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) (zaehl) :init 0))
```

```fuga clean value=7,3,3
(let [t (+ (prev t 0) 1)]
  (hold-when (= t 2) (+ t 1) :init 7))
```

`k` ist ein Zweig wie in dem `if`, für das es steht: `(entered?)` darin ist wahr, wenn er in diesem Tick eintritt ([[ENTER-02]]):

```fuga clean value=true,true,true,false
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) (entered?) :init true))
```

Ein `hold-when` in einem anderen hält für sich:

```fuga clean value=0,2,2,4,4
(let [t (+ (prev t 0) 1)]
  (hold-when (< 1 t) (hold-when (= (mod t 2) 0) t :init 9) :init 0))
```

Ein `prev` mit `:reset` darin steht für sein `if` ([[PREV-15]]); hier wird `n` in Tick 3 zurückgesetzt und bleibt ab Tick 5 stehen:

```fuga clean value=1,2,1,2,2,2
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 5) (let [n (+ (prev n 0 :reset (= t 3)) 1)] n) :init 0))
```

Ebenso in einer Kette ([[DEFOP-31]]):

```fuga clean value=11,12,11,12,12,12
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 5)
    (|> (let [n (+ (prev n 0 :reset (= t 3)) 1)] n)
        (+ 10))
    :init 0))
```

Eine Zelle, die `k` anlegt, liegt in dem Zweig, und ein Bild geht wie eine Zahl; so hält `16-abend` das Bild des letzten Akts:

```fuga clean value=2x1[0.0;0.0],2x1[2.0;2.0],2x1[2.0;2.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (hold-when (= t 2.0) (generate (rel 1.0) (fn [p] t)) :init (generate (rel 1.0) (fn [p] 0.0))))
```

Weil es für ein `let` mit einem `prev` steht, hat es Zustand, und wo keiner stehen darf, steht auch kein `hold-when` ([[PURE-02]], [[FN-02]]):

```fuga finding=E-REIN-01@1
(let [f (fn [x] (hold-when (< 0 x) x :init 0))]
  (f 1))
```

Befunde stehen dort, wo der Text steht. Die Bedingung ist ein `Bool` ([[IF-04]]), und was `k` gibt, hat den Typ des Startwerts ([[PREV-08]]):

```fuga finding=E-TYP-09@2
(let [t (+ (prev t 0) 1)]
  (hold-when t 1 :init 0))
```

```fuga finding=E-TYP-09@2
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) 0.5 :init 0))
```

```fuga finding=E-NAME-07@3
(use time :as c)
(hold-when true
  (if (c/rising true) 1 2) :init 0)
```

Der Kopf ist ein Name wie die der Bibliothek; eine Bindung verdeckt ihn ([[LET-11]]):

```fuga clean value=3
(let [hold-when (fn [a b] (+ a b))]
  (hold-when 1 2))
```

Ebenso ein eigener Operator dieses Namens, auch als Glied einer Kette ([[DEFOP-31]]):

```fuga clean value=3
(defop hold-when [(a Bool) (b Int) :init (init Int :default 0)] -> Int
  (+ b init))
(|> true (hold-when 1 :init 2))
```

## Modell

```python
HELD = [' von hold-when']  # what the names of the cells of rewritings end with; chapter 88 adds that of try


def rewriting(node, opened, *items):
    """A tree a rewriting writes at the place of this node; a string stands for a leaf."""
    return Seq(opened, tuple(Atom(i, node.line, node.path) if isinstance(i, str) else i for i in items), node.line, node.path)


def held(node, around=None):
    """(hold-when c k :init start) as (let [v (if c k (prev v start))] v); None where it is written otherwise. The name
    has a space in it, so no text writes it (READ-01), and says by its letters how many hold-when stand around, so none
    hides another."""
    if len(node.items) != 5 or text_of(node.items[3]) != ':init':
        return None
    c, k, _, start = node.items[1:]
    v = f'{around}{HELD[0]}'
    return rewriting(node, '(', 'let', rewriting(node, '[', v, rewriting(node, '(', 'if', c, k, rewriting(node, '(', 'prev', v, start))), v)


REWRITES['hold-when'] = held
```
