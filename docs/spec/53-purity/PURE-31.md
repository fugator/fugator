---
type: rule
id: PURE-31
title: "Gezählt wird jeder Aufruf im Kreis"
status: decided
decisions:
  - "[[ADR-0042]]"
---
# PURE-31 Gezählt wird jeder Aufruf im Kreis

> Gezählt wird jeder Aufruf eines Operators, der in einem Kreis liegt, auch bei zwei Operatoren, die einander aufrufen.

Der dritte Satz der Empfehlung zu P3 ([[ADR-0042]]). Was ein Kreis ist, sagt [[PURE-25]]. Ein Aufruf eines Operators, der in keinem Kreis liegt, zählt danach nicht zur Tiefe; so liest es [[ADR-0042]] unter „Nicht genannt“.

`(gerade 4)` ruft `gerade` und `ungerade` abwechselnd auf, fünf Aufrufe tief, und ergibt true. Das Modell zählt beide und hält beim fünften Aufruf an ([[PURE-30]]):

```fuga clean open=depth
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 4)
```

Die Aufrufe von `eins` und `weiter` liegen in keinem Kreis und zählen nicht: Der letzte Aufruf von `eins` liegt sechs Aufrufe tief, aber nur vier davon im Kreis, und `(hoch 3)` ergibt 8 wie in [[PURE-26]]:

```fuga clean value=8
(defop eins [] -> Int 1)
(defop weiter [] -> Int (eins))
(defop hoch [(n Int)] -> Int (if (< n 1) (weiter) (* 2 (hoch (- n 1)))))
(hoch 3)
```

Wo der `defop` im Programm steht, ist gleich; hier steht ein Record davor:

```fuga clean open=depth
(defrecord Punkt (x Int))
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 4)
```

Auch ein Kreis über eine Methode ist einer. Hier rufen `tief` und `weiter` einander auf; `(aussen 2)` braucht vier Aufrufe im Kreis, und `(aussen 3)` bräuchte sechs:

```fuga clean value=2
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (weiter n))))
(defop weiter [(n Int)] -> Int (+ 1 (tief (- n 1))))
(defop aussen [(n Int)] -> Int (weiter n))
(aussen 2)
```

```fuga clean open=depth
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (weiter n))))
(defop weiter [(n Int)] -> Int (+ 1 (tief (- n 1))))
(defop aussen [(n Int)] -> Int (weiter n))
(aussen 3)
```

Beim fünften Aufruf hält das Modell an, auch wenn er der letzte wäre, hier der dritte von `weiter`:

```fuga clean open=depth
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (weiter n)))
(defop weiter [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(weiter 2)
```

## Modell

Eine Instanz liegt am Ort ihres Aufrufs, dann `AT`, dann am Ort ihres `defop` auf oberster Ebene ([[DEFOP-03]]). Wie tief sie im Kreis liegt, zählt das Modell an ihrem Ort: jedes `AT`, nach dem ein `defop` steht, der in einem Kreis liegt ([[PURE-25]]). Welche das sind, fragt es das ganze Programm (`PROGRAM` in [[53-purity]]).

```python
def in_circle(env):
    """The places on the top level of the defops that lie in a circle of calls."""
    facts = gather(env.values[PROGRAM])
    return {node.path[0] for node, binding in facts.notes.get('defops', []) if recursive_calls(node, facts)}


def calls_in_circle(inst, env):
    """How many calls of defops that lie in a circle the instance lies in, itself included. Through a method (59-interfaces)
    the checker sees no circle; there each call lies in one from the first call of the same defop or method on."""
    circle = in_circle(env)
    calls = [inst.path[k + 1:] for k, step in enumerate(inst.path) if step == AT]
    first = next(k for k, call in enumerate(calls) if call[:len(calls[-1])] == calls[-1])
    return max(sum(1 for call in calls if call[0] in circle), len(calls) - first)
```
