---
type: rule
id: FILE-49
title: "Der ganze Text"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`value_in_file` in [[87-files]]"
---
# FILE-49 Der ganze Text

> Ist der Typ `String`, ist der Wert der ganze Text der Datei.

Satz N49 zu P13 ([[ADR-0133]]). Zu P13. Bei jeder Endung:

```pycon
>>> read_file('punkte.csv', 'Anna;12\nBen;7\nCem;31', 'String')
'"Anna;12\\nBen;7\\nCem;31"'
>>> read_file('leer.txt', '', 'String')
'""'
```

```fuga clean value="Anna;12\nBen;7"
(File punkte :file "punkte.csv" :type String :else "" :watch true)
(file punkte)
;; @ 0 punkte "Anna;12\nBen;7"
```
