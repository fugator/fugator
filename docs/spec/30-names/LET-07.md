---
type: rule
id: LET-07
title: "Feldpfad"
status: interpretation
source: "Auslegung von kern 4.1 Nr. 4 (LET-03), \"als bloßer Name oder Feldpfad, auf einen Namen\", nach dem Beispiel `(prev s.phase (Wet))` in E5 (ADR-0002); als Verfeinerung in ADR-0030 aufgeschrieben, die Johannes nicht genannt hat"
implementation: "`begins_with_name` und `resolve` in [[20-expressions]], weil schon `scan` dort ihn braucht"
---
# LET-07 Feldpfad

> Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt.

[[LET-03]] sagt, dass ein Feldpfad auf einen Namen verweist, aber nicht, auf welchen; wörtlich steht der Satz in keinem entschiedenen Text. So zeigt `s.phase` in `(prev s.phase (Wet))` aus [[ADR-0002]] auf `s`, und `r.value.id` zeigt auf `r`. `-.5` beginnt mit dem Namen `-` und zeigt auf ihn; eine Zahl ist es nicht ([[READ-06]]). Vor dem ersten Punkt von `.5`, `_.x` und `true.x` steht kein Name ([[READ-07]], [[READ-08]]):

```pycon
>>> [begins_with_name(Atom(t, 1)) for t in ('s.phase', 'r.value.id', 'a.', '-.5', '.5', '_.x', 'true.x', 's')]
[True, True, True, True, False, False, False, False]
```

Nach vorn darf ein Feldpfad wie ein bloßer Name nur in `prev` und `readback` zeigen ([[LET-03]]):

```fuga finding=E-NAME-01@1
(let [a r.value.id
      r 1]
  a)
```

In `prev` darf er nach vorn zeigen; hier ist `s` ein `Int` und hat kein Feld `phase` ([[REC-04]]):

```fuga finding=E-TYP-11@1
(let [a (prev s.phase 0)
      s 1]
  a)
```

Ein Feldpfad, vor dessen erstem Punkt kein Name steht, verweist auf keinen Namen; was er ist, sagt erst das Kapitel der Feldpfade. Bis dahin hält der Prüfer bei ihm an, auch in einem Zweig, der nie läuft:

```fuga clean open=values
(if false .5 1)
```

```fuga clean open=values
(if false _.x 1)
```

```fuga clean open=values
(if false (+ 1 true.x) 2)
```
