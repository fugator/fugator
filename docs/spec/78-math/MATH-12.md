---
type: rule
id: MATH-12
title: "`exp`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft den Typ; im Lauf hält das Modell an [[NR-77]] an."
---
# MATH-12 `exp`

> `(exp x)` ist e hoch `x`, für eine `Float` `x`, als `Float`.

Satz N11 zu W1 ([[ADR-0107]]). Unter der Antwort 1 von [[NR-77]] wäre `(exp 1.0)` 2.7182817. So rechnet der Zustand, wie ihn `smooth` braucht; ein anderes Bit änderte dort jeden Tick danach ([[NR-77]]):

```fuga clean open=NR-77
(exp 1.0)
```

```fuga clean open=NR-77
(let [w   (- 1.0 (exp -0.1))
      cur (+ (prev cur 0.0) (* (- 1.0 (prev cur 0.0)) w))]
  cur)
```

```fuga finding=E-TYP-09@1
(exp (vec2 1.0 2.0))
```

## Modell

```python
TYPERS['exp'] = lambda node, t: floats('exp', node, t, 1)


@form('exp')
def eval_exp(node, env, run):
    bits_open('exp', node, *library_values('exp', node, env, run))
```
