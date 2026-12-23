---
type: rule
id: COLL-22
title: "append hängt die Elemente einer Sammlung an"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-22 `append` hängt die Elemente einer Sammlung an

> `(append xs ys)` hängt die Elemente der Sammlung `ys` an `xs` an, an einen Pool in die niedrigsten freien Plätze.

N5 ([[ADR-0052]], Karte zu F4). Das Beispiel aus dem Dokument:

```fuga clean value=[1|2|3|4]
(append (list 1 2) (list 3 4))
```

`ys` darf eine Liste, eine `Seq` oder ein Pool sein, und `xs` eine Liste oder ein Pool:

```fuga clean value=[9|0|1]
(append [9] (range 2))
```

Im Dokument stand ein Pool mit vier Plätzen, belegt an 0 und 2, an den drei neue Elemente gehängt werden: Die ersten beiden kommen an 1 und 3, das dritte verfällt ([[COLL-25]]). Mit Zahlen:

```fuga clean value=<0|7|2|8>
(append (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
                (fn [p] (= (mod p 2) 0)))
        [7 8 9])
```

Ein Element an der Stelle von `ys` ist ein Fehler ([[COLL-27]]). Was `append` an einem Element macht, sagen die Typen, und das Modell hält an:

```fuga finding=E-TYP-07@1
(append 1 [2])
```

Ebenso, wenn die Elemente von `ys` einen anderen Typ haben als die von `xs`, auch an einer leeren Liste mit ihrem Typ:

```fuga finding=E-TYP-09@1
(append (list Int) [1.5])
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(append (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) [1])
```

## Modell

Eine `Seq` als Ziel ist ein Fehler ([[COLL-65]]); an eine Liste und an einen Pool hängt `append` hier an.

```python
@form('append')
def eval_append(node, env, run):
    xs, ys = [evaluate(a, env, run) for a in call_parts(node)[0]]
    no_events(xs, f'append in Zeile {node.line}')
    news = elements(ys, node)
    if isinstance(xs, Pool):
        return filled(xs, news, node)
    return Items(elements(xs, node) + news)
```
