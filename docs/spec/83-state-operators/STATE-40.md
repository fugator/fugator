---
type: rule
id: STATE-40
title: "Eine Zeit in einer Zelle auf der GPU"
status: proposed
decisions:
  - "[[ADR-0150]]"
diagnostic: E-TYP-09
---
# STATE-40 Eine Zeit in einer Zelle auf der GPU

> Hält ein GPU-Körper bis zum nächsten Tick eine `Duration` oder eine `ShowTime`, auch in einem anderen Wert, ist es `E-TYP-09`.

Satz N5 ([[ADR-0150]]), Karte zu [[NR-125]]. So gilt es für Pools und Bilder schon ([[GPU-84]]), und eine Zeit ist kein Texel-Typ ([[RASTER-90]]). `time-true`, `since-enter`, `debounce` und `pulse-rate` halten eine `Duration`; auf der CPU gehen sie:

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (time-true (< 0.0 p)))))
```

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (debounce p 0.1)))
```

```fuga clean value=<0.0|0.0>,<0.01666666753590107|0.01666666753590107> ticks=2
(let [ps (pool Float :capacity 2 :domain :cpu :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (time-true (< 0.0 p)))))
```

Wer je Teilchen Zeit braucht, zählt sie in einem `Float`. Der wird über Stunden ungenau, über das Leben eines Teilchens nicht:

```fuga clean value=gpu<0.01666666753590107|0.01666666753590107>,gpu<0.03333333507180214|0.03333333507180214>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (let [alter (+ (prev alter 0.0) (seconds tick-dt))] alter)))
```

Lesen darf der Körper eine Zeit; halten darf er sie weder mit `prev` noch mit `every-when` oder `changed?`:

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (let [d (+ (prev d (seconds 0)) tick-dt)] (seconds d))))
```

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (every-when (< p 1.0) tick-dt))))
```

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (changed? tick-dt) 1.0 0.0)))
```

Ein `every-when`, das eine Zahl daraus rechnet, hält die Zahl:

```fuga clean value=gpu<0.01666666753590107|0.01666666753590107>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (every-when (< p 1.0) (seconds tick-dt))))
```

Auch in einem Record, einem Paar oder hinter `Some` ist es eine Zeit:

```fuga finding=E-TYP-09@4
(defrecord Spur (seit Duration) (x Float))
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps]
    (let [s (prev s (Spur :seit (seconds 1) :x p))] s.x)))
```

```fuga finding=E-TYP-09@3
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps]
    (let [s (prev s (Some now))] p)))
```

Die Zelle, die ein `prev` liest, gehört zu seinem Namen. Ist der außerhalb gebunden, hält der Körper nichts; er liest einen Wert, der für jedes Teilchen derselbe ist:

```fuga clean value=gpu<0.01666666753590107|0.01666666753590107>
(let [n  tick-dt
      ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (prev n tick-dt))))
```

Einen solchen Namen kann auch ein Loch noch nennen ([[TYPE-35]]):

```fuga clean value=_ unfinished=2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (prev _ tick-dt))))
```

Steht die Zelle in einem Operator, den der Körper aufruft, steht der Fehler am Aufruf, wie jeder in einem GPU-Körper ([[GPU-24]]):

```fuga finding=E-TYP-09@4
(defop hell-seit [(p Float)] -> Float
  (seconds (time-true (< 0.0 p))))
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (hell-seit p)))
```

Die Zelle für einen Parameter gehört zum Körper seines Operators, also ist es auch hier der Fehler:

```fuga finding=E-TYP-09@3
(defop vorher [(d Duration)] -> Float (seconds (prev d (seconds 0))))
(for-each [p (pool Float :capacity 2)]
  (vorher tick-dt))
```

## Modell

```python
def held_there(facts):
    """What a cell holds, as (the node with its type, how it reads, the place whose state it is): the start of a prev, whose
    cell is that of the name it reads, the body of an every-when, and what an operator of this chapter compares with the next tick."""
    starts = [(p.start, p.head, p.target.binding.place if p.target and p.target.binding else p.place) for p in facts.notes.get('prevs', [])
              if p.start is not None and not p.unclear]      # else the name may be one from outside (TYPE-35)
    bodies = [(w, 'every-when', w.path) for w in facts.notes.get('every-whens', [])]
    calls = [(node.items[1], node.items[0].text, node.path) for node, what in facts.notes.get('state-calls', []) if len(node.items) > 1]
    return starts + bodies + calls


@rule('STATE-40')
def timed_on_the_gpu(facts):
    t, lines = typing(facts), {}
    found = [(node, node.items[0].text, node.path) for node, what in facts.notes.get('state-calls', []) if node.items[0].text in TIMED]
    for node, head, place in held_there(facts):
        typ = final_type(node, t)
        if any(typ == time or carries(typ, time, t) for time in (DURATION, SHOW_TIME)):
            found.append((node, head, place))
    for node, head, place in found:
        for line in reported(node, [body for body in gpu_bodies(facts) if binds_in(place, body[0], facts)]):
            lines.setdefault(line, f'{head} hält eine Zeit in einem GPU-Körper; dort zählt ein Float mit (seconds tick-dt)')
    for line, text in sorted(lines.items()):
        if ('E-TYP-09', line) not in t.found:
            yield Finding('E-TYP-09', line, text)
```
