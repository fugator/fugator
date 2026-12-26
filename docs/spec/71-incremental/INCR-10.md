---
type: rule
id: INCR-10
title: "Bitweise ein anderer Wert"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
---
# INCR-10 Bitweise ein anderer Wert

> Ein Wert ändert sich, wenn er neu gerechnet oder neu geliefert wird und danach bitweise ein anderer ist als davor.

Der fünfte Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). Bitweise heißt auch bei Listen, Records und Enums: Sie unterscheiden sich in ihrer Form oder in den Bits einer Zahl darin; `-0.0` ist nicht `0.0` (P3, wie [[ZS-10]]). Der Wert einer Zelle wird in jedem Tick ihres Kontexts neu geliefert (P4, [[INCR-09]]).

`z` ist 0.0, 0.0, −0.0, −0.0, und `(= 0.0 -0.0)` gibt `true`; die Bits unterscheiden sich, und der `for-each` läuft in Tick 3. Seine Elemente sind dann −0.0 und −0.0, und `(+ x 1.0)` gibt 1.0 wie vorher; der `fold` läuft in Tick 3, weil sich `xs` geändert hat:

```fuga clean value=1.0,1.0,1.0,1.0
(let [n  (+ (prev n 0) 1)
      z  (if (< n 3) 0.0 -0.0)
      xs (for-each [i [1.0 2.0]] (* i z))]
  (fold 1.0 xs (fn [a x] (/ a (+ x 1.0)))))
```

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       z  (if (< n 3) 0.0 -0.0)
...       xs (for-each [i [1.0 2.0]] (* i z))]
...   (fold 1.0 xs (fn [a x] (/ a (+ x 1.0)))))''')
L S L S  (for-each [i [1.0 2.0]] (* i z))
L S S S  [1.0 2.0]
L S L S  (fold 1.0 xs (fn [a x] (/ a (+ x 1.0))))
```

## Modell

Was an einem Wert für eine Änderung zählt: der Wert als Text, auf das Bit wie bei [[ZS-10]]. Ein Raster gilt in jedem Tick als neu gerechnet oder geliefert ([[INCR-11]]), außer es ist ein kleines Ergebnis einer Bindung, das sein Verbraucher mitrechnet ([[INCR-33]]); eine Funktion zählt mit dem, was sie einfängt ([[INCR-12]]), ein Operator und eine Methode mit ihrem Text, wo ihr Name steht ([[INCR-09]]); an Events zählt auch, wann sie ankamen. Eine Bindung, die noch wartet, und eine, die ein Raster hält, zählen mit den Eingängen ihres Ausdrucks; dazu gehört, was er beim Rechnen liest ([[INCR-09]]).

```python
def value_of(report, value, run):
    """What of a value counts for a change."""
    if isinstance(value, Waiting) and (not value.done or isinstance(value.value, Raster)):
        return {**inputs(report, value.expression, value.env, value.run), 'reads': value.read}
    if isinstance(value, Waiting):
        return value_of(report, value.value, run)
    if isinstance(value, Function):
        return inputs(report, value.node, value.env, run)
    if isinstance(value, (Operator, Method)):
        return None                                      # its code counts where its name stands (code_of)
    if isinstance(value, (Bare, Bound)):
        return code_of(report.trees, value.name.path if isinstance(value, Bare) else value.method.path)
    return ('gpu', report.tick) if isinstance(value, Raster) else (repr(value), [e.at for e in contents(value) if isinstance(e, Events)])
```
