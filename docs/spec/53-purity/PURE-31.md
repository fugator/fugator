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

Auch ein Kreis über eine Instanz von `Lerp`, die `mix` aufruft ([[IFACE-28]]), ist einer. Die Tiefe 999 braucht tausend Aufrufe:

```fuga clean value=7
(defrecord Tiefe (n Int))
(instance Lerp Tiefe (lerp [a b w] (if (< a.n 1) b (mix (Tiefe :n (- a.n 1)) b w))))
(let [t (lerp (Tiefe :n 999) (Tiefe :n 7) 0.5)] t.n)
```

```fuga clean value=_
(defrecord Tiefe (n Int))
(instance Lerp Tiefe (lerp [a b w] (if (< a.n 1) b (mix (Tiefe :n (- a.n 1)) b w))))
(let [t (lerp (Tiefe :n 1000) (Tiefe :n 7) 0.5)] t.n)
```

Eine Instanz von `Lerp`, die in keinem Kreis liegt, zählt wie ein solcher Operator nicht; hier ist sie der 1001. Aufruf:

```fuga clean value=7
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (+ a.n b.n))))
(defop tief [(n Int)] -> Int
  (if (< n 1) (let [s (mix (Stufe :n 3) (Stufe :n 4) 0.5)] s.n) (tief (- n 1))))
(tief 999)
```

Ebenso eine, die ihre Felder mit `lerp` mischt, wenn das Feld ein `Float` ist: Ihn mischt die Bibliothek.

```fuga clean value=3.5
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (lerp a.n b.n w))))
(defop tief [(n Int)] -> Float
  (if (< n 1) (let [s (mix (Stufe :n 3.0) (Stufe :n 4.0) 0.5)] s.n) (tief (- n 1))))
(tief 999)
```

Welche Methode ein Aufruf nimmt, sagt der Typ dort. `weiter` nimmt die für `Float`, und die ruft niemanden auf; in einem Kreis liegt hier nur `f`, mit 999 Aufrufen:

```fuga clean value=1005
(definterface Tief [t] (tief [(x t)] -> Int))
(instance Tief Float (tief [x] 7))
(instance Tief Int (tief [n] (weiter (float n))))
(defop weiter [(x Float)] -> Int (tief x))
(defop f [(n Int)] -> Int (if (< n 1) (tief 7) (+ 1 (f (- n 1)))))
(f 998)
```

In einem generischen `defop` kann es jede sein; deshalb liegen hier auch `weiter` und die Methode für `Int` in einem Kreis, und der 1001. Aufruf scheitert:

```fuga clean value=_
(definterface Tief [t] (tief [(x t)] -> Int))
(instance Tief Float (tief [x] 7))
(instance Tief Int (tief [n] (weiter (float n))))
(defop weiter [(x a)] -> Int :where [(Tief a)] (tief x))
(defop f [(n Int)] -> Int (if (< n 1) (tief 7) (+ 1 (f (- n 1)))))
(f 998)
```

Ruft ein Operator nur einen Parameter auf, zählt er nicht mit, auch wenn der in den Kreis führt. Hier liegen zwischen zwei Aufrufen von `f` je zwei von `h`; `f` scheitert beim 1001.:

```fuga clean value=999
(defop h [(g (Fn [Int] Int)) (n Int)] -> Int (g n))
(defop f [(n Int)] -> Int (if (< n 1) 0 (+ 1 (h (fn [y] (h f y)) (- n 1)))))
(f 999)
```

```fuga clean value=_
(defop h [(g (Fn [Int] Int)) (n Int)] -> Int (g n))
(defop f [(n Int)] -> Int (h (fn [y] (h f y)) n))
(f 1)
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

Der Lauf kennt die Aufrufe, in denen er gerade steht, jeden mit dem Ort seiner Instanz; sind es mehr als die Grenze, nur noch die in einem Kreis ([[PURE-30]]). Gezählt wird davon jeder, dessen `defop` oder Methode in einem Kreis liegt ([[PURE-25]]). Welche das sind, fragt es das ganze Programm (`PROGRAM` in [[53-purity]]): Von einem Namen im Körper geht es zu dem `defop`, den er nennt, vom Namen einer Methode zu der Methode der Instanz, die der Aufruf nimmt, und von dem, womit die Bibliothek mischt (`MIXING`), zu denen von `Lerp`, die dort mischen ([[IFACE-28]]). Das sagt der Typ dort ([[IFACE-11]], `TAKES`); in einem generischen `defop` kann es jede sein. Dem Aufruf eines Parameters oder eines Namens aus einem `let` folgt es nicht: Führt nur er in den Kreis zurück, zählt der Operator, der ihn aufruft, nicht mit.

```python
TAKES = []                # functions(use, method, facts) -> may the name of a method at this use mean this one? (59-interfaces)
MIXING = []               # the names of the library that mix two values, and those of a type of the program as its instance of Lerp says (IFACE-28)


def mixes(facts):
    """The head of each call with which the library mixes, as the use of a name."""
    return [replace(resolve(n.items[0], (), None), line=n.line) for n in facts.notes.get('forms', []) if n.items[0].text in MIXING and not unchecked(n, facts)]


def led_to(use, facts):
    """The defop on the top level or the methods of the instances the name at this use may lead to, each as its form; what
    mixes leads to those of Lerp."""
    b = use.binding
    if b is None:
        return [m for node in facts.notes.get('instance-forms', []) if use.name in MIXING and node.items[1].text == 'Lerp'
                for m in node.items[3:] if all(may(use, m, facts) for may in TAKES)]
    method = any(node.path == b.place for node in facts.notes.get('interfaces', []))
    if b.index is not None and not method or b.name in facts.notes.get('like-holes', ()):    # of a parameter or of a let; or which one it means shows only the repair (TYPE-33)
        return []
    if b.index is None:
        return [node for node, defined in facts.notes.get('defops', []) if defined is b]
    return [m for node in facts.notes.get('instance-forms', []) for m in node.items[3:]
            if m.items[0].text == b.name and all(may(use, m, facts) for may in TAKES)]


def forms_in_circle(facts):
    """The places of the defops and of the methods that lie in a circle of calls."""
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


def in_circle(env):
    """The same, asked by the run."""
    return forms_in_circle(gather(env.values[PROGRAM]))


def calls_in_circle(calls, env):
    """Those of the instances at these places whose defop or method lies in a circle."""
    circle = in_circle(env)
    return tuple(place for place in calls if written(place) in circle)
```
