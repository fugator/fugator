---
type: rule
id: ANIM-04
title: "Kein Schlüssel"
status: decided
decisions:
  - "[[ADR-0105]]"
diagnostic: E-ANIMATION-01
---
# ANIM-04 Kein Schlüssel

> Eine Animation, deren Schlüssel kein solcher Record ist, und `Anim` ohne Schlüssel sind `E-ANIMATION-01`.

Satz N26 ([[ADR-0105]], F6), mit dem neuen Code `E-ANIMATION-01`. An der Stelle eines Typs ([[TYPE-08]]): `Float`, eine Liste, ein Record mit `t` vom Typ `ShowTime` und einer, dessen Zeit `zeit` heißt, sind keine Schlüssel, und `Anim` allein nennt keinen:

```fuga finding=E-ANIMATION-01@1
(defrecord Spur (a (Anim Float)))
(nothing)
```

```fuga finding=E-ANIMATION-01@2
(defrecord Schwung (t Duration) (winkel Float))
(defrecord Spur (a (Anim (List Schwung))))
(nothing)
```

```fuga finding=E-ANIMATION-01@1
(defrecord Spur (a Anim))
(nothing)
```

```fuga finding=E-ANIMATION-01@1
(defop eins [(a (Anim))] -> Int 1)
(nothing)
```

```fuga finding=E-ANIMATION-01@2
(defrecord Z (t ShowTime) (v Float))
(defrecord Spur (a (Anim Z)))
(nothing)
```

```fuga finding=E-ANIMATION-01@2
(defrecord Z (zeit Duration) (v Float))
(defrecord Spur (a (Anim Z)))
(nothing)
```

Auch eine Animation, die `anim` aus etwas anderem baut ([[ANIM-05]]), hat keinen Schlüssel:

```fuga finding=E-ANIMATION-01@1
(anim (list 1.0 2.0))
```

In einer Signatur steht ein Typparameter für den Schlüssel, den der Aufruf mit seiner Animation bringt, wie beim Eckpunkt einer Kurve ([[DRAW-06]]):

```fuga clean value=2.0
(defrecord Schwung (t Duration) (winkel Float))
(defop jetzt [(a (Anim k))] -> (Option k) (anim-at a (seconds 1)))
(match (jetzt (anim (list (Schwung :t (seconds 0) :winkel 2.0)))) ((Some k) k.winkel) (_ 0.0))
```

Wo `anim` oder `fit-anim` eine Animation mit einem Typparameter als Schlüssel baut, auch eine leere, sagt nichts, dass der Schlüssel ein `t` hat; ein Typparameter hat kein Feld ([[REC-04]]):

```fuga finding=E-ANIMATION-01@2
(defrecord Schwung (t Duration) (winkel Float))
(defop baue [(xs (List k))] -> (Anim k) (anim xs))
(baue (list (Schwung :t (seconds 0) :winkel 2.0)))
```

Mit einem Schlüssel ist es keiner:

```fuga clean value=()
(defrecord Schwung (t Duration) (winkel Float))
(defrecord Spur (a (Anim Schwung)))
(nothing)
```

## Modell

```python
def animated_key(key, node, t):
    """The key of an animation, once its type is known: another than ANIM-03 names is E-ANIMATION-01."""
    def check():
        whole = seen(key, t)
        if whole != ANY and not animation_key(whole, t):
            t.report('E-ANIMATION-01', node.line, f'{show_type(whole)} ist kein Schlüssel: ein Record mit dem Feld t vom Typ Duration')
    t.known(key, check)


def bare_anim(node, t):
    t.report('E-ANIMATION-01', node.line, 'Anim ohne Schlüssel; etwa (Anim Schwung)')
    return ANY


BARE_TYPES[ANIM] = bare_anim
def written_anim(typ, node, t):
    """(Anim k) in a signature: the call brings the key, with an animation that has one."""
    if typ.name == ANIM and not is_variable(typ.args[0]):
        animated_key(typ.args[0], node, t)


WRITTEN.append(written_anim)


@rule('ANIM-04')
def animation_without_key(facts):
    return typed_findings(facts, 'E-ANIMATION-01')
```
