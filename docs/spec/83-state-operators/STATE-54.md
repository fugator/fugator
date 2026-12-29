---
type: rule
id: STATE-54
title: "Hinweis: Tempo mal Zeit"
status: proposed
decisions:
  - "[[ADR-0180]]"
diagnostic: W-HINWEIS-38
---
# STATE-54 Hinweis: Tempo mal Zeit

> Geht die Zahl aus `(seconds t)` einer `ShowTime` in ein `*` neben einem Faktor, der einen `Control`, einen `Trigger`, einen Port oder eine Spur liest, oder in ein `/` über einem solchen Teiler, gibt der Prüfer dort den Hinweis `W-HINWEIS-38`, der `time-scaled` nennt.

Satz N7, die Antwort A auf Karte 1 ([[ADR-0180]]). Nach einer Stunde bei 120 Schlägen je Minute ist es Schlag 7200. Dreht jemand auf 121, wäre es sofort Schlag 7260. Mit [[STATE-48]] geht es von 7200 aus weiter:

```fuga finding=W-HINWEIS-38@2
(Control bpm :default 120.0 :range [40 200])
(* (seconds now) (/ (control bpm) 60.0))
```

```fuga clean value=0.0,0.03333333507180214
(Control bpm :default 120.0 :range [40 200])
(seconds (time-scaled (/ (control bpm) 60.0)))
```

Auch über einem Teiler, mit weiteren Faktoren und hinter `smooth`:

```fuga finding=W-HINWEIS-38@2
(Control dauer :default 8.0 :range [1 20])
(/ (seconds now) (control dauer))
```

```fuga finding=W-HINWEIS-38@2
(Control tempo :default 1.0 :range [0 4])
(* 0.5 (smooth (control tempo) 0.1) (+ 1.0 (seconds now)))
```

Der Faktor darf den Regler auch über einen Namen oder einen Aufruf lesen, so wie die Zeit über einen kommen darf ([[STATE-52]]):

```fuga finding=W-HINWEIS-38@4
(Control tempo :default 1.0 :range [0 4])
(let [schnell (* 2.0 (control tempo))
      v       (max schnell 0.1)]
  (* v (seconds now)))
```

```fuga finding=W-HINWEIS-38@3
(Control tempo :default 1.0 :range [0 4])
(defop phase [(v Float) (t Float)] -> Float
  (* v t))
(phase (control tempo) (seconds now))
```

```fuga finding=W-HINWEIS-38@3
(Control tempo :default 1.0 :range [0 4])
(defop phase [(t Float) :v (v Float :default 1.0)] -> Float
  (* v t))
(phase (seconds now) :v (control tempo))
```

```fuga finding=W-HINWEIS-38@4
(Control tempo :default 1.0 :range [0 4])
(defop takt [] -> Float (* 2.0 (control tempo)))
(let [f (fn [v t] v)]
  (* (takt) (seconds now)))
```

```fuga finding=W-HINWEIS-38@2
(Control tempo :default 1.0 :range [0 4])
(let [f (fn [v t] (* v t))]
  (f (control tempo) (seconds now)))
```

```fuga finding=W-HINWEIS-38@2
(Control tempo :default 1.0 :range [0 4])
(let [f (fn [t v] (* v t))]
  (f (seconds now) (control tempo)))
```

```fuga clean
(Control hell :default 1.0 :range [0 4])
(let [f (fn [v k t] (+ k (* v t)))]
  (f 0.5 (control hell) (seconds now)))
```

```fuga finding=W-HINWEIS-38@3
(Control tempo :default 1.0 :range [0 4])
(+ 1.0 (let [v (control tempo)]
         (* v (seconds now))))
```

Ebenso über einen Namen aus einem `match` oder einem `for-each`:

```fuga finding=W-HINWEIS-38@5
(defenum Szene (Intro) (Drop (tempo Float)))
(Control szene :default (Intro))
(match (control szene)
  ((Intro) 0.0)
  ((Drop v) (* v (seconds now))))
```

```fuga finding=W-HINWEIS-38@4,W-KOSTEN-02@3
(Control links :default 1.0 :range [0 4])
(Control rechts :default 1.0 :range [0 4])
(for-each [v [(control links) (control rechts)]]
  (* v (seconds now)))
```

Es zählt der Aufruf, durch den die Zeit kommt. Hier stellt der Regler nie das Tempo:

```fuga clean
(Control hell :default 1.0 :range [0 4])
(defop mal [(v Float) (t Float)] -> Float (* v t))
(+ (mal (control hell) 0.5) (mal 0.2 (seconds now)))
```

```fuga clean
(Control hell :default 1.0 :range [0 4])
(defop doppelt [(x Float)] -> Float (* 2.0 x))
(+ (doppelt (control hell)) (* (doppelt 0.1) (seconds now)))
```

```fuga finding=W-HINWEIS-38@4
(Control tempo :default 1.0 :range [0 4])
(defop mal [(v Float) (t Float)] -> Float (* v t))
(defop doppelt [(x Float)] -> Float (* 2.0 x))
(+ (doppelt 0.1) (* (doppelt (control tempo)) (seconds now)))
```

```fuga finding=W-HINWEIS-38@3
(Control tempo :default 1.0 :range [0 4])
(defop aussen [(v Float)] -> Float
  (let [innen (fn [t] (* v t))] (innen (seconds now))))
(aussen (control tempo))
```

Ein Trigger, ein Port, der Eingang einer Island und eine Spur ändern das Tempo ebenso:

```fuga finding=W-HINWEIS-38@3
(Trigger schneller)
(let [v (if (fired? schneller) (+ (prev v 1.0) 1.0) (prev v 1.0))]
  (* v (seconds now)))
```

