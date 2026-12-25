---
type: rule
id: FALLBACK-11
title: "Der Wert an einer Lampe"
status: decided
decisions:
  - "[[ADR-0125]]"
diagnostic: E-FREI-01
---
# FALLBACK-11 Der Wert an einer Lampe

> `x` in `(value x)` hat den Typ des Eintrags, bei `:count` den einer Lampe, und ist umgebungsfrei wie ein `:init` im Kopf einer Island ([[PORT-22]]).

Satz S14k zu P14 ([[ADR-0125]]). Der Wert gilt gerade dann, wenn das Programm nicht mehr rechnet; er kann also nichts lesen.

```fuga finding=E-TYP-09@2
(DmxOut buehne :universe 0 :in [(nebel Float :at 40
  :fallback [:hold 2.0 (value (rgb 1.0 0.0 0.0))])])
```

```fuga finding=E-FREI-01@3
(Control dunst :default 0.5)
(DmxOut buehne :universe 0 :in [(nebel Float :at 40
  :fallback [:hold 2.0 (value (control dunst))])])
```

```fuga finding=E-FREI-01@2
(DmxOut buehne :universe 0 :in [(nebel Float :at 40
  :fallback [(value (let [n (+ (prev n 0.0) 1.0)] n))])])
```

Rechnen darf er, und eine ganze Zahl ist an einem `Float` ein `Float` ([[NUM-08]]):

```fuga clean value=0
(defop halb [(x Float)] -> Float (* 0.5 x))
(DmxOut buehne :universe 0 :in [(nebel Float :at 40 :fallback [:hold 2.0 (value (halb 0.5)) 3.0 (value 1)])])
0
```

Bei `:count` ist es der Wert einer Lampe, und er gilt für jede:

```pycon
>>> islands = run_until("""(DmxOut buehne :universe 0 :in [(reihe Float :at 1 :count 3 :fallback [:hold 2.0 (value 1)])])
... (let [n (+ (prev n 0) 1)] (when (= n 1) (output buehne.reihe (list 0.0 0.2 0.4))))""", 1)
>>> [channels(islands, 'buehne', SECOND * s)[:4] for s in (1, 2)]
[[0, 51, 102, 0], [255, 255, 255, 0]]
```

```fuga finding=E-TYP-06@2
(DmxOut buehne :universe 0 :in [(reihe Float :at 1 :count 3
  :fallback [:hold 2.0 (value (list 0.0 0.0 0.0))])])
```

Scheitern darf `x` nicht, sonst hätte die Lampe gerade dann keinen Wert ([[FAIL-43]]). Steht darin noch ein Loch, sagt kein Satz, was sie leuchtet:

```pycon
>>> islands = run_until('(DmxOut buehne :universe 0 :in [(nebel Float :at 1 :fallback [:hold 2.0 (value _)])])', 1)
>>> channels(islands, 'buehne', SECOND * 2)
Traceback (most recent call last):
    ...
NotModelled: holes: was nebel neben dem Loch in (value _) leuchtet
```

Fehlt der Typ des Eintrags, sagt der Prüfer nur das ([[DEVICE-82]]):

```fuga finding=E-GERAET-02@1
(DmxOut buehne :universe 0 :in [(nebel Bool :at 40 :fallback [:hold 2.0 (value 0.0)])])
```

## Modell

```python
def values_of_chains(facts):
    """(entry, x) for each (value x) in the chain of a lamp."""
    return [(e, step.items[1]) for d, e in entry_types(facts, 'DmxOut')
            for step, lasts in chain_of(e.get(':fallback'), 'DmxOut') or () if is_form(step, 'value')]


@rule('FALLBACK-11')
def value_not_free(facts):
    places = environment_places(facts)
    for e, x in values_of_chains(facts):
        if found_in(x, places, facts):
            yield Finding('E-FREI-01', x.line, f'was {e.name.text} ohne neuen Wert leuchtet, liest, hat Zustand oder wirkt')


NEEDED.append(lambda facts: [(x, f'was {e.name.text} ohne neuen Wert leuchtet') for e, x in values_of_chains(facts)])


def types_of_chains(t):
    """What a lamp falls back to has its type."""
    for e, x in values_of_chains(t.facts):
        got = type_of(x, t)
        if text_of(e.type) in LAMP_TYPES:
            t.expect(type_from(e.type, t), got, x, f'was {e.name.text} ohne neuen Wert leuchtet')


DEFINE.append(types_of_chains)


def fallen_back(islands, sink, seconds):
    """The channels one lamp of this entry gets where a (value x) of its chain holds; None where what came last does."""
    step = step_now(chain_in(':show', sink), seconds, ())
    if not is_form(step, 'value'):
        return None
    value = tried(evaluate, step.items[1], defined_env(islands.trees), Run({}, {}, types=types_of(islands.trees)))
    if isinstance(value, NoValue):
        not_modelled('holes', f'was {sink.entry.name.text} neben dem Loch in {text_of(step)} leuchtet')
    return levels_of(value)
```
