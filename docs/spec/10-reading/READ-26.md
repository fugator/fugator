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

`ʰ` und `ª` sind hochgestellte Zeichen, `ⓐ` und `Ⓐ` eingekreiste, `ⅻ` und `Ⅻ` Zahlen; `ĸ` und `𝐀` sind Buchstaben:

```pycon
>>> [small(word) for word in ('über', 'ĸ', 'ʰ', 'ª', 'ⓐ', 'ⅻ', 'Ü', '日', '')]
[True, True, False, False, False, False, False, False, False]
>>> [capital(word) for word in ('Über', '𝐀', 'Ⓐ', 'Ⅻ', 'ü', '日', '')]
[True, True, False, False, False, False, False]
```

```python
NO_LETTERS = (  # the first and the last of each run of characters that Python calls lower, but Unicode 17 no small letter (Ll)
    '\u00aa\u00aa \u00ba\u00ba \u0295\u0295 \u02b0\u02e4 \u037a\u037a \u10fc\u10fc \u1d2c\u1d6a \u1d78\u1d78 \u1d9b\u1dbf '
    '\u2071\u209c \u2c7c\u2c7d \ua69c\ua69d \ua770\ua770 \ua7f2\ua7f4 \ua7f8\ua7f9 \uab5c\uab5f \uab69\uab69 '
    '\U00010780\U000107ba \U0001e030\U0001e06d').split()


def small(word):
    """Does this name begin with a small letter? The part of a name before or behind a point or a / may be empty."""
    first = word[:1]
    return first.islower() and first.isalpha() and not any(a <= first <= b for a, b in NO_LETTERS)


def capital(word):
    return word[:1].isupper() and word[:1].isalpha()
```
