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
DEPTH = [1000]            # so many calls in a circle compute inside each other (PURE-59)


def below_the_limit(inst, env, run):
    """The run inside this instance. One call in a circle more than the limit allows fails; what the outermost of these
    calls computes is pure (PURE-26)."""
    run = replace(run, calls=run.calls + (inst.path,))
    calls = calls_in_circle(run.calls, env) if len(run.calls) > DEPTH[0] else ()
    if len(calls) > DEPTH[0]:
        raise Missing(NoValue('depth'), pure=calls[0])
    return run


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
