---
type: rule
id: EFFECT-21
title: "Ein `when`, wo keine Wirkung stehen darf"
status: decided
decisions:
  - "[[ADR-0071]]"
---
# EFFECT-21 Ein `when`, wo keine Wirkung stehen darf

> Ein `when`, wo keine Wirkung stehen darf, meldet der Prüfer mit dem Code, den eine Wirkung dort hat.

Der Satz N13 aus [[ADR-0071]]; er beantwortet [[NR-66]] mit Antwort 1, ohne Karte. Dass ein `when` dort ein Fehler ist, sagt [[EFFECT-18]]: "`(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen." Den Code einer Wirkung je Stelle nennt der Kasten `effect-purity` in [[62-effects]]: im Körper eines `fn` `E-REIN-02` ([[FN-02]]), im Startwert `E-REIN-05` ([[PREV-10]]), unter `:pure` `E-REIN-06` ([[PURE-19]]), in einem rekursiven Operator `E-REKURSION-01` ([[PURE-27]]). Eine Wirkung meldet das Modell dort noch nicht; es hält an, und ebenso am `when`, auch wo in ihm keine Wirkung steht. Im Körper eines `fn` verlangt der Satz `E-REIN-02` in Zeile 1:

```fuga clean open=effect-purity
(let [f (fn [an] (when an (nothing)))]
  (f true))
```

Im Startwert eines `prev` `E-REIN-05` in Zeile 1:

```fuga clean open=effect-purity
(let [x (prev x (do (when true (nothing)) 0))]
  x)
```

Im Körper eines Operators unter `:pure` `E-REIN-06`, in einem Operator, der sich selbst aufruft, `E-REKURSION-01`, beide in Zeile 1:

```fuga clean open=effect-purity
(defop p [(an Bool)] -> Unit :pure (when an (nothing)))
(p true)
```

```fuga clean open=effect-purity
(defop r [(n Int)] -> Unit (if (< n 1) (nothing) (do (when true (nothing)) (r (- n 1)))))
(r 2)
```

Wo Wirkungen stehen dürfen, ist dasselbe `when` bestimmt:

```fuga clean value=(),()
(let [an true]
  (when an (nothing)))
```

## Modell

Wo keine Wirkung stehen darf, sagt `no_effect_may_stand` in [[62-effects]].

```python
def when_where_no_effect(facts):
    """A when where no effect may stand has the code an effect has there; the model stops there as at an effect (box effect-purity)."""
    for node in facts.notes.get('whens', []):
        if no_effect_may_stand(node, facts):
            leave_open(facts, 'effect-purity', f'when in Zeile {node.line} steht, wo keine Wirkung stehen darf')


AFTER.append(when_where_no_effect)
```
