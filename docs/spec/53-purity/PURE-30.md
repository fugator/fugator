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

Liegt die Grenze über 10, ergibt `(tief 10)` 10; eine Zahl für die Vorgabe ist nicht entschieden. Das Modell hält beim fünften Aufruf an (unten):

```fuga clean open=depth
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 10)
```

## Modell

Die Grenze hat im Modell noch keine Zahl (Kasten `depth` in [[53-purity]]). Sicher unter ihr liegen vier Aufrufe, denn [[PURE-26]] verlangt `(hoch 3)` = 8, und dafür ruft sich `hoch` viermal auf. So tief rechnet das Modell; beim fünften Aufruf im Kreis, gezählt nach [[PURE-31]], hält es an, bevor die Instanz rechnet.

```python
DEPTH = 4                 # so many calls in a circle surely lie below the limit: (hoch 3) = 8 needs four (PURE-26)


def below_the_limit(inst, env):
    """Where the model stops: a call in a circle deeper than the model knows the limit to allow."""
    if inst.path.count(AT) > DEPTH and calls_in_circle(inst, env) > DEPTH:
        name = inst.items[1 if inst.items[0].text == 'defop' else 0].text                 # else a method: (name [p …] body)
        not_modelled('depth', f'{name} wäre der {calls_in_circle(inst, env)}. Aufruf im Kreis; die Grenze der Tiefe hat noch keine Zahl')


CALLING.append(below_the_limit)
```

Vier Aufrufe rechnet das Modell, wie `(tief 3)`:

```fuga clean value=3
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 3)
```
