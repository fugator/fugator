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

In einem Kreis aus drei Aufrufen, zwei Operatoren und einer Methode, zählt jeder der drei; `(eins 1)` braucht drei, `(eins 2)` bräuchte sechs:

```fuga clean value=1
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (eins n))))
(defop eins [(n Int)] -> Int (zwei n))
(defop zwei [(n Int)] -> Int (+ 1 (tief (- n 1))))
(eins 1)
```

```fuga clean open=depth
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (eins n))))
(defop eins [(n Int)] -> Int (zwei n))
(defop zwei [(n Int)] -> Int (+ 1 (tief (- n 1))))
(eins 2)
```

Ein `for-each` zwischen zwei Aufrufen ist kein Aufruf und zählt nicht mit, auch wenn er im Körper des Operators steht. `(blaetter 3)` ist vier Aufrufe tief, `(blaetter 4)` wäre fünf Aufrufe tief:

```fuga clean value=8
(defop blaetter [(n Int)] -> Int
  (if (< n 1) 1 (sum (for-each [x [1 2]] (blaetter (- n 1))))))
(blaetter 3)
```

```fuga clean open=depth
(defop blaetter [(n Int)] -> Int
  (if (< n 1) 1 (sum (for-each [x [1 2]] (blaetter (- n 1))))))
(blaetter 4)
```

## Modell

Eine Instanz liegt am Ort ihres Aufrufs, dann `AT`, dann am Ort ihres `defop` auf oberster Ebene ([[DEFOP-03]]). Wie tief sie im Kreis liegt, zählt das Modell an ihrem Ort: jedes `AT`, nach dem ein `defop` oder eine Methode steht, die in einem Kreis liegt ([[PURE-25]]). Welche das sind, fragt es das ganze Programm (`PROGRAM` in [[53-purity]]): Von einem Namen im Körper geht es zu dem `defop`, den er nennt, und vom Namen einer Methode zu jeder Instanz seines Interfaces, denn welche der Aufruf nimmt, sagt erst der Typ. So zählt es dort eher einen Aufruf zu viel und hält früher an. Dem Aufruf eines Parameters oder eines Namens aus einem `let` folgt es nicht: Führt nur er in den Kreis zurück, zählt der Operator, der ihn aufruft, nicht mit. Auch im Ort eines Elements steht ein `AT`, gleich nach dem Schlüssel und vor dem Körper des `for-each` ([[EACH-02]]); das ist kein Aufruf.

```python
def led_to(use, facts):
    """The defop on the top level or the methods of the instances the name at this use may lead to, each as its form.
    Which instance a method takes, its type says only at the call (59-interfaces); here each one counts."""
    b = use.binding
    if b is None:
        return []
    if b.index is None:
        return [node for node, defined in facts.notes.get('defops', []) if defined is b]
    if all(node.path != b.place for node in facts.notes.get('interfaces', [])):            # the name of a parameter or of a let
        return []
    return [m for node in facts.notes.get('instance-forms', []) for m in node.items[3:] if m.items[0].text == b.name]


def in_circle(env):
    """The places of the defops and of the methods that lie in a circle of calls."""
    facts = gather(env.values[PROGRAM])
    leads = [(use.path, form.path) for use in facts.uses for form in led_to(use, facts)]
    circle = set()
    for place in {form for use, form in leads}:
        seen, todo = set(), [place]
        while todo:
            at = todo.pop()
            new = {form for use, form in leads if lies_in(use, at)} - seen
            seen |= new
            todo += new
        if place in seen:
            circle.add(place)
    return circle


def calls_in_circle(inst, env):
    """How many calls of defops and methods that lie in a circle the instance lies in, itself included."""
    circle = in_circle(env)
    calls = [inst.path[k + 1:] for k, step in enumerate(inst.path) if step == AT and not isinstance(inst.path[k - 1], tuple)]     # after an element, its body (EACH-02)
    return sum(1 for call in calls if any(call[:len(place)] == place for place in circle))
```