```fuga finding=W-HINWEIS-38@2
(OscIn pult :port 9000 :out [(tempo Float :init 1.0)])
(* (port pult tempo) (seconds now))
```

```fuga finding=W-HINWEIS-38@4
(Control tempo :default 1.0 :range [0 4])
(defisland licht :tick 60
  :in [(tempo Float :from show :init 1.0)] :out [(x Float :init 0.0)]
  (send (* tempo (seconds now)) -> x))
(port licht x)
```

```fuga finding=W-HINWEIS-38@2
(Timeline stueck (Track tempo (Key 0:00 1.0) (Key 1:00 2.0)))
(* (track stueck.tempo (playhead stueck)) (seconds now))
```

Ein Faktor, der sich nicht ändert, lässt nichts springen, auch einer je Texel nicht:

```fuga clean
(* 0.2 (seconds now))
```

```fuga clean size=2x1
(generate (rel 1.0) (fn [p] (* p.uv.x (seconds now))))
```

Ein Regler, der etwas anderes stellt als das Tempo, auch nicht:

```fuga clean
(Control hoehe :default 1.0 :range [0 4])
(+ (control hoehe) (* 0.2 (seconds now)))
```

```fuga clean
(Control hoehe :default 1.0 :range [0 4])
(* (control hoehe) (clamp (seconds now) 0.0 1.0))
```

Steht die Zeit im Teiler, ist sie kein Takt, wie herum man es auch schreibt:

```fuga clean
(Control weg :default 1.0 :range [0 4])
(/ (control weg) (+ 1.0 (seconds now)))
```

```fuga clean
(Control weg :default 1.0 :range [0 4])
(* (control weg) (/ 1.0 (+ 1.0 (seconds now))))
```

Der Hinweis nennt keinen Text der Stelle, denn auch ein bloßes `*` als Funktion kann es sein ([[LIB-63]]):

```pycon
>>> [f.text.split(': ')[0] for f in tempo_times_time(gather(read('(Control x :default 1.0 :range [0 4])\n(let [mal *] (mal (control x) (seconds now)))')))]
['Tempo mal Zeit']
```

Welches `takt` gemeint ist und ob es `tempo` liest, zeigt erst die Reparatur ([[TYPE-33]]), welches auch oben steht:

```fuga finding=E-NAME-02@3
(Control tempo :default 1.0 :range [0 4])
(defop takt [] -> Float (control tempo))
(defop takt [] -> Float 1.0)
(* (takt) (seconds now))
```

```fuga finding=E-NAME-02@3
(Control tempo :default 1.0 :range [0 4])
(defop takt [] -> Float 1.0)
(defop takt [] -> Float (control tempo))
(* (takt) (seconds now))
```

## Modell

```python
def met_in(node, calls, facts, sought, runs=any, seen=()):
    """Does what is sought stand in this expression, in the body these calls run: itself, in what gives a name in it its
    value, or in the body of an operator it calls? Where several calls run a body, in any of them or in all."""
    if any(sought(n) for n in nodes_in(node)):
        return True
    uses = [u for u in facts.uses if u.binding is not None and lies_in(u.path, node.path)]
    now = (node.path, [c.path for c in calls])
    given = [value_given(u, calls, facts) for u in uses if now not in seen]
    return any(values and runs(met_in(x, inside, facts, sought, runs, seen + (now,)) for x, inside in values) for values in given)


def changes_in_the_show(node, calls, facts):
    """Does this expression, in the body these calls run, read a Control, a Trigger, a port or a track?"""
    inputs = {u.path for u in facts.uses for i, entry in facts.notes.get('inputs', []) if u.binding is i}
    return met_in(node, calls, facts, lambda n: n.path in inputs or built_in(n, facts) in ('control', 'port', 'fired?', 'track'))


def handed(call, defop, name):
    """What this call gives a parameter: its argument, or the default behind :default."""
    default = [p.items[3] for word, p in param_parts(defop_parts(defop)[1])[1] if p.items[0].text == name and len(p.items) == 4]
    return [a for n, a in passed(call, defop) if n == name] or default


def value_given(use, calls, facts):
    """(the expression, the calls whose body it stands in) for what gives a name its value: what a let binds to it, the
    argument of the call that runs this body or the default, the text of a defop, the collections of a for-each, what a match compares."""
    b = use.binding
    form = node_at(facts, b.place)
    head = form.items[0].text if is_call(form) else None
    if head in ('fn', 'defop') and b.index is not None:
        k = last_into(form, calls, facts)
        runs = [(call, ()) for call in calls_into(form, facts)] if k is None else [(calls[k], calls[:k])]
        return [(a, before) for call, before in runs for a in (handed(call, form, b.name) if head == 'defop'
                                                               else call.items[1 + b.index:][:1])]
    inside = entered(calls, node_at(facts, use.path[:-1])) if use.path[-1] == 0 else calls      # the head of a call
    value = form if b.index is None else form.items[1] if head == 'for-each' else let_value(b, facts)
    if value is None and len(b.place) > 1:                # a case: the form around it compares its first argument
        value = node_at(facts, b.place[:-1]).items[1]
    return [] if value is None else [(value, inside)]


@rule('STATE-54')
def tempo_times_time(facts):
    for node in dict.fromkeys(node for node, k, calls, time in show_seconds(facts)
                              if built_in(node, facts) == '*' or built_in(node, facts) == '/' and k == 1
                              if any(changes_in_the_show(x, calls, facts) for i, x in enumerate(node.items) if i not in (0, k))):
        yield Finding('W-HINWEIS-38', node.line, 'Tempo mal Zeit: Ändert sich der Faktor, springt der Wert, je länger die Show läuft, desto weiter; '
                                                 '(time-scaled tempo) geht von dort weiter, wo sie steht')
```
