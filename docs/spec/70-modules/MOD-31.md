---
type: rule
id: MOD-31
title: "Kein Typ heißt wie ein eingebauter"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-31 Kein Typ heißt wie ein eingebauter

> Ein Record, ein Enum, ein Fall oder ein Interface, das wie ein eingebauter Typ oder wie `Ok`, `Err`, `Some` oder `None` heißt, meldet der Prüfer mit `E-NAME-02`.

N36 zu F11, Karte 11 ([[ADR-0073]]).

```fuga finding=E-NAME-02@1
(defenum Wahl (Some) (Keins))
(match (Some) ((Some) 1) (_ 2))
```

```fuga finding=E-NAME-02@1
(defrecord Float (x Int))
(defop f [(x Float)] -> Float x)
(f 1.5)
```

`Option` ist das eingebaute Enum mit `Some` und `None` ([[LIB-44]]):

```fuga finding=E-NAME-02@1
(defenum Option (Ja) (Nein))
1
```

Was die Sprache selbst schreibt, behält dabei seinen Typ. Wo das Programm den Namen gebraucht, zeigt erst die Reparatur, was er meint, und es bleibt bei dem einen Befund ([[TYPE-33]]):

```fuga finding=E-NAME-02@1
(defrecord Float (x Int))
(+ 1 1.0)
```

```fuga finding=E-NAME-02@1
(defrecord List (x Int))
(= [1] [2])
```

## Modell

Heißen die Fälle anders, meldet der Prüfer nichts:

```fuga clean value=1
(defenum Wahl (Etwas) (Keins))
(match (Etwas) ((Etwas) 1) (_ 2))
```

```python
BUILT_IN = KNOWN + TYPE_HEADS + ('Option', 'Ok', 'Err', 'Some', 'None')     # the built-in types and cases (kern 2 Nr. 4, LIB-44)


@rule('MOD-31')
def named_like_built_in(facts):
    for name, kind, enum, line in type_names_of(facts):
        if name.text.split('{')[0] in BUILT_IN:
            yield Finding('E-NAME-02', line, f'{name.text.split("{")[0]} heißt wie ein eingebauter Typ oder Fall')


def taken_from_the_language(facts):
    """Which of the two a use of such a name means shows only the repair, so it is like a hole (TYPE-33)."""
    facts.notes.setdefault('like-holes', set()).update(name.text for name, *_ in type_names_of(facts) if name.text.split('{')[0] in BUILT_IN)


AFTER.append(taken_from_the_language)
```
