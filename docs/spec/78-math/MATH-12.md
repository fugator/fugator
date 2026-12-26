---
type: rule
id: MATH-12
title: "`exp`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-12 `exp`

> `(exp x)` ist e hoch `x`, für eine `Float` `x`, als `Float`.

Satz N11 zu W1 ([[ADR-0107]]). Das Bit sagt [[NUM-20]]. So rechnet der Zustand, wie ihn `smooth` braucht; ein anderes Bit änderte dort jeden Tick danach ([[NR-77]]):

```fuga clean value=2.7182817459106445
(exp 1.0)
```

```fuga clean value=0.09516257047653198,0.18126922845840454,0.2591817378997803,0.3296799063682556
(let [w   (- 1.0 (exp -0.1))
      cur (+ (prev cur 0.0) (* (- 1.0 (prev cur 0.0)) w))]
  cur)
```

```fuga finding=E-TYP-09@1
(exp (vec2 1.0 2.0))
```

## Modell

```python
fixed_name('exp', (FLOAT,), FLOAT)


@form('exp')
def eval_exp(node, env, run):
    (x,) = library_values(node, env, run)
    known = beyond('exp', (x,))
    return exactly_rounded(lambda one: e_to(fixed(x, one), one)) if known is None else known
```
