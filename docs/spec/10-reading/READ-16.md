---
type: rule
id: READ-16
title: "Was Blätter trennt"
status: proposed
decisions:
  - "[[ADR-0051]]"
implementation: "in `read` und `atom_end` ([[READ-01]])"
---
# READ-16 Was Blätter trennt

> Nur Leerzeichen, Tab und Zeilenumbruch trennen Blätter.

Zum Zeilenumbruch gehört außer U+000A auch ein U+000D davor, wie unter Windows. Ein U+000D, dem kein U+000A folgt, ist überall ein Fehler beim Lesen ([[READ-19]]). Was mit anderem Leerraum ist, sagt [[READ-17]]. In einem String trennt nichts ([[READ-05]]), und ein Kommentar reicht bis zum Ende der Zeile ([[READ-02]]).

```fuga clean value=3
(+ 1
   2)
```

```pycon
>>> [text_of(t) for t in read('(a\tb)\r\n(c)\nd')]
['(a b)', '(c)', 'd']
```
