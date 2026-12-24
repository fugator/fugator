---
type: rule
id: READ-26
title: "Kleinbuchstabe und Großbuchstabe"
status: proposed
decisions:
  - "[[ADR-0150]]"
---
# READ-26 Kleinbuchstabe und Großbuchstabe

> Ein Kleinbuchstabe ist ein Zeichen, das Unicode in seiner neuesten Fassung als Kleinbuchstaben führt (Kategorie Ll), ein Großbuchstabe eines, das es als Großbuchstaben führt (Lu).

Satz K12 ([[ADR-0150]]), zu Issue #454. Die Regeln der Namen unterscheiden groß und klein ([[DEFOP-12]], [[REC-13]], [[TYPE-08]], [[MOD-36]]), und jenseits von ASCII sagte kein Satz, was das heißt. Umlaute und `ß` sind Kleinbuchstaben, auch wenn `ß` allein keinen großen hat:

```fuga clean value=7
(defop über [(x Int)] -> Int (+ x 2))
(defop ßig [(x Int)] -> Int (+ x 4))
(+ (über 1) (ßig 0))
```

```fuga finding=E-NAME-04@1
(defop Über [(x Int)] -> Int (+ x 2))
(+ 1 2)
```

Am Namen eines Records umgekehrt:

```fuga clean value=1
(defrecord Öl (menge Int))
(let [ö (Öl :menge 1)] ö.menge)
```

```fuga finding=E-NAME-04@1
(defrecord öl (menge Int))
```

Was nur wie ein Buchstabe aussieht oder zu einer Schrift ohne groß und klein gehört, ist keines von beiden. `ª` und `ⓐ` führt Unicode nicht unter Ll, obwohl sie dort „Lowercase“ heißen:

```fuga finding=E-NAME-04@1,E-NAME-04@2,E-NAME-04@3
(defop ªx [(x Int)] -> Int x)
(defop ⓐx [(x Int)] -> Int x)
(defop 日 [(x Int)] -> Int x)
(+ 1 2)
```

Es gilt die neueste Fassung, wie bei den Ziffern ([[READ-15]]). `ʕ` (U+0295) führt Unicode seit Fassung 17 nicht mehr unter Ll; das Modell weiß es auch mit einem älteren Python:

```fuga finding=E-NAME-04@1
(defop ʕx [(x Int)] -> Int x)
(+ 1 2)
```

Vor einem `/`, hinter dem nichts steht, beginnt kein Name mit einem Großbuchstaben, und `a/` ist keine Deklaration ([[TICK-05]]):

```fuga clean open=library
(a/ 1)
```

## Modell

Ein Zeichen, das das Python des Modells nicht kennt, hält schon beim Lesen an (Kasten `unicode`).

```python
import unicodedata


def small(word):
    """Does this name begin with a small letter? U+0295 is none since Unicode 17."""
    return first_category(word) == 'Ll' and word[0] != '\u0295'


def capital(word):
    return first_category(word) == 'Lu'


def first_category(word):
    """The category of the first character; the part of a name before or behind a point or a / may be empty."""
    return word and unicodedata.category(word[0])
```
