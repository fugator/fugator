---
type: rule
id: EFFECT-22
title: "output über einen Aufruf im Körper eines every-when"
status: decided
diagnostic: W-HINWEIS-10
decisions:
  - "[[ADR-0071]]"
---
# EFFECT-22 `output` über einen Aufruf im Körper eines `every-when`

> Erreicht ein Aufruf im Körper eines `every-when` ein `output`, auch über weitere Aufrufe, steht der Hinweis am Aufruf und nennt den Weg.

Der Satz N14 aus [[ADR-0071]]; er beantwortet [[NR-67]] mit Antwort 2 (Karte 7). Der Hinweis ist der aus [[EFFECT-11]], `W-HINWEIS-10`. Hier steht der Hinweis in Zeile 4, am Aufruf von `zeige`:

```fuga finding=W-HINWEIS-10@4 value=() effects=2x1[1.0;1.0]->main size=2x1
(defop zeige [] -> Unit
  (output main (generate (rel 1.0) (fn [p] 1.0))))
(every-when true
  (zeige))
```

Über einen weiteren Operator steht er ebenso am Aufruf im Körper, hier in Zeile 6, und nennt `weiter` und `zeige`:

```fuga finding=W-HINWEIS-10@6 value=() effects=2x1[1.0;1.0]->main size=2x1
(defop zeige [] -> Unit
  (output main (generate (rel 1.0) (fn [p] 1.0))))
(defop weiter [] -> Unit
  (zeige))
(every-when true
  (weiter))
```

Ruft nur die oberste Ebene den Operator auf, gibt es keinen Hinweis:

```fuga clean value=() effects=2x1[1.0;1.0]->main size=2x1
(defop zeige [] -> Unit
  (output main (generate (rel 1.0) (fn [p] 1.0))))
(zeige)
```

## Modell

Der Körper eines `every-when` sind die Ausdrücke nach der Bedingung, ebenso bei `every` (`everys` in [[44-every-when]]).

```python
def way_to_output(defop, facts, seen=()):
    """The names of the defops from this one to one whose body holds an output, also through calls; None where there is none."""
    name = defop.items[1].text
    if any(lies_in(o.path, defop.path) for o in facts.notes.get('outputs', [])):
        return [name]
    for call, callee in operator_calls(facts):
        if lies_in(call.path, defop.path) and callee.path not in seen + (defop.path,):
            rest = way_to_output(callee, facts, seen + (defop.path,))
            if rest is not None:
                return [name] + rest
    return None


@rule('EFFECT-22')
def output_through_calls(facts):
    bodies = [e.path for node in facts.notes.get('every-whens', []) + facts.notes.get('everys', []) for e in node.items[2:]]
    for call, callee in operator_calls(facts):
        way = way_to_output(callee, facts) if any(lies_in(call.path, b) for b in bodies) else None
        if way is not None:
            yield Finding('W-HINWEIS-10', call.line, f"der Aufruf im Körper eines every-when erreicht ein output: {' -> '.join(way)}")
```

Der Weg nennt die Operatoren vom Aufruf bis zum `output`:

```pycon
>>> [(f.line, f.text) for f in output_through_calls(gather(read('(defop zeige [] -> Unit\n  (output main 1))\n(defop weiter [] -> Unit\n  (zeige))\n(every-when true\n  (weiter))')))]
[(6, 'der Aufruf im Körper eines every-when erreicht ein output: weiter -> zeige')]
```

Ein Operator, der sich selbst aufruft und kein `output` hat, erreicht keines:

```pycon
>>> list(output_through_calls(gather(read('(defop immer [] -> Unit\n  (immer))\n(every-when true\n  (immer))'))))
[]
```
