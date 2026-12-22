---
type: rule
id: POSE-25
title: "`Quat`, `Pose` und `Hit` bauen"
status: decided
decisions:
  - "[[ADR-0105]]"
diagnostic: E-TYP-04
implementation: "`build_library_record` in [[POSE-25]] meldet den Befund, wenn der Prüfer den Aufruf typisiert, wie `build_record` in [[56-records]]"
---
# POSE-25 `Quat`, `Pose` und `Hit` bauen

> Ein Aufruf mit dem Namen `Quat`, `Pose` oder `Hit` baut diesen Record nach Feldnamen wie einen eigenen Record ([[REC-01]], [[REC-02]]).

Beim Bau festgelegt ([[ADR-0105]], „Abweichungen vom Dokument“): Das Dokument schreibt `(Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)` in seinen Beispielen, sagt aber in keinem Satz, wie ein Record der Bibliothek gebaut wird; [[REC-01]] sagt es für einen eigenen, und Records der Bibliothek gehören nach Z4 von [[ADR-0036]] zur Bibliothek. Die Paare stehen in beliebiger Reihenfolge, jedes Feld genau einmal, auch wo `pose` eine Vorgabe kennt ([[REC-02]]):

```fuga clean value=1.0
(let [q (Quat :z 1.0 :y 0.0 :x 0.0 :w 0.0)] q.z)
```

```pycon
>>> first_value('(let [e (Pose :pos (vec3 1.0 0.0 0.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 2.0)] e)')
'(Pose :pos (1.0 0.0 0.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 2.0)'
>>> first_value('(let [h (Hit :pos (vec2 0.5 0.25) :scale 1.0)] h)')
'(Hit :pos (0.5 0.25) :scale 1.0)'
```

```fuga finding=E-TYP-04@1
(let [r (Quat :w 1.0 :x 0.0 :y 0.0)] r)
```

```fuga finding=E-TYP-04@1
(let [r (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0 :z 1.0)] r)
```

```fuga finding=E-TYP-04@1
(let [r (Pose :pos (vec3 1.0 0.0 0.0) :scale 2.0)] r)
```

```fuga finding=E-TYP-04@1
(let [r (Quat 1.0 0.0 0.0 0.0)] r)
```

Am Feld wird sein Typ erwartet ([[TYPE-05]]):

```fuga finding=E-TYP-09@1
(let [r (Hit :pos (vec3 0.5 0.25 0.0) :scale 1.0)] r)
```

Auch sonst stehen sie, wo ein Record steht. `with` kopiert eine Pose mit einem anderen Feld ([[REC-09]]), und ein `Hit` ist mit seinem `pos` ein Eckpunkt ([[DRAW-06]]), so dass `fit-curve` aus den Treffern von `project` eine Kurve macht, deren Breite mit der Größe geht:

```fuga clean value=2.0
(let [e (with (pose) :scale 2.0)] e.scale)
```

```fuga finding=E-TYP-04@1
(let [e (with (pose) :yaw 2.0)] e)
```

```pycon
>>> first_value('(fit-curve (list (Hit :pos (vec2 0.0 0.0) :scale 1.0) (Hit :pos (vec2 3.0 0.0) :scale 4.0)) :tolerance 0.01)')
'curve[(Hit :pos (0.0 0.0) :scale 1.0)|(Hit :pos (1.0 0.0) :scale 2.0)|(Hit :pos (2.0 0.0) :scale 3.0)|(Hit :pos (3.0 0.0) :scale 4.0)]'
```

Ein `Quat` hat kein `pos` und ist darum kein Eckpunkt ([[DRAW-07]]):

```fuga finding=E-ZEICHNEN-01@1
(let [k (curve (list Quat))] 1)
```

Ein eigener Record desselben Namens verdeckt den der Bibliothek ([[MOD-30]]), wie in der klassischen Fassung der Marionette:

```fuga clean value=0.5
(defrecord Quat (a Float) (b Float))
(let [q (Quat :a 0.5 :b 1.0)] q.a)
```

## Modell

```python
def build_library_record(name, node, t):
    """As build_record in 56-records: by field names, every field once (E-TYP-04), each value with its field's type."""
    fields, args = LIBRARY_RECORDS[name], node.items[1:]
    given = pairs_of(args, [':' + f for f in fields])
    for k, a in enumerate(args):
        if not is_keyword(a):
            got = type_of(a, t)
            if given is not None:
                word = args[k - 1].text[1:]
                t.expect(fields[word], got, a.line, f'das Feld {word} von {name}')
            else:
                t.give_up(got)
    if given is None or len(given) != len(fields):
        t.report('E-TYP-04', node.line, f'{name} wird nach Feldnamen gebaut, jedes Feld genau einmal: {", ".join(fields)}')
    return Con(name)


def eval_library_record(node, env, run):
    name, given = node.items[0].text, {word[1:]: evaluate(v, env, run) for word, v in call_parts(node)[1].items()}
    return Record(name, tuple((f, given[f]) for f in LIBRARY_RECORDS[name]))


for name in LIBRARY_RECORDS:
    library_calls(name)
    TYPERS[name] = lambda node, t, name=name: build_library_record(name, node, t)
    FORMS[name] = eval_library_record
```
