---
type: rule
id: CUE-43
title: "Zweimal dieselbe Quelle"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-01
---
# CUE-43 Zweimal dieselbe Quelle

> Nennen zwei `Bind` eines Programms dieselbe Quelle, meldet der Prüfer am zweiten `E-CUE-01`.

Satz N43 zu P9 ([[ADR-0170]]). Auch in zwei Deklarationen, denn das Pult ist eines:

```fuga finding=E-CUE-01@4,E-CUE-01@5
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.5}))
(Bindings Desk (Bind (key :space) (Go M)) (Bind (midi-cc 1) w))
(Bindings Zweites (Bind (key :space) (Panic))
  (Bind (midi-cc 01) w) (Bind (key :a) (Panic)))
```

Eine Taste und ein Regler mit derselben Ziffer sind zwei Quellen:

```fuga clean
(Control w :default 0.0 :range [0 1])
(Bindings Desk (Bind (key :1) (Panic)) (Bind (midi-cc 1) w) (Bind (midi-cc 2) w))
```

## Modell

```python
@rule('CUE-43')
def source_twice(facts):
    for bind, source in later_ones([(b, source) for b, source, does in binds_in(facts.top)]):
        yield Finding('E-CUE-01', bind.line, 'an ({} {}) hängt schon etwas'.format(*source))
```
