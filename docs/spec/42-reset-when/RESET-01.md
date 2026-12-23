---
type: rule
id: RESET-01
title: "Schreibweise"
status: decided
decisions:
  - "[[ADR-0080]]"
---
# RESET-01 Schreibweise

> Ein `reset-when` hat die Gestalt `(reset-when c körper)`: eine Bedingung `c`, danach einen Körper.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(reset-when c körper)`“, mit der Quelle kern 4.3 (E4). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Ein Körper ist eine Folge von Ausdrücken ([[LET-05]]). Ein `reset-when` hat also eine Bedingung und mindestens einen Ausdruck; alles andere ist ein Fehler ([[FORM-01]]).

```fuga finding=E-FORM-03@2,E-TYP-08@1
(+ 1 2)
(reset-when true)
```

```fuga finding=E-FORM-03@1
(reset-when)
```

```fuga clean value=1
(reset-when true 1)
```

Ein Körper aus mehreren Ausdrücken ist erlaubt. Alle vor dem letzten sind Wirkungen und haben den Typ `Unit` ([[LET-05]], [[LET-12]]); `1` ist dort ein Fehler in Zeile 1:

```fuga finding=E-TYP-08@1
(reset-when true 1 2)
```

```fuga clean value=2
(reset-when true (nothing) 2)
```

Der Prüfer liest die Bedingung und den Körper:

```fuga finding=E-NAME-01@1
(let [a (reset-when b 1)
      b true]
  a)
```

```fuga finding=E-NAME-01@1
(let [a (reset-when true b)
      b 2]
  a)
```

## Modell

Der Prüfer schreibt jedes richtig geschriebene `reset-when` auf; [[RESET-02]] liest daraus.

```python
@scanner('reset-when')
def scan_reset_when(node, scope, owner, facts):
    if len(node.items) < 3:
        facts.malformed.append((node.line, 'reset-when ist nicht als (reset-when c körper) geschrieben'))
        return apart(node, node.items[1:], scope, owner, facts)
    facts.note('resets', node)
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
```
