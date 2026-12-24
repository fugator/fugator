---
type: rule
id: FADE-21
title: "Gewichte oder ein Wert des Enums"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: E-TYP-09
implementation: "`fading` hier, gerufen von `type_xfade` in [[63-transitions]]; den Befund gibt [[TYPE-04]]"
---
# FADE-21 Gewichte oder ein Wert des Enums

> Ist das erste Argument von `xfade` weder Gewichte noch ein Wert des Enums, dessen Fälle die Muster nennen, ist es `E-TYP-09`.

Aus P9 ([[ADR-0070]]). Gewichte bekommt ein `xfade` vom Operator hinter `:time` ([[FADE-29]]); im Text steht deshalb immer ein Wert des Enums. Eine Zahl ist keiner:

```fuga finding=E-TYP-09@2
(defenum Look (Hell) (Dunkel))
(xfade 1.0 ((Hell) 1.0) ((Dunkel) 0.25))
```

Ebenso ein Wert eines anderen Enums, als die Muster nennen:

```fuga finding=E-TYP-09@3
(defenum Look (Hell) (Dunkel))
(defenum Stufe (Eins) (Drei))
(xfade (Eins) ((Hell) 1.0) ((Dunkel) 0.25))
```

Und eine Zahl unter einem Muster, das jeden Wert trifft:

```fuga finding=E-TYP-09@1
(xfade 1.0 (_ 1.0))
```

Mit `_` allein und einem Wert eines Enums ist es kein Fehler:

```fuga clean value=1.0
(defenum Look (Hell) (Dunkel))
(xfade (Dunkel) (_ 1.0))
```

Auch `Option` ist ein Enum ([[LIB-44]]):

```fuga clean value=1.0
(xfade (Some 1.0) ((Some x) x) ((None) 0.0))
```

Fehlt den Mustern eines `xfade` ein Fall, ist es unfertig ([[FADE-12]]).

## Modell

Die Muster prüft der Prüfer wie die eines `match` ([[MATCH-04]], [[MATCH-05]]); ihr Typ und der des ersten Arguments müssen gleich sein.

```python
def fading(node, got, cases, branches, t):
    """The first argument is a value of an enum (N18), and each case the patterns name has a branch (N9, like MATCH-06)."""
    whole, named = seen(got, t), seen(cases, t)
    if whole != ANY and cases_of(whole, t) is None:
        t.report('E-TYP-09', t.origin(xfade_parts(node)[0]).line, f'{show_type(whole)} sind weder Gewichte noch ein Wert eines Enums')
        t.give_up(whole)                                  # TYPE-20
    elif cases_of(named, t) is not None:
        lacks_cases(node, uncovered([[pair.items[0]] for pair in branches], [named], t), t.facts)
```
