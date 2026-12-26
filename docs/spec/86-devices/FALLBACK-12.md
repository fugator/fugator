---
type: rule
id: FALLBACK-12
title: "Was keine Kette ist"
status: decided
decisions:
  - "[[ADR-0125]]"
diagnostic: E-GERAET-02
---
# FALLBACK-12 Was keine Kette ist

> Steht hinter `:fallback` etwas anderes, ist es `E-GERAET-02`.

Satz S14l zu P14 ([[ADR-0125]]).

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback []))
```

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback :black))
```

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback (:last-frame 2.0)))
```

Eine Dauer steht hinter einem Schritt, ist größer als 0 und steht dort einmal:

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback [:last-frame -1.0 :black]))
```

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback [:last-frame 0.0 :black]))
```

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback [2.0 :last-frame]))
```

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback [:last-frame 2.0 3.0 :black]))
```

Mit einer kurzen Dauer und ohne eine ist ein Schritt richtig geschrieben:

```fuga clean value=1
(Venue Foyer (Output wand :display 1 :fallback [:last-frame 0.5 (still "pause.png") :black]))
1
```

Der Fehler nennt den Ausgang und was dort stehen darf:

```pycon
>>> [f.text for f in no_chain(gather(read('(Venue Foyer (Output wand :display 1 :fallback :black))')))]
['das :fallback von wand ist keine Kette aus :last-frame, :black und (still …), je mit einer Dauer über 0 oder ohne']
```

Ein Standbild nennt eine Datei, und ein Wert ist einer:

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback [(still 3)]))
```

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :fallback [(still "a.png" "b.png")]))
```

```fuga finding=E-GERAET-02@2
(DmxOut buehne :universe 0 :in [(front Float :at 1)
  (nebel Float :at 40 :fallback 0.0)])
```

Mit einem Loch als Schritt kann es noch eine Kette werden, mit einem `if` als Schritt nicht, was immer in dessen Loch kommt ([[FIND-18]]):

```fuga clean open=holes unfinished=1
(DmxOut buehne :universe 0 :in [(nebel Float :at 40 :fallback [_ (value 0.0)])])
```

```fuga finding=E-GERAET-02@1
(DmxOut buehne :universe 0 :in [(nebel Float :at 40 :fallback [(if _ :hold :black) (value 0.0)])])
```

## Modell

```python
@rule('FALLBACK-12')
def no_chain(facts):
    outputs = [(o.items[1].text, option(read_parts(o, 1)[1], ':fallback'), 'Output') for t, shown_ in places(facts.top) for o in shown_]
    for name, written, kind in outputs + [(e.name.text, e.get(':fallback'), 'DmxOut') for d, e in entry_types(facts, 'DmxOut')]:
        if written is not None and chain_of(written, kind) is None and not with_hole(written):
            words, form = STEPS[kind]
            yield Finding('E-GERAET-02', written.line, f'das :fallback von {name} ist keine Kette aus {", ".join(words)} und ({form} …), je mit einer Dauer über 0 oder ohne')
```
