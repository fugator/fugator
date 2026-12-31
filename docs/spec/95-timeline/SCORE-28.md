---
type: rule
id: SCORE-28
title: "`(Edit A)`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-28 `(Edit A)`

> `(Edit A)` ist ein Enum der Bibliothek mit den Fällen `(Insert c)`, `(Remove n)` und `(Replace n c)`, mit `c` vom Typ `(Clip A)` und `n` vom Typ `Int`.

Karte 4 des Pakets ([[ADR-0195]]): „Mit einzelnen Griffen“. Ein Griff ist ein Wert, den ein Editor, eine Taste, eine andere Island oder ein LLM über MCP schickt. Wie `Result` ist er ein Enum, das jeder kennt:

```fuga clean value=[5|-3|4]
(defop zeile [(e (Edit Int))] -> Int
  (match e ((Insert c) c.what) ((Remove n) (- 0 n)) ((Replace n c) (+ n c.what))))
[(zeile (Insert (clip 5 (seconds 0)))) (zeile (Remove 3)) (zeile (Replace 3 (clip 1 (seconds 0))))]
```

```fuga finding=E-TYP-09@1,E-TYP-09@2,E-AUFRUF-02@3,E-TYP-09@4
(let [a (Insert 5)
      b (edit (score Int) [(Remove 1.0)])
      c (edit (score Int) [(Replace 1)])
      d (Replace (clip 1 (seconds 0)) 1)]
  1)
```

Hat er zu viele Teile, ist nur das der Fehler, auch wenn ein Teil offenlässt, was er trägt:

```fuga finding=E-AUFRUF-02@1
(let [a (Remove 1 (None))] 1)
```

Eine Liste trägt Griffe an einer Partitur, also alle mit einem Typ darin; ein `Remove` passt zu jedem:

```fuga finding=E-TYP-09@2
(let [a [(Remove 1) (Insert (clip 5 (seconds 0)))]
      b [(Insert (clip 5 (seconds 0))) (Insert (clip true (seconds 0)))]]
  1)
```

Wie jeder Fall mit Payload steht er nie ohne Klammern ([[ENUM-04]]):

```fuga finding=E-AUFRUF-02@1
(edit (score Int) [Remove])
```

Ein Griff geht durch einen Port wie jeder Wert:

```fuga clean value=0,3,7
(defisland hand :tick 60 :out [(griff (Edit Int) :init (Insert (clip 3 (seconds 0))))]
  (send (Insert (clip 7 (seconds 1))) -> griff))
(defisland b :tick 60 :in [(griff (Edit Int) :from hand)] :out [(w Int :init 0)]
  (send (match griff ((Insert c) c.what) ((Remove n) n) ((Replace n c) n)) -> w))
(port b w)
```

Auch das Drehbuch kann einen schicken; ist es keiner oder trägt er etwas anderes, hält das Modell an ([[PORT-17]]):

```fuga clean value=0,0,9
(defisland a :tick 60 :in [(e (Edit Int) :init (Remove 0))] :out [(n Int :init 0)]
  (send (match e ((Remove n) n) (_ 9)) -> n))
(port a n)
;; @ 1 a e (Insert (clip 1 (seconds 0)))
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(e (Edit Int) :init (Remove 0))] :out [(n Int :init 0)]
  (send (match e ((Remove n) n) (_ 9)) -> n))
(port a n)
;; @ 1 a e (Some 3)
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(e (Edit Int) :init (Remove 0))] :out [(n Int :init 0)]
  (send (match e ((Remove n) n) (_ 9)) -> n))
(port a n)
;; @ 1 a e (Insert (clip 1.0 (seconds 0)))
```

Ein `Remove` sagt nicht, was die Clips der Partitur tragen; am Eingang sagt es dessen Typ:

```fuga clean value=0,0,5
(defisland a :tick 60 :in [(e (Edit Float) :init (Remove 0))] :out [(n Int :init 0)]
  (send (match e ((Remove n) n) (_ 9)) -> n))
(port a n)
;; @ 1 a e (Remove 5)
```

