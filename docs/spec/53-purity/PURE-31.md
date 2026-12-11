---
type: rule
id: PURE-31
title: "Gezählt wird jeder Aufruf im Kreis"
status: proposed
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

## Modell

Eine Instanz liegt am Ort ihres Aufrufs, dann `AT`, dann am Ort ihres `defop` auf oberster Ebene ([[DEFOP-03]]). Wie tief sie im Kreis liegt, zählt das Modell an ihrem Ort: jedes `AT`, nach dem ein `defop` steht, der in einem Kreis liegt ([[PURE-25]]). Welche das sind, fragt es die Operatoren, die die oberste Ebene kennt.

```python
def in_circle(env):
    """The places on the top level of the defops that lie in a circle of calls."""
    defops = [value.node for value in env.values.values() if isinstance(value, Operator)]
    facts = gather(defops)
    return {node.path[0] for node in defops if recursive_calls(node, facts)}


def calls_in_circle(inst, env):
    """How many calls of defops that lie in a circle the instance lies in, itself included."""
    circle = in_circle(env)
    return sum(1 for k, step in enumerate(inst.path) if step == AT and inst.path[k + 1] in circle)
```
