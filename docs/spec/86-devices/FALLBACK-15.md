---
type: rule
id: FALLBACK-15
title: "Ein Ersatz, der nicht endlich ist"
status: proposed
decisions:
  - "[[ADR-0176]]"
diagnostic: E-GERAET-02
---
# FALLBACK-15 Ein Ersatz, der nicht endlich ist

> Ist `x` in `(value x)` Unendlich oder NaN, meldet der Prüfer `E-GERAET-02`.

Zu #895, Punkt 4 ([[ADR-0176]]). Was eine Lampe leuchtet, wenn das Programm nicht mehr rechnet, steht vor der Show fest: `x` liest nichts ([[FALLBACK-11]]) und scheitert nicht ([[FAIL-43]]). Also lässt es sich beim Prüfen ausrechnen, wie der `:default` eines Controls ([[SRC-34]]). Bei einem gewöhnlichen Wert bliebe der Kanal, wie er ist ([[DEVICE-99]]); hier hieße das, dass der Nebel weiterläuft.

```fuga finding=E-GERAET-02@2
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [:hold 2.0 (value (/ 1.0 0.0))])])
```

```fuga finding=E-GERAET-02@4
(defop anteil [(teile Float) (ganzes Float)] -> Float
  (/ teile ganzes))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [:hold 2.0 (value (anteil 0.0 0.0))])])
```

Bei einer Farbe zählt jeder Teil:

```fuga finding=E-GERAET-02@1
(DmxOut buehne :universe 1 :in [(wand Color :at 1 :fallback [:hold 2.0 (value (rgb 0.0 (/ 1.0 0.0) 0.0))])])
```

Was über 1.0 liegt, ist endlich und leuchtet voll ([[DEVICE-85]]):

```fuga clean
(DmxOut buehne :universe 1 :in [(notlicht Float :at 41 :fallback [:hold 5.0 (value (/ 3.0 2.0))])])
```

Der Fehler steht an jedem solchen `(value x)`, auch wenn der Schritt nie an die Reihe kommt:

```fuga finding=E-GERAET-02@1
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [:hold (value (/ 1.0 0.0))])])
```

Hat `x` schon einen anderen Fehler oder ein Loch, rechnet der Prüfer es nicht:

```fuga finding=E-TYP-09@1
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [:hold 2.0 (value (/ 1.0 "0"))])])
```

```fuga clean open=holes unfinished=1
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [:hold 2.0 (value (/ 1.0 _))])])
```

Auch über einen Operator, der nicht so geschrieben ist, wie er es muss, rechnet er nicht. Der Befund steht dort und nur dort ([[FIND-07]]):

```fuga finding=E-FORM-03@1
(defop halb [x] -> Float (* 0.5 x))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [(value (halb 0.5))])])
```

```fuga finding=E-FORM-03@1
(defop halb [(x Float)] Float (* 0.5 x))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [(value (halb 0.5))])])
```

```fuga finding=E-FORM-03@1
(defop halb [_] -> Float 0.5)
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [(value (halb 0.5))])])
```

```fuga finding=E-FORM-03@1
(defop halb [x] -> Float (* 0.5 x))
(defop viertel [(y Float)] -> Float (halb (halb y)))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [(value (viertel 0.5))])])
```

Hält das Modell beim Rechnen an, sagt auch der Prüfer, dass er es nicht weiß:

```fuga clean open=unicode
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [:hold 2.0 (value (if (= (upper "ɤ") "A") 1.0 0.0))])])
```

## Modell

```python
def value_of_chain(x, facts, program):
    """What x is worth, computed beside the definitions alone; None where the checker does not compute it. Where the model
    stops on the way, the checker says so."""
    if faulty(x.path, facts) or incomplete(x, facts):
        return None
    try:
        value = tried(evaluate, x, defined_env(tuple(facts.top)), Run({}, {}, types=types_of(tuple(facts.top))))
    except (Unspecified, RecursionError) as stop:         # the stack of Python ends before the limit of PURE-59
        return leave_open(program, getattr(stop, 'question', 'depth'), f'was {text_of(x)} in Zeile {x.line} wert ist')
    return None if isinstance(value, NoValue) else value


@rule('FALLBACK-15')
def fallback_without_end(facts):
    if facts.notes.get('chains-alone'):                   # value_of_chain asks the checker about these facts
        return
    for declaration in (d for d in facts.notes.get('devices', []) if d.items[0].text == 'DmxOut'):
        alone = by_itself([declaration], facts)[1]
        alone.notes['chains-alone'] = True
        for (e, x), (_, by) in zip([v for v in values_of_chains(facts) if lies_in(v[1].path, declaration.path)], values_of_chains(alone)):
            value = value_of_chain(by, alone, facts)
            if value is not None and None in levels_of(value):
                yield Finding('E-GERAET-02', x.line, f'was {e.name.text} ohne neuen Wert leuchtet, ist nicht endlich: {show_value(value)}')
```
