---
type: rule
id: CUE-45
title: "Was nicht an eine Taste passt"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-03
---
# CUE-45 Was nicht an eine Taste passt

> Steht hinter `(key :t)` weder eine Aktion noch ein Trigger, meldet der Prüfer `E-CUE-03`.

Satz N45 zu P9 ([[ADR-0170]]). Ein Control, eine Zahl und ein Ausdruck, der rechnet. Eine Aktion, die das Modell nicht kennt, hält es an:

```fuga finding=E-CUE-03@4,E-CUE-03@5,E-CUE-03@6 open=library
(Control w :default 0.0 :range [0 1])
(Trigger neu)
(Bindings Desk (Bind (key :a) neu)
  (Bind (key :b) w)
  (Bind (key :c) 1)
  (Bind (key :d) (+ 1 2))
  (Bind (key :e) (Release w)))
```

Ein Trigger und jede der drei Aktionen:

```fuga clean
(Trigger neu)
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.5}))
(defisland welt :tick 120 :in [(cmd (Events Int))] (count cmd))
(Bindings Desk (Bind (key :a) neu) (Bind (key :b) (Go M)) (Bind (key :c) (Send welt cmd 1)) (Bind (key :d) (Panic)))
```

## Modell

```python
@rule('CUE-45')
def unfit_for_a_key(facts):
    for bind, source, does in binds_in(facts.top):
        if source[0] == 'key' and not is_action(does) and text_of(does) not in heads_in(facts).triggers and not from_elsewhere(does, facts):
            yield Finding('E-CUE-03', bind.line, f'{text_of(does)} ist weder eine Aktion noch ein Trigger')
```
