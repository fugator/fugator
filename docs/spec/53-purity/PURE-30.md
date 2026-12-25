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

Das Modell merkt sich, in welchen Aufrufen der Lauf gerade steht. Sind es mehr als die Grenze, behält es nur die, die nach [[PURE-31]] in einem Kreis liegen, denn die übrigen zählen nie; ist es auch von diesen einer mehr als die Grenze, scheitert der Aufruf, bevor sein Körper rechnet. Wie das Wort heißt, mit dem die Island die Zahl ändert, sagt noch kein Satz ([[ADR-0042]], Folgen); bis dahin gilt im Modell die Vorgabe ([[PURE-59]]). Der Treiber der kleinen Programme setzt eine kleinere Zahl ein, damit er bis zur Grenze rechnen kann.

```python
DEPTH = [1000]            # so many calls in a circle compute inside each other (PURE-59)


def below_the_limit(inst, env, run):
    """The run inside this instance. One call in a circle more than the limit allows fails; what the outermost of these
    calls computes is pure (PURE-26)."""
    calls = run.calls + (inst.path,)
    if len(calls) > DEPTH[0]:                              # those that lie in no circle never count
        calls = calls_in_circle(calls, env)
    if len(calls) > DEPTH[0]:
        raise Missing(NoValue('depth', False), pure=min(calls, key=len))
    return replace(run, calls=calls)


CALLING.append(below_the_limit)
```


