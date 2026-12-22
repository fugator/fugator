---
type: rule
id: LET-07
title: "Feldpfad"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "`begins_with_name` und `resolve` in [[20-expressions]], weil schon `scan` dort ihn braucht; im Lauf von `prev` und `readback` `cell_of` und `read_from_cell` in [[PREV-02]]; `module` und `use` lesen ihre Pfade selbst ([[70-modules]])"
---
# LET-07 Feldpfad

> Außer unter `module` und `use` verweist ein Feldpfad auf den Namen vor seinem ersten Punkt.

Der Satz aus [[ADR-0098]]. [[LET-03]] sagt, dass ein Feldpfad auf einen Namen verweist, aber nicht, auf welchen; der Satz stand hier als Auslegung, bis [[ADR-0098]] ihn entschied, und bekam dabei die Ausnahme, die [[MOD-51]] schon festlegt. So zeigt `s.phase` in `(prev s.phase (Wet))` aus [[ADR-0002]] auf `s`, und `r.value.id` zeigt auf `r`. `-.5` beginnt mit dem Namen `-` und zeigt auf ihn; eine Zahl ist es nicht ([[READ-06]]). Vor dem ersten Punkt von `.5`, `_.x` und `true.x` steht kein Name ([[READ-07]], [[READ-08]]):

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

In `prev` darf er nach vorn zeigen. `prev` liest dann die Zelle des Namens ([[PREV-02]]): Im ersten Tick gibt es den Startwert, danach das Feld aus dem Tick davor:

```fuga clean value=0,1,2,3
(defrecord Dot (id Int) (x Int))
(let [t (+ (prev t 0) 1)
      a (prev s.x 0)
      s (Dot :id 1 :x t)]
  a)
```

Hier ist `s` ein `Int` und hat kein Feld `phase` ([[REC-04]]):

```fuga finding=E-TYP-11@1
(let [a (prev s.phase 0)
      s 1]
  a)
```

Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen ([[MOD-51]]); `a.b` zeigt hier nicht auf `a`:

```fuga clean value=1
(module a.b)
(let [a 1] a)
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
