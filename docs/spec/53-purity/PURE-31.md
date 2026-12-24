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

`(gerade 19)` ruft `gerade` und `ungerade` abwechselnd auf, zwanzig Aufrufe tief, `(gerade 20)` einen mehr. Das Modell zählt beide Operatoren zusammen und hält beim einundzwanzigsten Aufruf an ([[PURE-30]]):

```fuga clean value=false
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 19)
```

```fuga clean open=depth
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 20)
```

Die Aufrufe von `eins` und `weiter` liegen in keinem Kreis und zählen nicht: Der letzte Aufruf von `eins` liegt 22 Aufrufe tief, aber nur zwanzig davon im Kreis:

```fuga clean value=524288
(defop eins [] -> Int 1)
(defop weiter [] -> Int (eins))
(defop hoch [(n Int)] -> Int (if (< n 1) (weiter) (* 2 (hoch (- n 1)))))
(hoch 19)
```

Wo der `defop` im Programm steht, ist gleich; hier steht ein Record davor:

```fuga clean open=depth
(defrecord Punkt (x Int))
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 20)
```

Auch ein Kreis über eine Methode ist einer. Hier rufen `tief` und `weiter` einander auf; `(aussen 10)` braucht zwanzig Aufrufe im Kreis, und `(aussen 11)` bräuchte zweiundzwanzig:

```fuga clean value=10
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (weiter n))))
(defop weiter [(n Int)] -> Int (+ 1 (tief (- n 1))))
(defop aussen [(n Int)] -> Int (weiter n))
(aussen 10)
```

```fuga clean open=depth
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (weiter n))))
(defop weiter [(n Int)] -> Int (+ 1 (tief (- n 1))))
(defop aussen [(n Int)] -> Int (weiter n))
(aussen 11)
```

Beim einundzwanzigsten Aufruf hält das Modell an, auch wenn er der letzte wäre, hier der elfte von `weiter`:

```fuga clean open=depth
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (weiter n)))
(defop weiter [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(weiter 10)
```

In einem Kreis aus drei Aufrufen, zwei Operatoren und einer Methode, zählt jeder der drei; `(eins 6)` braucht achtzehn, `(eins 7)` bräuchte einundzwanzig:

```fuga clean value=6
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (eins n))))
(defop eins [(n Int)] -> Int (zwei n))
(defop zwei [(n Int)] -> Int (+ 1 (tief (- n 1))))
(eins 6)
```

```fuga clean open=depth
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (eins n))))
(defop eins [(n Int)] -> Int (zwei n))
(defop zwei [(n Int)] -> Int (+ 1 (tief (- n 1))))
(eins 7)
```

Auch ein Kreis über eine Instanz von `Lerp`, die `mix` aufruft ([[IFACE-28]]), ist einer. Die Tiefe 19 braucht zwanzig Aufrufe:

```fuga clean value=7
(defrecord Tiefe (n Int))
(instance Lerp Tiefe (lerp [a b w] (if (< a.n 1) b (mix (Tiefe :n (- a.n 1)) b w))))
(let [t (lerp (Tiefe :n 19) (Tiefe :n 7) 0.5)] t.n)
```

```fuga clean open=depth
(defrecord Tiefe (n Int))
(instance Lerp Tiefe (lerp [a b w] (if (< a.n 1) b (mix (Tiefe :n (- a.n 1)) b w))))
(let [t (lerp (Tiefe :n 20) (Tiefe :n 7) 0.5)] t.n)
```

Eine Instanz von `Lerp`, die in keinem Kreis liegt, zählt wie ein solcher Operator nicht; hier ist sie der einundzwanzigste Aufruf:

```fuga clean value=7
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (+ a.n b.n))))
(defop tief [(n Int)] -> Int
  (if (< n 1) (let [s (mix (Stufe :n 3) (Stufe :n 4) 0.5)] s.n) (tief (- n 1))))
(tief 19)
```

Nach dem Typ, den eine Instanz selbst mischt, fragt das Modell dabei nicht. Eine, die ihre Felder mit `lerp` mischt, zählt darum, als läge sie in einem Kreis, auch wenn das Feld ein `Float` ist und die Bibliothek ihn mischt:

```fuga clean open=depth
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (lerp a.n b.n w))))
(defop tief [(n Int)] -> Float
  (if (< n 1) (let [s (mix (Stufe :n 3.0) (Stufe :n 4.0) 0.5)] s.n) (tief (- n 1))))
(tief 19)
```

Ein `for-each` zwischen zwei Aufrufen ist kein Aufruf und zählt nicht mit, auch wenn er im Körper des Operators steht. `(tief 19)` ist zwanzig Aufrufe tief, `(tief 20)` wäre einen mehr:

```fuga clean value=19
(defop tief [(n Int)] -> Int
  (if (< n 1) 0 (+ 1 (sum (for-each [x [1]] (tief (- n 1)))))))
(tief 19)
```

```fuga clean open=depth
(defop tief [(n Int)] -> Int
  (if (< n 1) 0 (+ 1 (sum (for-each [x [1]] (tief (- n 1)))))))
(tief 20)
```

## Modell

Eine Instanz liegt am Ort ihres Aufrufs, dann `AT`, dann am Ort ihres `defop` auf oberster Ebene ([[DEFOP-03]]). Wie tief sie im Kreis liegt, zählt das Modell an ihrem Ort: jedes `AT`, nach dem ein `defop` oder eine Methode steht, die in einem Kreis liegt ([[PURE-25]]). Welche das sind, fragt es das ganze Programm (`PROGRAM` in [[53-purity]]): Von einem Namen im Körper geht es zu dem `defop`, den er nennt, vom Namen einer Methode zu jeder Instanz seines Interfaces und von dem, womit die Bibliothek mischt (`MIXING`), zu jeder Instanz von `Lerp`, denn welche der Aufruf nimmt, sagt erst der Typ. So zählt es dort eher einen Aufruf zu viel und hält früher an. Dem Aufruf eines Parameters oder eines Namens aus einem `let` folgt es nicht: Führt nur er in den Kreis zurück, zählt der Operator, der ihn aufruft, nicht mit. Auch im Ort eines Elements steht ein `AT`, gleich nach dem Schlüssel und vor dem Körper des `for-each` ([[EACH-02]]); das ist kein Aufruf.

```python
MIXING = []               # the names of the library that mix two values, and those of a type of the program as its instance of Lerp says (IFACE-28)


def mixes(facts):
    """The head of each call with which the library mixes, as the use of a name."""
    return [replace(resolve(n.items[0], (), None), line=n.line) for n in facts.notes.get('forms', []) if n.items[0].text in MIXING]


def led_to(use, facts):
    """The defop on the top level or the methods of the instances the name at this use may lead to, each as its form; what
    mixes leads to those of Lerp. Which instance a method takes, its type says only at the call (59-interfaces); here
    each one counts."""
    b = use.binding
    if b is None:
        return [m for node in facts.notes.get('instance-forms', []) if use.name in MIXING and node.items[1].text == 'Lerp' for m in node.items[3:]]
    if b.index is None:
        return [node for node, defined in facts.notes.get('defops', []) if defined is b]
    if all(node.path != b.place for node in facts.notes.get('interfaces', [])):            # the name of a parameter or of a let
        return []
    return [m for node in facts.notes.get('instance-forms', []) for m in node.items[3:] if m.items[0].text == b.name]


def in_circle(env):
    """The places of the defops and of the methods that lie in a circle of calls."""
    facts = gather(env.values[PROGRAM])
    leads = [(use.path, form.path) for use in facts.uses + mixes(facts) for form in led_to(use, facts)]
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
