---
type: rule
id: FILE-67
title: "In der Show nur mit `:watch true`"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`reads_anew` in [[FILE-66]]"
---
# FILE-67 In der Show nur mit `:watch true`

> In `:show` und `:installation` liest er sie nur mit `:watch true` neu.

Satz N67 zu F6 ([[ADR-0133]]). Zu F6, Karte 6 (Antwort A). In einer Show soll sich nichts ändern, was niemand ändern wollte; `:watch true` ist eine Ausnahme, die im Programm steht.

```pycon
>>> [(mode, [reads_anew(mode, watch) for watch in (None, False, True)]) for mode in (':show', ':installation')]
[(':show', [False, False, True]), (':installation', [False, False, True])]
```

Mit `:watch true` erscheint ein Foto also überall; ohne es im Museum erst nach einem Neustart und im Theater während der Vorstellung nicht. Mit einem neuen Foto verschieben sich die Nummern ([[FILE-33]]).
