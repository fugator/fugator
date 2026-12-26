---
type: rule
id: CUE-08
title: "Kein Cue dieses Namens"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-02
---
# CUE-08 Kein Cue dieses Namens

> Nennt `Go` keine Cue-Liste oder `:cue` keinen ihrer Cues, meldet der Prüfer `E-CUE-02`.

Satz N8 zu P3 ([[ADR-0170]]). Eine Liste, die es nicht gibt, und einen Cue, den sie nicht hat:

```fuga finding=E-CUE-02@4,E-CUE-02@5 open=library
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.5}) (Cue 2 :start [puls]))
(Bindings Desk
  (Bind (key :a) (Go Main))
  (Bind (key :b) (Go M :cue 9))
  (Bind (key :c) (Go M :cue 2))
  (Bind (key :d) (Go M :cue 1)))
```

Kann die Liste aus einem Modul kommen, das nicht im Programm steht, meldet sie der Prüfer nicht ([[MOD-52]]):

```fuga finding=E-MODUL-01@1
(use ablauf)
(Bindings Desk (Bind (key :space) (Go Main)))
```

Im Programm braucht sie `use` (P3 in [[ADR-0170]], [[MOD-14]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use pult)
(Bindings Desk (Bind (key :space) (Go Main)))
;; ---
(module pult)
(use ablauf)
;; ---
(module ablauf)
(Control w :default 0.0 :range [0 1])
(Cues Main (Cue 1 :set {w 0.5}))
```

Die Liste darf nach der Taste kommen, die sie nennt:

```fuga clean
(Control w :default 0.0 :range [0 1])
(Bindings Desk (Bind (key :space) (Go M)) (Bind (key :a) (Go M :cue 2)))
(Cues M (Cue 1 :set {w 0.5}) (Cue 2 :set {w 1.0}))
```

## Modell

```python
@rule('CUE-08')
def no_such_cue(facts):
    for name, key in [go_of(a) for a in actions_in(facts.top) if go_of(a) is not None]:
        tree = next((t for t in lists_of(facts.top, 'Cues') if t.items[1].text == name.text), None)
        if tree is None and not from_elsewhere(name, facts):
            yield Finding('E-CUE-02', name.line, f'es gibt keine Cue-Liste {name.text}')
        elif tree is not None and key is not None and text_of(key) not in [k for cue, k in keys_in(tree)]:
            yield Finding('E-CUE-02', key.line, f'{name.text} hat keinen Cue {text_of(key)}')
```
