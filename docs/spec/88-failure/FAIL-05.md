---
type: rule
id: FAIL-05
title: "Was eine Form braucht"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`behind` in [[20-expressions]] rechnet die Bedingung; die Formen rechnen ihre Zweige und Körper erst danach"
---
# FAIL-05 Was eine Form braucht

> Eine Form braucht ihre Bedingung: `if`, `match`, `every-when`, `reset-when`.

Satz S5e, aus Regel 3 in `ne-abschluss.md` 5.2b. Den Zweig, der nicht läuft, braucht sie nicht:

```fuga clean value=1
(if (< 1 2) 1 (at! [1 2] 5))
```

```fuga clean value=_ unfinished=1
(if _ 1 1)
```

```fuga clean value=_ unfinished=2
(defenum Licht (Hell) (Dunkel))
(match (if true _ (Hell)) (_ 1))
```

`xfade` braucht ebenso seine Gewichte und dazu jeden Zweig mit einem Gewicht ([[FADE-10]]): Scheitert die Szene, die gerade geht, fehlt das gemischte Bild, bis sie ausgeblendet ist.
