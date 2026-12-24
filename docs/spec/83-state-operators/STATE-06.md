---
type: rule
id: STATE-06
title: "`changed?`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-06 `changed?`

> `(changed? x)` ist wahr, wenn `x` bitweise ein anderer Wert ist als bei der vorigen Aktivierung, auch wenn einer der beiden nicht endlich ist.

Satz N6 zu P3 und W6 ([[ADR-0113]]), wie [[INCR-10]] es für „geändert“ sagt. Weil es Bits vergleicht, braucht es kein `Eq` und nimmt auch Listen, Records und Kurven.

```fuga clean value=false,true,false,true,false
(let [t (+ (prev t 0) 1)]
  (changed? (/ t 2)))
```

0.0 und -0.0 sind gleich, aber nicht dieselben Bits:

```fuga clean value=false,false,true,false,false
(let [t (+ (prev t 0) 1)]
  (changed? (if (< t 3) 0.0 -0.0)))
```

```fuga clean value=false,false,true,false,false
(let [t (+ (prev t 0) 1)]
  (changed? [1 (/ t 3)]))
```

```fuga clean value=false,false,true,false
(defrecord Punkt (x Float) (y Float))
(let [t (+ (prev t 0) 1)]
  (changed? (Punkt :x 1.0 :y (if (< t 3) 0.0 2.0))))
```

Mit einem Startwert, der die Entstehung mitzählen soll, schreibt man `(entered?)` dazu:

```fuga clean value=true,true,false,true,false
(let [t (+ (prev t 0) 1)]
  (or (entered?) (changed? (/ t 2))))
```

Eine Funktion steht in keiner Zelle ([[FN-27]]):

```fuga finding=E-FUNKTION-02@1
(changed? (fn [x] (+ x 1.0)))
```

Ändert ein Swap den Typ von `x`, sagt E17, was mit der Zelle wird ([[SWAP-11]]):

```fuga clean open=shapes ticks=3
(let [b (changed? 1)] b)
;; === swap 2
(let [b (changed? "a")] b)
```

```fuga clean value=false,false,true ticks=3
(let [b (changed? 1)] b)
;; === swap 2
(let [b (changed? 2)] b)
```

NaN rechnet das Modell nicht (Kasten `non-finite` in [[20-expressions]]). Nach dem Satz gibt ein `x`, das 1.0, NaN, NaN, 2.0 ist, falsch, wahr, falsch, wahr: `changed?` behält den Wert, den `x` wirklich hatte. Mit einem `prev` geschrieben wäre es falsch, wahr, wahr, wahr, denn eine Zelle nimmt kein NaN an (kern 4.1 Nr. 8).

```fuga clean open=non-finite ticks=2
(let [t (+ (prev t 0) 1)]
  (changed? (if (< t 2) 1.0 (/ 0.0 0.0))))
```

## Modell

```python
def same_bits(a, b):
    """Are two values of one type the same bit for bit (INCR-10)?"""
    return repr(a) == repr(b)


def with_gpu(value):
    """Is the value one on the GPU, or does it hold one: a list, a case, a record, also one of rasters, a pair or a map?"""
    parts = (value.payload if isinstance(value, Case) else [v for name, v in value.fields] if isinstance(value, (Record, Layers))
             else [value.first, value.second] if isinstance(value, PairValue) else [v for k, v in value.entries] if isinstance(value, MapValue)
             else value if isinstance(value, Items) else ())
    return isinstance(value, Raster) or isinstance(value, Pool) and value.gpu or any(with_gpu(v) for v in parts)


def compared(x, node):
    """What changed? and debounce compare lies on the CPU (STATE-07); elsewhere the text is silent (NR-121)."""
    if isinstance(x, Raster):
        not_modelled('raster-signatures', f'ein Raster in Zeile {node.line}, das der Text nicht zeigt')
    if with_gpu(x):
        open_question('NR-121', f'{node.items[0].text} in Zeile {node.line} über einem Wert, in dem einer der GPU steckt')
    return kept(x, node)


@state_operator(Signature('changed?', [Con('a')], {}, BOOL, {'a': Con('a')}, function='E-FUNKTION-02'), 'hält den vorigen Wert')
def step_changed(before, node, run, x):
    compared(x, node)
    return before is not None and not same_bits(before[0], x), (x,)


HELD_TOO['changed?'] = (1,)     # its cell holds x, and its value is a Bool
```
