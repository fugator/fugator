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

`(gerade 999)` ruft `gerade` und `ungerade` abwechselnd auf, tausend Aufrufe tief, `(gerade 1000)` einen mehr, und der scheitert ([[PURE-59]]). Beide Operatoren zählen zusammen:

```fuga clean value=false
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 999)
```

```fuga clean value=_
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 1000)
```

Die Aufrufe von `eins` und `weiter` liegen in keinem Kreis und zählen nicht: Der letzte Aufruf von `eins` liegt 1002 Aufrufe tief, aber nur tausend davon im Kreis:

```fuga clean value=1000
(defop eins [] -> Int 1)
(defop weiter [] -> Int (eins))
(defop tief [(n Int)] -> Int (if (< n 1) (weiter) (+ 1 (tief (- n 1)))))
(tief 999)
```

Wo der `defop` im Programm steht, ist gleich; hier steht ein Record davor:

```fuga clean value=_
(defrecord Punkt (x Int))
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 1000)
```

Auch ein Kreis über eine Methode ist einer. Hier rufen `tief` und `weiter` einander auf; `(aussen 500)` braucht tausend Aufrufe im Kreis, und `(aussen 501)` bräuchte 1002:

```fuga clean value=500
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (weiter n))))
(defop weiter [(n Int)] -> Int (+ 1 (tief (- n 1))))
(defop aussen [(n Int)] -> Int (weiter n))
(aussen 500)
```

```fuga clean value=_
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (weiter n))))
(defop weiter [(n Int)] -> Int (+ 1 (tief (- n 1))))
(defop aussen [(n Int)] -> Int (weiter n))
(aussen 501)
```

Der Aufruf nach dem tausendsten scheitert, auch wenn er der letzte wäre, hier der 501. von `weiter`:

```fuga clean value=_
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (weiter n)))
(defop weiter [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(weiter 500)
```

In einem Kreis aus drei Aufrufen, zwei Operatoren und einer Methode, zählt jeder der drei; `(eins 333)` braucht 999, `(eins 334)` bräuchte 1002:

```fuga clean value=333
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (eins n))))
(defop eins [(n Int)] -> Int (zwei n))
(defop zwei [(n Int)] -> Int (+ 1 (tief (- n 1))))
(eins 333)
```

```fuga clean value=_
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (eins n))))
(defop eins [(n Int)] -> Int (zwei n))
(defop zwei [(n Int)] -> Int (+ 1 (tief (- n 1))))
(eins 334)
```

Ein `for-each` zwischen zwei Aufrufen ist kein Aufruf und zählt nicht mit, auch wenn er im Körper des Operators steht. `(tief 999)` ist tausend Aufrufe tief, `(tief 1000)` wäre einen mehr:

```fuga clean value=999
(defop tief [(n Int)] -> Int
  (if (< n 1) 0 (+ 1 (sum (for-each [x [1]] (tief (- n 1)))))))
(tief 999)
```

```fuga clean value=_
(defop tief [(n Int)] -> Int
  (if (< n 1) 0 (+ 1 (sum (for-each [x [1]] (tief (- n 1)))))))
(tief 1000)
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


def calls_in_circle(calls, env):
    """Those of the instances at these places whose defop or method lies in a circle."""
    circle = in_circle(env)
    return [place for place in calls if written(place) in circle]
```