Ein Pool auf der CPU trägt Griffe und Clips, wenn darin nur Werte fester Größe stehen ([[COLL-73]]), auch wo erst ein Aufruf sagt, was darin steht:

```fuga clean value=0
(count (pool (Edit Int) :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1
(count (pool (Edit (List Int)) :capacity 2 :domain :cpu))
```

```fuga clean value=0
(let [f (fn [x] (for-each [p (pool Int :capacity 1 :domain :cpu)] (Insert (clip x (seconds 0)))))]
  (count (f 1)))
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (for-each [p (pool Int :capacity 1 :domain :cpu)] (Insert (clip x (seconds 0)))))]
  (count (f [1])))
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (for-each [p (pool Int :capacity 1 :domain :cpu)] (clip x (seconds 0))))]
  (count (f [1])))
```

Ein Pool auf der GPU trägt keinen Clip, ob gesagt ist, was darin steht, oder nicht; hier sagt es auch niemand:

```fuga finding=E-TYP-01@1,E-TYP-09@1
(count (for-each [p (pool Int :capacity 1)] (clip (None) (seconds 0))))
```

Ein Schlüssel ist ein Griff nie ([[EACH-22]]), auch wo niemand sagt, was seine Clips tragen:

```fuga finding=E-TYP-02@1,W-HINWEIS-01@1
(for-each [e [(Remove 1)] :key e] 1)
```

`is` fragt nach einem seiner Fälle ([[LIB-56]]):

```fuga clean value=[true|false|false|false|true]
(defop legt [(e (Edit Int))] -> Bool (is e Insert))
(defop ersetzt [(e (Edit Int))] -> Bool (is e Replace))
[(legt (Insert (clip 1 (seconds 0)))) (legt (Remove 1)) (legt (Replace 1 (clip 1 (seconds 0))))
 (ersetzt (Remove 1)) (ersetzt (Replace 1 (clip 1 (seconds 0))))]
```

## Modell

```python
PAYLOADS_OF_EDIT = {'Insert': lambda a: [Con(CLIP, (a,))], 'Remove': lambda a: [INT], 'Replace': lambda a: [INT, Con(CLIP, (a,))]}


@typer(*PAYLOADS_OF_EDIT)
def type_edit_case(node, t):
    a, args = t.var(node.line, left='empty'), node.items[1:]
    wants, given = PAYLOADS_OF_EDIT[node.items[0].text](a), [type_of(x, t) for x in args]
    if len(given) != len(wants):
        t.report('E-AUFRUF-02', node.line, f'{node.items[0].text} hat {len(wants)} Teile im Payload, nach Position')
        t.give_up(*given)
        return Con(EDIT, (ANY,))
    for want, got, x in zip(wants, given, args):
        t.expect(want, got, x, f'der Payload von {node.items[0].text}')
    return Con(EDIT, (a,))


def edit_pattern(node, t):
    a = t.var(node.line)
    return Con(EDIT, (a,)), PAYLOADS_OF_EDIT[node.items[0].text](a)


library_calls(*PAYLOADS_OF_EDIT)
for case in PAYLOADS_OF_EDIT:
    FORMS[case] = lambda node, env, run: Case(node.items[0].text, tuple(library_values(node, env, run)))
    BARE[case] = lambda node, t: bare_name(node.text, t.use_at[node.path], t, f'der Fall {node.text} steht ohne Klammern: ({node.text})')
    LIBRARY_CASES[case] = edit_pattern
LIBRARY_PAYLOADS.update({'Insert': ('der Clip',), 'Remove': ('die Nummer',), 'Replace': ('die Nummer', 'der Clip')})
CASES.append(lambda typ, t: {case: parts(typ.args[0]) for case, parts in PAYLOADS_OF_EDIT.items()} if isinstance(typ, Con) and typ.name == EDIT and typ.args else None)
HOLDS[EDIT] = lambda value, args, holds: isinstance(value, Case) and value.name in PAYLOADS_OF_EDIT and every_of(
    isinstance(part, int) if want == INT else HOLDS[CLIP](part, args, holds) for want, part in zip(PAYLOADS_OF_EDIT[value.name](CARRIED), value.payload))
```
