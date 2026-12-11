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

```fuga clean open=signatures
(append 1 [2])
```

Ebenso, wenn die Elemente von `ys` einen anderen Typ haben als die von `xs`, auch an einer leeren Liste mit ihrem Typ:

```fuga clean open=signatures
(append (list Int) [1.5])
```

## Modell

Was `append` an einer `Seq` als Ziel tut, ist offen ([[NR-71]]). Das Modell hält dort an: der Prüfer, wo der Text zeigt, dass eine `Seq` das Ziel sein kann, auch nur in einem Zweig eines `if` oder in einem Aufruf einer Funktion (Abschnitt „Was der Text über eine Sammlung zeigt“ in [[64-collections]]), und das Rechnen, wo sie ankommt.

```python
@rule('COLL-22')
def append_to_seq(facts):
    for node in facts.notes.get('operations', []):
        args = call_parts(node)[0]
        if node.items[0].text == 'append' and args and 'seq' in kinds_of(args[0], facts, calls=True):
            open_question('NR-71', f'append in Zeile {node.line} an eine Seq')
    return []


@form('append')
def eval_append(node, env, run):
    xs, ys = [evaluate(a, env, run) for a in call_parts(node)[0]]
    news = elements(ys, node)
    if isinstance(xs, Pool):
        return filled(xs, news, node)
    values = elements(xs, node)
    if xs.seq:
        open_question('NR-71', f'append in Zeile {node.line} an eine Seq')
    return items(values + news, f'append in Zeile {node.line}', xs.kind, ys.kind)
```
