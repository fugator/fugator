---
type: rule
id: TEXT-34
title: "`chars`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-34 `chars`

> `(chars s)` ist die Liste der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29 in ihrer Folge, jedes ein `String`.

Satz N90 aus Nachtrag 5, zu P21 und Karte 4 ([[ADR-0112]]): Ein Zeichen ist, was man als eins sieht. Einen eigenen Typ hat es nicht.

```fuga clean value=["F"|"u"|"g"|"a"]
(chars "Fuga")
```

```fuga clean value=[]
(chars "")
```

Was `first`, `last`, `at`, `take`, `drop` und `reverse` an einer Liste tun, tun sie auch hier:

```fuga clean value="a"
(or-else (last (chars "Fuga")) "")
```

```fuga clean value="u"
(or-else (at (chars "Fuga") 1) "")
```

```fuga clean value="Titel"
(join (drop (chars "# Titel") 2) "")
```

```fuga clean value="aguF"
(join (reverse (chars "Fuga")) "")
```

`(count (chars s))` ist `(graphemes s)` ([[TEXT-29]]), und `join` setzt den Text wieder zusammen ([[TEXT-23]]):

```pycon
>>> def zeichen(s):
...     return list(run_program(read(f'(chars "{s}")'), 1)[0])
>>> [len(c) for c in zeichen('Zoe\u0308')], [len(c) for c in zeichen('\U0001F468\u200D\U0001F469\u200D\U0001F467!')]
([1, 1, 2], [5, 1])
>>> ''.join(zeichen('Zoe\u0308')) == 'Zoe\u0308'
True
```

Die Prüfziffer einer ISBN: jede dreizehnte Ziffer so, dass die Summe durch zehn teilbar ist.

```fuga clean value=[true|false|false]
(defop gueltig [(isbn String)] -> Bool
  (let [ziffern (flatten (for-each [c (chars isbn)] (match (parse-int c) ((Some n) [n]) ((None) (list Int)))))]
    (and (= (count ziffern) 13)
         (= 0 (mod (sum (for-each [z ziffern :index i] (* z (if (= (mod i 2) 0) 1 3)))) 10)))))
[(gueltig "978-3-16-148410-0") (gueltig "978-3-16-148410-1") (gueltig "978 3 16 148411")]
```

```fuga finding=E-TYP-09@1
(count (chars 12))
```

## Modell

```python
list_signature('chars', [STRING], list_type(STRING))


@form('chars')
def eval_chars(node, env, run):
    (s,) = library_values('chars', node, env, run)
    return Items(clusters(s, node))
```
