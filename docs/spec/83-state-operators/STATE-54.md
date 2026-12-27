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

Der Faktor darf durch Namen und Aufrufe kommen, wie die Zeit ([[STATE-52]]):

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

Steht die Zeit im Teiler, ist sie kein Takt:

```fuga clean
(Control weg :default 1.0 :range [0 4])
(/ (control weg) (+ 1.0 (seconds now)))
```

## Modell

```python
def changes_in_the_show(node, facts, seen=()):
    """Does this expression read a Control, a Trigger, a port or a track: itself, what a let or a call gives a name in it, or
    the body of an operator it names?"""
    if any(built_in(n, facts) in ('control', 'port', 'fired?', 'track') for n in nodes_in(node)):
        return True
    names = [u.binding for u in facts.uses if u.binding is not None and lies_in(u.path, node.path) and name_key(u.binding) not in seen]
    if any(b is i for b in names for i, entry in facts.notes.get('inputs', [])):
        return True
    return any(changes_in_the_show(x, facts, seen + (name_key(b),)) for b in names for x in given_to(b, facts))


def given_to(b, facts):
    """What gives a name its value: the expression a let binds to it, the arguments of the calls for a parameter, and for the
    name of a defop its text."""
    form = node_at(facts, b.place)
    head = form.items[0].text if is_call(form) else None
    if head == 'defop' and b.index is None:
        return [form]
    if head == 'defop':
        return [a for call in calls_into(form, facts) for name, a in passed(call, form) if name == b.name]
    if head == 'fn':
        return [call.items[1 + b.index] for call in calls_into(form, facts) if len(call.items) > 1 + b.index]
    value = let_value(b, facts)
    return [] if value is None else [value]


@rule('STATE-54')
def tempo_times_time(facts):
    found = []
    for node, k in show_seconds(facts):
        head = built_in(node, facts)
        if head == '*' or head == '/' and k == 1:
            if any(changes_in_the_show(x, facts) for i, x in enumerate(node.items) if i not in (0, k)):
                found.append(node)
    for node in dict.fromkeys(found):
        yield Finding('W-HINWEIS-38', node.line, f'{text_of(node)}: Ändert sich der Faktor, springt der Wert, je länger die Show läuft, desto weiter; '
                                                 '(time-scaled tempo) geht von dort weiter, wo sie steht')
```
