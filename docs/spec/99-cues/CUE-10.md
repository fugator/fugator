---
type: rule
id: CUE-10
title: "Der Typ eines Werts"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-TYP-09
implementation: "`type_values` im Block Modell unten; die Typen vergleicht `expect` in [[54-types]]"
---
# CUE-10 Der Typ eines Werts

> Hat ein Wert dort nicht den Typ des Controls, meldet der Prüfer `E-TYP-09`.

Satz N10 zu P5 ([[ADR-0170]]). Der Typ eines Controls ist der seines `:default` ([[SRC-25]]):

```fuga finding=E-TYP-09@3,E-TYP-09@4
(Control w :default 0.0 :range [0 1])
(Control modus :default (Ruhe))
(Presets Looks (Preset sturm {w true}))
(Cues M (Cue 1 :set {modus 0.5}))
(defenum Modus (Ruhe) (Sturm))
```

Eine Zahl ohne Punkt gilt an einem `Float` wie überall ([[NUM-10]]):

```fuga clean value=0.0,0.0,1.0,1.0
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1}))
(control w)
;; @ 2 (Go M)
```

Ohne `:default` sagt es sein Leser ([[SRC-29]]):

```fuga finding=E-TYP-09@2
(Control text)
(Cues M (Cue 1 :set {text 0.5}))
(control text :init "")
```

## Modell

```python
def type_values(t):
    """What a Preset or a :set writes has the type of its control."""
    for c, value in pairs_in(t.facts.top):
        got, want = type_of(value, t), control_type(c.text, t)
        t.known(want, lambda want=want, got=got, value=value, c=c: t.expect(want, got, value, f'der Wert für {c.text}'))     # the readers say it first (SRC-29)


DEFINE.append(type_values)
```
