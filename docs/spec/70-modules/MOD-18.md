---
type: rule
id: MOD-18
title: "Ein Fall, der wie ein Typ heißt"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-18 Ein Fall, der wie ein Typ heißt

> Ein Fall, der in seinem Modul wie ein Record, ein Enum oder ein Interface heißt, ist `E-NAME-02`.

N18 zu F5, Karte 5 ([[ADR-0073]]).

```fuga finding=E-NAME-02@2
(defrecord Rot (x Float))
(defenum Ampel (Rot) (Gruen))
1
```

Ebenso, wenn das Enum vor dem Record steht:

```fuga finding=E-NAME-02@2
(defenum Ampel (Rot) (Gruen))
(defrecord Rot (x Float))
1
```

## Modell

Heißt der Record anders als der Fall, meldet der Prüfer nichts:

```fuga clean value=1
(defrecord Farbe (x Float))
(defenum Ampel (Rot) (Gruen))
1
```

```python
@rule('MOD-18')
def case_named_like_type(facts):
    names = type_names_of(facts)
    for k, (name, kind, enum, line) in enumerate(names):
        if any(n.text == name.text and (kd == 'case') != (kind == 'case') for n, kd, e, _ in names[:k]):
            yield Finding('E-NAME-02', line, f'{name.text} heißt wie ein Fall oder ein Typ')
```
