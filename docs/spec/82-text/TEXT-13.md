---
type: rule
id: TEXT-13
title: "Das Muster steht im Programm"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-FORM-03
implementation: "`scan_format` meldet E-FORM-03, `type_format` in [[TEXT-15]] das fehlende Muster"
---
# TEXT-13 Das Muster steht im Programm

> `muster` ist ein String im Text des Aufrufs; ein anderer Ausdruck dort ist `E-FORM-03`.

Satz N8 zu P3 ([[ADR-0112]]): So zählt der Prüfer die Stellen und sieht eine falsche Klammer. Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]).

```fuga clean value="3"
(format "{}" 3)
```

```fuga finding=E-FORM-03@1
(let [m "{}"] (format m 3))
```

```fuga finding=E-FORM-03@1
(format (str "{" "}") 3)
```

```fuga finding=E-FORM-03@1
(format 3)
```

Was in dem Ausdruck selbst falsch ist, meldet der Prüfer dazu ([[FIND-09]]):

```fuga finding=E-FORM-03@1,E-TYP-09@1
(format (str (vec2 1.0 2.0)) 3)
```

Fehlt es ganz, fehlt ein Argument:

```fuga finding=E-AUFRUF-01@1
(format)
```

## Modell

```python
IN_TEXT['format'] = {1: 'String'}


@scanner('format')
def scan_format(node, scope, owner, facts):
    """Where the pattern is wrong, how many arguments it wants is not known (P3); each is looked at for itself (FIND-09)."""
    if len(node.items) > 1 and pattern_of(node) is None:
        if not is_blank(node.items[1]):
            facts.malformed.append((node.items[1].line, 'das Muster von format ist kein String im Text des Aufrufs, oder eine geschweifte Klammer darin steht nicht als {}, {:.n}, {:0n}, {{ oder }}'))
        return apart(node, node.items[1:], scope, owner, facts)
    scan_arguments(node, scope, owner, facts)
```
