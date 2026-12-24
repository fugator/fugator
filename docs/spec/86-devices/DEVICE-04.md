---
type: rule
id: DEVICE-04
title: "Ein Enum als Befehle"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-04 Ein Enum als Befehle

> Ein Eintrag von `OscIn` mit dem Typ `(Events E)` und einem Enum `E` nimmt die Nachrichten, deren Adresse die hinter `:at`, ein `/` und der Name eines Falls von `E` ist; die Argumente füllen die Felder dieses Falls.

Satz N4 zu F1 ([[ADR-0124]]). So wird eine ganze Tafel von Befehlen eines Pults ein Port:

```pycon
>>> trees = read('(defenum Befehl (Go) (Szene (name String)))\n(OscIn pult :port 8000 :out [(op (Events Befehl) :at "/pult")])')
>>> [(name, str(value)) for name, value in delivered(trees, '/pult/Szene', ['Finale'])]
[('op', '(Szene "Finale")')]
>>> [(name, str(value)) for name, value in delivered(trees, '/pult/Go', [])]
[('op', '(Go)')]
>>> delivered(trees, '/pult/Halt', []), delivered(trees, '/pult', []), delivered(trees, '/pult/Szene', [3])
([], [], [])
```

## Modell

```python
def taken(entry, found, address, args):
    """The value or the event an entry of an OscIn takes from a message; None where it takes nothing."""
    typ, at = carried(entry), address_of(entry)
    if is_events(entry) and text_of(typ) in found.enums:
        case, payload = next(((c, p) for c, p in found.enums[text_of(typ)][1].items() if address == f'{at}/{c}'), (None, ()))
        if case is None:
            return None
        if not payload:
            return Case(case, ()) if counts(args) else None
        fields = all_filled(payload, args, found)
        return None if fields is None else Case(case, fields)
    if address != at:
        return None
    if text_of(typ) == 'Unit':
        return UNIT if counts(args) else None
    whole = all_filled((typ,), args, found)
    return None if whole is None else whole[0]
```
