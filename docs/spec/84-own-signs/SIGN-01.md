---
type: rule
id: SIGN-01
title: "Ein `defop` darf wie ein Rechenzeichen heißen"
status: decided
diagnostic: E-NAME-04
decisions:
  - "[[ADR-0130]]"
implementation: "`own_sign`; heißt ein `defop` so und ist es keines, gilt für seinen Namen [[DEFOP-12]], und den Befund gibt der Prüfer dort"
---
# SIGN-01 Ein `defop` darf wie ein Rechenzeichen heißen

> Ein `defop` darf `+`, `-`, `*` oder `/` heißen, wenn er genau zwei Parameter hat, `-` auch mit genau einem, wenn sie alle positionell sind, keiner eine Typvariable im Typ hat und mindestens einer einen eigenen Typ.

Satz N1 zu Karte 1 und Karte 2 ([[ADR-0130]]). Meter mal Meter ergibt Quadratmeter, denn das Ergebnis darf ein anderer Typ sein:

```fuga clean value=12.0
(defrecord Meter (wert Float))
(defrecord Quadratmeter (wert Float))
(defop * [(a Meter) (b Meter)] -> Quadratmeter
  (Quadratmeter :wert (* a.wert b.wert)))
(let [q (* (Meter :wert 3.0) (Meter :wert 4.0))]
  q.wert)
```

Einer der beiden Typen genügt, hier `Dreh`; der andere ist einer der Bibliothek. Eine Vierteldrehung macht aus (1, 0) den Vektor (0, 1):

```fuga clean value=1.0
(defrecord Dreh (c Float) (s Float))
(defop * [(d Dreh) (v Vec2)] -> Vec2
  (vec2 (- (* d.c v.x) (* d.s v.y)) (+ (* d.s v.x) (* d.c v.y))))
(let [v (* (Dreh :c 0.0 :s 1.0) (vec2 1.0 0.0))]
  v.y)
```

Er darf an jeder der beiden Stellen stehen:

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop / [(k Float) (m Meter)] -> Float (/ k m.wert))
(/ 12.0 (Meter :wert 2.0))
```

Mit einem Enum geht es wie mit einem Record (Z4):

```fuga clean value=0.75
(defenum Drehung (Keine) (Um Float))
(defop + [(a Drehung) (b Drehung)] -> Drehung
  (match a
    ((Keine) b)
    ((Um x) (match b
              ((Keine) a)
              ((Um y) (Um (+ x y)))))))
(match (+ (Um 0.25) (Um 0.5))
  ((Keine) 0.0)
  ((Um x) x))
```

Das `-` darf auch einen einzigen Parameter haben:

```fuga clean value=-2.0
(defrecord Meter (wert Float))
(defop - [(a Meter)] -> Meter (Meter :wert (- a.wert)))
(let [m (- (Meter :wert 2.0))]
  m.wert)
```

Ohne eigenen Typ gilt [[DEFOP-12]], und der Name beginnt nicht mit einem Kleinbuchstaben:

```fuga finding=E-NAME-04@1
(defop * [(a Vec2) (b Vec2)] -> Float a.x)
```

Eine Liste aus `Meter` ist kein eigener Typ:

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop + [(a (List Meter)) (b (List Meter))] -> (List Meter) a)
```

Neben einem eigenen Typ darf sie stehen, und ebenso eine `Option`:

```fuga clean value=2
(defrecord Meter (wert Float))
(defop + [(a Meter) (b (List Meter))] -> (List Meter) (append b [a]))
(count (+ (Meter :wert 1.0) [(Meter :wert 2.0)]))
```

```fuga clean value=3.0
(defrecord Meter (wert Float))
(defop + [(a (Option Meter)) (b Meter)] -> Meter
  (match a
    ((None) b)
    ((Some m) (Meter :wert (+ m.wert b.wert)))))
(let [m (+ (Some (Meter :wert 1.0)) (Meter :wert 2.0))]
  m.wert)
```

Mit drei Parametern, und ein `+` mit einem:

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter) (c Meter)] -> Meter a)
```

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop + [(a Meter)] -> Meter a)
```

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop - [(a Meter) (b Meter) (c Meter)] -> Meter a)
```

Mit einer Typvariable, auch in einem größeren Typ:

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop * [(k t) (m Meter)] -> Meter m)
```

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop * [(k (List t)) (m Meter)] -> Meter m)
```

Ein Typ mit Vorsatz ist keine Typvariable ([[MOD-22]]):

```fuga clean value=3.0
(module haupt)
(use geo :as g)
(defop + [(a g/Meter) (b g/Meter)] -> g/Meter
  (g/Meter :wert (+ a.wert b.wert)))
(let [m (+ (g/Meter :wert 1.0) (g/Meter :wert 2.0))]
  m.wert)
;; ---
(module geo)
(defrecord Meter (wert Float))
```

Mit einem benannten Parameter:

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop - [:a (a Meter)] -> Meter a)
```

```fuga finding=E-NAME-04@2
(defrecord Meter (wert Float))
(defop - [(a Meter) :b (b Meter)] -> Meter a)
```

Ein anderer Operator, etwa `min`, ist kein Rechenzeichen und bleibt ein Name (P10):

```fuga finding=E-NAME-02@3
(defrecord Meter (wert Float))
(defop min [(a Meter) (b Meter)] -> Meter a)
(defop min [(a Int) (b Int)] -> Int a)
```

Fehlt der eigene Typ, sagt der Befund, was ein eigenes Rechenzeichen braucht:

```pycon
>>> facts = gather(read('(defop * [(a Vec2) (b Vec2)] -> Vec2 a)'))
>>> [(f.code, f.text.partition('; ')[2]) for f in defop_name_lower(facts)]
[('E-NAME-04', 'ein eigenes Rechenzeichen hat zwei positionelle Parameter ohne Typvariable, bei - auch einen, und an einem davon einen Typ des Programms')]
>>> [f.text.partition('; ')[2] for f in defop_name_lower(gather(read('(defop Glow [(x Int)] -> Int x)')))]
['']
```

## Modell

```python
def sign_types(defop):
    """The types of the parameters of a defop that is named + - * / and has as many of them as its sign takes, each
    positional and without a type variable; None for any other tree."""
    parts = defop_parts(defop) if is_form(defop, 'defop') else None
    if parts is None or text_of(parts[0]) not in BASE or param_parts(parts[1]) is None:
        return None
    positional, named = param_parts(parts[1])
    types = [p.items[1] for p in positional]
    counts = (1, 2) if text_of(parts[0]) == '-' else (2,)
    variables = [n for typ in types for n in lower_names(typ) if '/' not in n.text]    # g/Meter is a type (MOD-22)
    if named or len(types) not in counts or variables:
        return None
    return types


def own_sign(defop, owned):
    """Is it an own sign: does one of its parameters have a type of the program? owned(word) says whether a word means one."""
    return any(owned(text_of(typ)) for typ in sign_types(defop) or ())


def unread_sign(defop, owned=None):
    """Is it named + - * or / and not written as it must be, or, once the prefixes the program knows are gone (owned), with
    a type that has one or is a path? Whether it is an own sign, and for which types, shows only the repair (FIND-12)."""
    if not is_form(defop, 'defop') or len(defop.items) < 2 or text_of(defop.items[1]) not in BASE:
        return False
    if defop_parts(defop) is None or param_parts(defop_parts(defop)[1]) is None:
        return True
    return owned is None and any(is_field_path(a) or is_prefixed(a.text) for typ in sign_types(defop) or () for a in atoms(typ))


NAMELESS.extend([own_sign, unread_sign])
```
