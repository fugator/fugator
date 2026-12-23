---
type: rule
id: PURE-30
title: "Die Grenze der Tiefe ist wie die Größengrenze"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
---
# PURE-30 Die Grenze der Tiefe ist wie die Größengrenze

> Die Grenze der Rekursionstiefe ist eine Grenze wie die Größe eines Werts: Sie lässt sich genau zählen, hängt an keiner Uhr und gehört zur Schrittfunktion, ihre Vorgabe ist großzügig, und die Island kann sie ändern.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Für die Tiefe gilt dasselbe.“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der erste Satz der Empfehlung zu P3 ([[ADR-0042]]). „Dasselbe“ ist, was `ne-abschluss.md` 6.6 Punkt 9 für die Größe eines Werts sagt: „Größe ist eine Grenze wie die Rekursionstiefe: … Das lässt sich genau zählen, hängt an keiner Uhr und gehört zur Schrittfunktion. Die Vorgabe ist großzügig, die Island kann sie ändern.“ Die Grenze der Tiefe hat also eine großzügige Vorgabe, die Island kann sie ändern, und sie gehört zur Schrittfunktion ([[PURE-32]]). Wie das Wort an der Island heißt und wo die Zahl steht, kommt mit den anderen Grenzen (die Empfehlung, zweiter Satz).

Die Vorgabe ist 1000 ([[PURE-59]]). `(tief 10)` liegt darunter und ergibt 10:

```fuga clean value=10
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 10)
```

## Modell

So tief wie die Grenze rechnet das Modell nicht (Kasten `depth` in [[53-purity]]). Es rechnet zwanzig Aufrufe im Kreis ineinander, gezählt nach [[PURE-31]], und hält beim einundzwanzigsten an, bevor die Instanz rechnet.

```python
COMPUTED = 20             # so many calls in a circle inside each other the model computes; the limit is 1000 (PURE-59)


def below_the_limit(inst, env):
    """Where the model stops: a call in a circle deeper than it computes."""
    if inst.path.count(AT) > COMPUTED and calls_in_circle(inst, env) > COMPUTED:
        name = inst.items[1 if inst.items[0].text == 'defop' else 0].text                 # else a method: (name [p …] body)
        not_modelled('depth', f'{name} wäre der {calls_in_circle(inst, env)}. Aufruf im Kreis; so tief rechnet das Modell nicht')


CALLING.append(below_the_limit)
```

`(tief 19)` braucht zwanzig Aufrufe, `(tief 20)` einen mehr:

```fuga clean value=19
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 19)
```

```fuga clean open=depth
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 20)
```
