---
type: rule
id: STATE-29
title: "`history`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-29 `history`

> `(history x :depth n)` ist die Liste der Werte von `x` bei dieser und den n − 1 vorigen Aktivierungen, der neueste zuerst.

Satz N29, die Antwort A auf Karte 4 ([[ADR-0113]]), aus `kern.md` K6. Platz 0 ist der Wert von jetzt, Platz k der von vor k Aktivierungen.

```fuga clean value=[1|1|1],[2|1|1],[3|2|1],[4|3|2]
(let [t (+ (prev t 0) 1)]
  (history t :depth 3))
```

```fuga clean value=[1],[2],[3]
(let [t (+ (prev t 0) 1)]
  (history t :depth 1))
```

Der Wert dieses Ticks zählt mit, und gezählt werden Aktivierungen: In einem Zweig, der pausiert, fehlen die Werte der Pause.

```fuga clean value=[1|1|1],[2|1|1],[0],[4|2|1],[5|4|2]
(let [t (+ (prev t 0) 1)]
  (if (= t 3) [0] (history t :depth 3)))
```

Was `prev` halten darf, darf auch hier hinein, auch ein Bild; dann ist es eine Liste von Bildern:

```fuga clean value=[2x1[1.0;1.0]|2x1[1.0;1.0]],[2x1[2.0;2.0]|2x1[1.0;1.0]] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (history (generate (rel 1.0) (fn [p] t)) :depth 2))
```

```fuga finding=E-FUNKTION-02@1
(history (fn [x] (+ x 1.0)) :depth 2)
```

Events leben einen Tick; über sie ist es der Fehler, den `prev` gibt ([[PREV-13]]). Was über mehrere Ticks reicht, sammelt `gather` ([[STATE-33]]).

```fuga finding=E-ZUSTAND-01@2
(defisland ohr :tick 60 :out [(beat (Events Float))] (send 0.0 -> beat))
(count (history (port ohr beat) :depth 2))
```

Die Tiefe steht hinter ihrem Wort:

```fuga finding=E-AUFRUF-01@1
(history 1 256)
```

```fuga finding=E-AUFRUF-01@1
(history 1)
```

Platz 0 zeigt den Wert, wie er ist. In den Verlauf geht statt einer Zahl, die nicht endlich ist, der Eintrag davor ([[STATE-46]]):

```fuga clean value=[1.0|1.0|1.0],[NaN|1.0|1.0],[3.0|1.0|1.0],[4.0|3.0|1.0]
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 0.0 0.0) (float t))]
  (history x :depth 3))
```

## Modell

```python
@state_operator(Signature('history', [Con('a')], {':depth': (INT, None)}, list_type(Con('a')), {'a': Con('a')}, function='E-FUNKTION-02'),
                'hält die vorigen Werte')
def step_history(before, node, run, x, depth):
    older = tuple(refilled(v, lambda: x, run) for v in before or () if not nothing_held(v))
    values = ((kept(x, node),) + tuple(from_cell(v) for v in older))[:depth]
    held = ((into_cell(x, *older[:1] or (None,), run),) + older)[:depth]      # STATE-46
    return Items(values + values[-1:] * (depth - len(values))), held         # STATE-30


@rule('STATE-29')
def kept_events(facts):
    """changed?, debounce and history keep their value for a later tick, as a prev does (PREV-13)."""
    heads = island_heads(facts.top)
    for node, x in over(facts, 'changed?', 'debounce', 'history'):
        if has_events(x, facts, heads) is True:
            yield Finding('E-ZUSTAND-01', node.line, f'{node.items[0].text} trüge Events in einen späteren Tick; Events leben einen Tick. '
                                                     'Sammle sie mit gather.')
```
