---
type: rule
id: READ-14
title: "Das Minus"
status: interpretation
source: "Auslegung von „Minus“ in READ-06 und READ-08 (ADR-0030) und in READ-13 (ADR-0050); als Verfeinerung in ADR-0050 aufgeschrieben, die Johannes nicht genannt hat"
implementation: "kein eigener Code: `is_number` (READ-06), `begins_with_digit` (READ-08) und `begins_with_other_digit` (READ-13) lesen nur `-` als Minus"
---
# READ-14 Das Minus

> Als Minus vor einer Zahl und am Anfang eines Blattes zählt nur das Zeichen `-`.

Unicode kennt weitere Minuszeichen: das Minuszeichen U+2212, mit dem [[ADR-0017]] in der Prosa `−2147483648` schreibt, das kleine (U+FE63) und das breite (U+FF0D). Keines davon ist hier ein Minus. Ein Blatt, das mit einem von ihnen beginnt, ist also keine Zahl ([[READ-06]]), und [[READ-08]] und [[READ-13]] halten es nicht von den Namen fern. Es ist wie jedes andere Blatt ein Name oder, mit einem Punkt, ein Feldpfad ([[READ-09]]): `−3` ist ein Name, `−3.5` ein Feldpfad. Der Korpus schreibt jedes Minus als `-`.

```pycon
>>> [is_number(Atom(t, 1)) for t in ('-3', '−3', '﹣3', '－3')]
[True, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('−3', '−١', '－3')]
[True, True, True]
>>> is_field_path(Atom('−3.5', 1))
True
>>> [is_name(Atom(t, 1)) for t in ('-3', '-١')]
[False, False]
```

Ein `let` kann so einen Namen binden, der wie eine negative Zahl aussieht:

```fuga clean value=1
(let [−3 1] −3)
```

```fuga finding=E-FORM-03@1
(let [-3 1] -3)
```
