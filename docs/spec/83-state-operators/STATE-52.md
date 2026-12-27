---
type: rule
id: STATE-52
title: "Wohin die Sekunden der Show gehen"
status: proposed
decisions:
  - "[[ADR-0180]]"
---
# STATE-52 Wohin die Sekunden der Show gehen

> Wohin die Zahl aus `(seconds t)` geht, verfolgt der Prüfer durch `+`, `-`, `*` und `/`, durch `let` und `do`, durch Namen und durch Aufrufe eines `defop` oder `fn`.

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

Auch durch einen Operator, der sich selbst aufruft:

```fuga finding=W-HINWEIS-37@2,W-KOSTEN-02@2,W-KOSTEN-02@3
(defop tiefer [(n Int) (t Float)] -> Float
  (if (< n 1) (sin t) (tiefer (- n 1) (* 2.0 t))))
(tiefer 2 (seconds now))
```

Weiter geht der Prüfer nicht. Was eine andere Rechnung aus der Zahl macht, etwa eine ganze Zahl, ist eine neue Zahl:

```fuga clean
(sin (float (floor-int (seconds now))))
```

```fuga clean
(sin (clamp (seconds now) 0.0 1.0))
```

## Modell

```python
def arriving(node, facts):
    """The places where the number that this expression gives arrives, itself the first."""
    places = [node.path]
    for place in places:                                  # grows while it runs, each place once
        over = node_at(facts, place[:-1]) if len(place) > 1 else None
        head = over.items[0].text if is_call(over) else None
        bound = [b for b in [let_binding(place, facts)] if b is not None] + parameters_given(place, facts)[1]
        more = [value_place(place, facts)] + [u.path for u in facts.uses if any(u.binding is b for b in bound)]
        if head in ('+', '-', '*', '/') and built_in(over, facts):
            more.append(over.path)
        if head in ('fn', 'defop') and over.items[-1].path == place:
            more += [call.path for call in calls_into(over, facts)]
        places += [p for p in dict.fromkeys(more) if p not in places]
    return places


def show_seconds(facts):
    """(the form, the number of its part) for each part of a form where the number of (seconds t) of a time of the show arrives."""
    t = typing(facts)
    calls = [n for tree in facts.top for n in nodes_in(tree) if built_in(n, facts) == 'seconds' and len(n.items) == 2]
    places = dict.fromkeys(p for n in calls if final_type(n.items[1], t) == SHOW_TIME for p in arriving(n, facts) if len(p) > 1)
    return [(node_at(facts, p[:-1]), p[-1]) for p in places]
```
