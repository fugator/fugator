---
type: rule
id: STATE-52
title: "Wohin die Sekunden der Show gehen"
status: proposed
decisions:
  - "[[ADR-0180]]"
---
# STATE-52 Wohin die Sekunden der Show gehen

> Wohin die Zahl aus `(seconds t)` geht, verfolgt der Prüfer durch `+`, `-`, `*` und, wo sie geteilt wird, `/`, durch `floor-int`, `ceil-int`, `round-int` und `int`, durch `let` und `do` und durch Aufrufe eines `defop` oder `fn`.

Satz N5 zu beiden Karten ([[ADR-0180]], ohne eigene Karte). Ob ein Hinweis kommt, soll nicht daran hängen, ob jemand eine Zeile in einen Operator zieht. In allen Beispielen ist es der Hinweis aus [[STATE-53]], hier durch zwei Namen und eine Rechnung wie in der Diashow `i02`:

```fuga finding=W-HINWEIS-37@2
(let [takt (/ (seconds now) 8.0)
      rest (fract takt)]
  (* 8.0 rest))
```

```fuga finding=W-HINWEIS-37@2
(let [t (- (+ 1.0 (seconds now)))]
  (sin t))
```

```fuga finding=W-HINWEIS-37@1
(sin (let [t (seconds now)] (do (* 0.5 t))))
```

Auf eine ganze Zahl gerundet, wie es ein Takt tut:

```fuga finding=W-HINWEIS-37@2
(let [schlag (floor-int (* 2.0 (seconds now)))]
  (mod (+ schlag 1) 4))
```

```fuga finding=W-HINWEIS-37@1,W-HINWEIS-37@2,W-HINWEIS-37@3
(+ (mod (ceil-int (seconds now)) 4)
   (mod (round-int (seconds now)) 4)
   (mod (int (seconds now)) 4))
```

Durch einen Operator wie das Lichtband in SZ-08. Der Hinweis steht einmal in seinem Körper, auch wo ihn mehrere Aufrufe erreichen:

```fuga finding=W-HINWEIS-37@2
(defop band [(u Float) (t Float)] -> Float
  (abs (- u (fract (* 0.1 t)))))
(let [t (seconds now)]
  (+ (band 0.2 t) (band 0.7 t)))
```

Auch hinter einem Schlüsselwort:

```fuga finding=W-HINWEIS-37@2
(defop band [(u Float) :t (t Float :default 0.0)] -> Float
  (abs (- u (fract (* 0.1 t)))))
(band 0.2 :t (seconds now))
```

```fuga clean
(defop band [:u (u Float :default 0.0) :t (t Float :default 0.0)] -> Float
  (+ (fract (* 0.1 t)) u))
(band :u (seconds now))
```

Durch ein `fn`:

```fuga finding=W-HINWEIS-37@1
(let [welle (fn [k x] (* k (sin x)))]
  (welle 0.5 (seconds now)))
```

```fuga clean
(let [welle (fn [k x] (* k (sin x)))]
  (welle (seconds now) 0.5))
```

Und zurück aus einem Aufruf:

```fuga finding=W-HINWEIS-37@2
(defop zeit [] -> Float (* 0.5 (seconds now)))
(sin (zeit))
```

```fuga finding=W-HINWEIS-37@2
(let [zeit (fn [k] (* k (seconds now)))]
  (sin (zeit 0.5)))
```

Was durch einen Aufruf hineingeht, kommt nur aus diesem wieder heraus. Hier wird im `sin` nur eine feste Zahl gerechnet, und an dem anderen Aufruf wiederholt sich nichts:

```fuga clean
(defop skala [(x Float) (k Float)] -> Float (* x k))
(+ (sin (skala 1.0 3.0))
   (skala (seconds now) 0.1))
```

```fuga finding=W-HINWEIS-37@2
(defop skala [(x Float) (k Float)] -> Float (* x k))
(+ (sin (skala (seconds now) 0.1))
   (skala 1.0 3.0))
```

