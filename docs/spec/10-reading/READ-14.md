---
type: rule
id: READ-14
title: "Das Minus"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "kein eigener Code: `is_number` (READ-06), `begins_with_digit` (READ-08) und `begins_with_other_digit` (READ-13) lesen nur `-` als Minus; die anderen Minuszeichen kennt `begins_with_other_minus` (READ-22)"
---
# READ-14 Das Minus

> Als Minus vor einer Zahl und am Anfang eines Blattes zählt nur das Zeichen `-`.

Der Satz aus [[ADR-0098]]. „Minus“ sagen [[READ-06]], [[READ-08]] und [[READ-13]], aber nicht, welches Zeichen; der Satz stand hier als Auslegung, bis [[ADR-0098]] ihn entschied. Unicode kennt weitere Minuszeichen: das Minuszeichen U+2212, mit dem [[ADR-0017]] in der Prosa `−2147483648` schreibt, das kleine (U+FE63) und das breite (U+FF0D). Keines davon ist hier ein Minus. Ein Blatt, das mit einem von ihnen beginnt, ist also keine Zahl ([[READ-06]]). Folgt ein Zeichen, das Unicode als Ziffer führt, ist es auch kein Name ([[READ-22]]) und in einem Ausdruck `E-BLATT-01` ([[READ-23]]); sonst ist es wie jedes andere Blatt ein Name oder, mit einem Punkt, ein Feldpfad ([[READ-09]]). Der Korpus schreibt jedes Minus als `-`.

```pycon
>>> [is_number(Atom(t, 1)) for t in ('-3', '−3', '﹣3', '－3')]
[True, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('−3', '−١', '－3')]
[False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('−x', '﹣x', '－x')]
[True, True, True]
>>> is_field_path(Atom('−3.5', 1))
False
>>> [is_name(Atom(t, 1)) for t in ('-3', '-١')]
[False, False]
```

Ein `let` bindet weder eine Zahl noch ein Blatt mit einem anderen Minuszeichen und einer Ziffer ([[LET-01]], [[READ-22]]):

```fuga finding=E-FORM-03@1
(let [−3 1] −3)
```

```fuga finding=E-FORM-03@1
(let [-3 1] -3)
```
