---
type: rule
id: FAIL-22
title: "`try` mit `:else`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-22 `try` mit `:else`

> `(try e :else y)` steht für `(match (catch e) ((Ok v) v) ((Err _) y))`.

Satz S8b zu P8 ([[ADR-0125]]), Regel 7 in `ne-abschluss.md` 5.2b: „`e` oder, wenn `e` keinen Wert hat, `y`; `y` wird nur dann gerechnet und ist ein Zweig.“

```fuga clean value=1,2,0,4,5
(let [t (+ (prev t 0) 1)]
  (try (if (= t 3) (raise "x") t) :else 0))
```

`y` läuft nur in Tick 2, und sein Zähler steht sonst:

```fuga clean value=1,1,3,4,5
(let [t (+ (prev t 0) 1)]
  (try (if (= t 2) (raise "x") t)
       :else (let [n (+ (prev n 0) 1)] n)))
```

Ein Swap, der ein `try` mit `:else` um etwas legt, lässt darin alles, wie es ist, auch die Zelle eines `hold-when`:

```fuga finding=W-HINWEIS-31@4 value=0,2,2,2,2
(let [t (+ (prev t 0) 1)] (hold-when (= t 2) t :init 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (try (hold-when (= t 2) t :init 0) :else 0))
```

Es steht auch neben den anderen Umschreibungen, dem `:reset` eines `prev` und einem `hold-when`. In Tick 3 beginnt `n` neu, und gehalten wird die 2 aus Tick 2; in Tick 4 scheitert `e`:

```fuga clean value=1,2,2,0,3
(let [t (+ (prev t 0) 1)
      n (+ (prev n 0 :reset (= t 3)) 1)]
  (hold-when (not= t 3) (try (if (= t 4) (raise "x") n) :else 0) :init 9))
```

Und in einer Kette, die der Leser vorher ausschreibt ([[DEFOP-31]]):

```fuga clean value=11,12,12,10,13
(let [t (+ (prev t 0) 1)
      n (+ (prev n 0 :reset (= t 3)) 1)]
  (|> (hold-when (not= t 3) (try (if (= t 4) (raise "x") n) :else 0) :init 9) (+ 10)))
```

Scheitert auch der Ersatz, fehlt der Wert:

```fuga clean value=_
(try (at! [1 2] 5) :else (at! [1 2] 6))
```

Ein `try` fängt auch, was weiter oben unter einem Namen fehlt. Die Zelle von `z` behält dabei ihren Wert ([[FAIL-07]]), und darauf weist `check` hin ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@2 value=1,2,0,3,4
(let [t (+ (prev t 0) 1)
      z (+ (prev z 0) (if (= t 3) (raise "x") 1))]
  (try z :else 0))
```

## Modell

```python
CAUGHT = ' von try'       # what the names a try stands for end with
HELD.append(CAUGHT)


def attempted(node, around=''):
    """(try e :else y) as (match (catch e) ((Ok v) v) ((Err _) y)), (try e :hold start) as (let [h …] h) with a prev of h in
    the place of y (FAIL-23); None where it is written otherwise. The names have a space in them, so no text writes them."""
    if len(node.items) != 4 or text_of(node.items[2]) not in (':else', ':hold'):
        return None
    _, e, word, y = node.items
    v, h = 'v' + CAUGHT, f'h{around}{CAUGHT}'
    held = text_of(word) == ':hold'
    other = rewriting(node, '(', 'prev', h, y) if held else y
    chosen = rewriting(node, '(', 'match', rewriting(node, '(', 'catch', e),
                       rewriting(node, '(', rewriting(node, '(', 'Ok', v), v),
                       rewriting(node, '(', rewriting(node, '(', 'Err', '_'), other))
    return rewriting(node, '(', 'let', rewriting(node, '[', h, chosen), h) if held else chosen


REWRITES['try'] = attempted
```