```fuga clean
(let [mal (fn [x k] (* x k))]
  (+ (fract (mal 0.3 0.5)) (mal (seconds now) 0.1)))
```

```fuga finding=W-HINWEIS-37@3
(defop innen [(x Float)] -> Float (* 2.0 x))
(defop aussen [(x Float)] -> Float (innen (+ 1.0 x)))
(+ (sin (aussen (seconds now)))
   (cos (innen 1.0))
   (cos (aussen 1.0)))
```

Auch durch einen Operator, der sich selbst aufruft:

```fuga finding=W-HINWEIS-37@2,W-KOSTEN-02@2,W-KOSTEN-02@3
(defop tiefer [(n Int) (t Float)] -> Float
  (if (< n 1) (sin t) (tiefer (- n 1) (* 2.0 t))))
(tiefer 2 (seconds now))
```

Weiter geht der Prüfer nicht. Was eine andere Rechnung aus der Zahl macht, ist eine neue Zahl, auch was herauskommt, wenn sie der Teiler ist:

```fuga clean
(sin (/ 1.0 (seconds now)))
```

```fuga clean
(sin (clamp (seconds now) 0.0 1.0))
```

## Modell

```python
def entered(calls, call):
    """The calls a value has gone in by, and this one; an operator that calls itself goes in once."""
    return calls if any(c.path == call.path for c in calls) else calls + (call,)


def last_into(form, calls, facts):
    """How many of these calls came before the last one that runs the body of this defop or fn; None where none does."""
    into = [call.path for call in calls_into(form, facts)]
    return next((k for k in reversed(range(len(calls))) if calls[k].path in into), None)


def reckoned_on(place, calls, facts):
    """The place of the calculation that makes its number from the one at this place, None where another number comes of it."""
    over = node_at(facts, place[:-1])
    head = built_in(over, facts)
    return over.path if head in ('+', '-', '*', 'floor-int', 'ceil-int', 'round-int', 'int') or head == '/' and place[-1] == 1 else None


def arriving(node, facts, on=reckoned_on):
    """(the place, the calls it has gone in by) wherever the number that this expression gives arrives, itself the first; on
    says through which calculations."""
    places = [(node.path, ())]
    for place, calls in places:                           # grows while it runs, each place once for the same calls
        over = node_at(facts, place[:-1]) if len(place) > 1 else None
        head = over.items[0].text if is_call(over) else None
        call, parameters = parameters_given(place, facts)
        more = [(value_place(place, facts), calls)]
        more += [(u.path, calls) for u in facts.uses if u.binding is not None and u.binding is let_binding(place, facts)]
        more += [(u.path, entered(calls, call)) for u in facts.uses if any(u.binding is b for b in parameters)]
        if over is not None and on(place, calls, facts) is not None:
            more.append((on(place, calls, facts), calls))
        if head in ('fn', 'defop') and over.items[-1].path == place:
            k = last_into(over, calls, facts)             # what a call puts in comes out there alone
            more += [(c.path, calls) for c in calls_into(over, facts)] if k is None else [(calls[k].path, calls[:k])]
        for p, inside in more:
            if not any(p == q and [c.path for c in inside] == [c.path for c in known] for q, known in places):
                places.append((p, inside))
    return places


def show_seconds(facts):
    """(the form, the number of its part, the calls, the time) for each part of a form where the number of (seconds t) of a
    time of the show arrives."""
    t = typing(facts)
    calls = [n for tree in facts.top for n in nodes_in(tree) if built_in(n, facts) == 'seconds' and len(n.items) == 2]
    return [(node_at(facts, p[:-1]), p[-1], inside, n.items[1]) for n in calls if final_type(n.items[1], t) == SHOW_TIME
            for p, inside in arriving(n, facts) if len(p) > 1]
```
