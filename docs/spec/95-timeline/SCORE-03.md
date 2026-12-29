---
type: rule
id: SCORE-03
title: "`(Clip A)`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-03 `(Clip A)`

> Ein Clip einer Partitur ist ein Record der Bibliothek vom Typ `(Clip A)` mit den Feldern `nr`, ein `Int`, `what` vom Typ `A`, `at`, `until`, eine `(Option Duration)`, `from`, `fade-in` und `fade-out`; die übrigen sind `Duration`.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie `Quat` und `Pose` ([[POSE-25]]). Seine Felder liest und ändert man wie an jedem Record:

```fuga clean value=[-1.0|5.0|4.0|1.0|0.0|0.0|7.0]
(let [c (clip 5 (seconds 4.0) :from (seconds 1.0))
      d (with c :what 7)]
  [(float c.nr) (float c.what) (seconds c.at) (seconds c.from) (seconds c.fade-in) (seconds c.fade-out) (float d.what)])
```

```fuga clean value=[9.0|-1.0]
(let [f (fn [c] (match c.until ((Some u) (seconds u)) (_ -1.0)))]
  [(f (clip 5 (seconds 4.0) :until (Some (seconds 9.0)))) (f (clip 5 (seconds 4.0)))])
```

`what` trägt den Typ, den `(Clip A)` nennt, auch wenn `with` es ändert, und ein Feld, das es nicht gibt, ist ein Fehler:

```fuga finding=E-TYP-09@2,E-TYP-11@3
(let [c (clip 5 (seconds 4.0))
      d (with c :what true)
      e c.dauer]
  1)
```

Wer ihn nach Feldnamen baut, nennt jedes ([[TYPE-04]]):

```fuga finding=E-TYP-04@1
(let [c (Clip :what 1 :at (seconds 1))] c.what)
```

```fuga clean value=1
(let [c (Clip :nr 3 :what 1 :at (seconds 1) :until (None) :from (seconds 0) :fade-in (seconds 0) :fade-out (seconds 0))] c.what)
```

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [c (Clip :nr 3.0 :what 1 :at (seconds 1) :until (None)
              :from 0.0 :fade-in (seconds 0) :fade-out (seconds 0))]
  1)
```

Fehlt ein Feld, prüft er trotzdem, was in den anderen steht; die Meldung zu einem Wert nennt sein Feld:

```fuga finding=E-TYP-04@1,E-TYP-09@1
(let [c (Clip :nr 1 :what (sqrt true))] 1)
```

```fuga finding=E-TYP-04@1,E-TYP-09@1
(let [c (Clip (sqrt true))] 1)
```

```pycon
>>> [f.text for f in check_text('''(let [c (Clip :nr 1.0 :what 1 :at (seconds 1) :until (None) :from (seconds 0) :fade-in (seconds 0) :fade-out (seconds 0))]
...   1)''')[0]]
['das Feld nr von Clip: erwartet Int, ist Float']
```

Was kein Feld ist, meldet der Prüfer so, wo ein Ausdruck steht; auf der obersten Ebene liest er `(Clip film …)` als Deklaration, die er nicht kennt ([[FILE-76]]):

```fuga finding=E-TYP-04@2
(let [film 1]
  (Clip film :source "wal.mp4"))
```

Ein Clip geht durch einen Port wie jeder Wert:

```fuga clean value=0,0,7
(defisland hand :tick 60 :out [(c (Clip Int) :init (clip 0 (seconds 0)))]
  (send (clip 7 (seconds 1)) -> c))
(defisland b :tick 60 :in [(c (Clip Int) :from hand)] :out [(w Int :init 0)]
  (send c.what -> w))
(port b w)
```

Schickt ihn das Drehbuch, sieht ihn der Prüfer nicht; trägt er etwas anderes als der Port, hält das Modell an ([[PORT-17]]):

```fuga clean value=0,0,4
(defisland a :tick 60 :in [(c (Clip Int) :init (clip 0 (seconds 0)))] :out [(n Int :init 0)]
  (send c.what -> n))
(port a n)
;; @ 1 a c (clip 4 (seconds 0) :until (Some (seconds 3)))
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(c (Clip Int) :init (clip 0 (seconds 0)))] :out [(n Int :init 0)]
  (send c.what -> n))
(port a n)
;; @ 1 a c (clip 4.0 (seconds 0))
```

In einer `Timeline` heißt `Clip` etwas anderes: Dort nennt es eine Quelle und eine Zeit und ist kein Wert ([[LINE-05]]).

## Modell

```python
@typer(CLIP)
def type_clip_by_fields(node, t):
    """(Clip :nr … :what …): built by field names like every record of the library (POSE-25)."""
    what = t.var(node.line)
    fields, args = fields_of_clip(what), node.items[1:]
    given = pairs_of(args, [':' + f for f in fields])
    for word, a in zip(args[::2], args[1::2]) if given is not None else ():
        name = word.text[1:]
        t.expect(fields[name], type_of(a, t), a, f'das Feld {name} von Clip')
    if given is None or len(given) != len(fields):
        each_alone([a for a in args if not is_keyword(a)], t)
        t.report('E-TYP-04', node.line, f'Clip wird nach Feldnamen gebaut, jedes Feld genau einmal: {", ".join(fields)}')
        return Con(CLIP, (ANY,))
    return Con(CLIP, (what,))


library_calls(CLIP)
FORMS[CLIP] = lambda node, env, run: Builder(CLIP, tuple(fields_of_clip(None)))([a if is_keyword(a) else evaluate(a, env, run) for a in node.items[1:]], run, node)
HOLDS[CLIP] = lambda value, args, holds: isinstance(value, Record) and value.name == CLIP and every_of(
    isinstance(v, int) if name == 'nr' else holds(v, args[0]) if name == 'what' else isinstance(v, Case if name == 'until' else Duration)
    for name, v in value.fields)
```
