---
type: rule
id: CUE-44
title: "Was nicht an einen Regler passt"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-03
---
# CUE-44 Was nicht an einen Regler passt

> Steht hinter `(midi-cc n)` etwas anderes als ein Control vom Typ `Float` mit `:range`, meldet der Prüfer `E-CUE-03`.

Satz N44 zu P9 ([[ADR-0170]]). Ohne `:range` weiß niemand, wo der Weg des Reglers endet:

```fuga finding=E-CUE-03@6,E-CUE-03@7,E-CUE-03@8,E-CUE-03@9
(Control w :default 0.0 :range [0 1])
(Control t :default 1.0)
(Control n :default 1 :range [0 4])
(Trigger neu)
(Bindings Desk (Bind (midi-cc 1) w)
  (Bind (midi-cc 2) t)
  (Bind (midi-cc 3) n)
  (Bind (midi-cc 4) neu)
  (Bind (midi-cc 5) (Panic)))
```

```fuga finding=E-CUE-03@1
(Bindings Desk (Bind (midi-cc 1) wobble))
```

```fuga finding=E-MODUL-01@1
(use regler)
(Bindings Desk (Bind (midi-cc 1) wobble))
```

Ein Control aus einem anderen Modul braucht `use` (P3 in [[ADR-0170]], [[MOD-14]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use mitte)
(Bindings Desk (Bind (midi-cc 1) w))
;; ---
(module mitte)
(use regler)
;; ---
(module regler)
(Control w :default 0.0 :range [0 1])
```

Mit `:range`, auch unter null:

```fuga clean
(Control schwung :default 0.0 :range [-0.3 0.3])
(Bindings Desk (Bind (midi-cc 1) schwung))
```

Eine `0` neben `1.0` ist auch ein `Float` ([[SRC-10]]). Wo der Prüfer den Typ nicht kennt, meldet er nichts: an einem Loch und an einem Namen, den es zweimal gibt ([[MOD-15]]):

```fuga clean
(Control w :default 0 :range [0.0 1.0])
(Bindings Desk (Bind (midi-cc 1) w))
```

```fuga open=holes unfinished=1
(Control w :default _ :range [0 1])
(Bindings Desk (Bind (midi-cc 1) w))
```

```fuga finding=E-NAME-02@2
(Control w :default 0.0 :range [0 1])
(Control w :default 1 :range [0 1])
(Bindings Desk (Bind (midi-cc 1) w))
```

## Modell

```python
@rule('CUE-44')
def unfit_for_a_fader(facts):
    for bind, source, does in binds_in(facts.top):
        control = next((n for n in facts.notes.get('controls', []) if n.items[1].text == text_of(does)), None)
        if control is not None and option(read_parts(control, 1)[1], ':range') is not None and resolved(control_type(does.text, typing(facts))) in (FLOAT, ANY):
            continue
        if source[0] == 'midi-cc' and not from_elsewhere(does, facts):
            yield Finding('E-CUE-03', bind.line, f'{text_of(does)} ist kein Control vom Typ Float mit :range')
```
