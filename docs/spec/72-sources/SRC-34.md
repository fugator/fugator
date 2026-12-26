---
type: rule
id: SRC-34
title: "Ein Bereich, der nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0162]]"
diagnostic: E-QUELLE-01
---
# SRC-34 Ein Bereich, der nicht endlich ist

> Sind an einem Control mit `:range` der `:default` und die beiden Grenzen nicht alle endlich, meldet der Prüfer `E-QUELLE-01`.

Satz N41 zu P6 ([[ADR-0162]]).

```fuga finding=E-QUELLE-01@1
(Control c :default (/ 0.0 0.0) :range [0 1])
```

```fuga finding=E-QUELLE-01@1
(Control c :default 0.5 :range [0 (/ 1.0 0.0)])
```

```fuga finding=E-QUELLE-01@1
(Control c :default 0.5 :range [(/ -1.0 0.0) 1])
```

Was sonst im Programm falsch ist, meldet der Prüfer daneben ([[FIND-02]]):

```fuga finding=E-QUELLE-01@1,E-TYP-09@2
(Control c :default (/ 0.0 0.0) :range [0 1])
(+ 1 true)
```

Sind alle drei endlich, ist jede Grenze recht, auch eine weit draußen:

```fuga clean value=0.5
(Control c :default 0.5 :range [0 100000000000000000000000000000000000000.0])
(control c)
```

Trifft noch ein Satz zu, meldet er seinen Befund dazu, wie bei [[SRC-13]]. Unendlich liegt außerhalb jedes Bereichs, der nicht selbst bis dahin reicht ([[SRC-12]]); NaN liegt weder darin noch außerhalb:

```fuga finding=E-QUELLE-01@1,E-QUELLE-01@1
(Control c :default (/ 1.0 0.0) :range [0 1])
```

Steht ein solcher Wert als Literal da, meldet der Prüfer ihn auch als Startwert ([[FINITE-19]]):

```fuga finding=E-QUELLE-01@1,E-QUELLE-01@1,E-ZUSTAND-03@1
(Control c :default 400000000000000000000000000000000000000.0 :range [0 1])
```

Ohne `:range` gilt der neutrale Wert ([[FINITE-18]]). Der Befund nennt den Bereich, wie der Prüfer ihn rechnet:

```pycon
>>> list(range_without_end(gather(read('(Control c :default 0.5 :range [0 (/ 1.0 0.0)])'))))
[Finding(code='E-QUELLE-01', line=1, text=':default 0.5 und :range [0.0 inf] sind nicht alle endlich')]
```

## Modell

```python
@rule('SRC-34')
def range_without_end(facts):
    for node in facts.notes.get('controls', []):
        default, lo, hi, slew = numbers_of(node, facts) or (None, None, None, None)
        if lo is not None and not all(math.isfinite(v) for v in (default, lo, hi)):
            yield Finding('E-QUELLE-01', node.line, f':default {show_value(default)} und :range [{show_value(lo)} {show_value(hi)}] '
                                                    'sind nicht alle endlich')
```
