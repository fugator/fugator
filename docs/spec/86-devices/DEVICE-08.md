---
type: rule
id: DEVICE-08
title: "Welche Typen ein Eintrag von OscIn hat"
status: decided
decisions:
  - "[[ADR-0124]]"
  - "[[ADR-0133]]"
diagnostic: E-GERAET-02
---
# DEVICE-08 Welche Typen ein Eintrag von OscIn hat

> Der Typ eines Eintrags von `OscIn` ist `Float`, `Int`, `Bool`, `String`, `WallTime`, `Date`, `TimeOfDay`, ein Vektor, `Color`, ein Record mit solchen Feldern, eine Liste davon oder `(Events t)`, wobei `t` einer dieser Typen, `Unit` oder ein Enum mit solchen Feldern ist; ein anderer ist `E-GERAET-02`.

Satz N8 zu P1 ([[ADR-0124]]), mit den drei Typen für Uhrzeit und Datum aus F4 ([[ADR-0133]]). Ein Argument einer Nachricht ist eine Zahl, ein Text oder ein Wahrheitswert; ein Bild oder eine Funktion kommt nicht über OSC.

```fuga clean value=0.5
(defrecord Person (id Int) (pos Vec2))
(defenum Befehl (Go) (Zu (wer Person)))
(OscIn a :port 9000 :out [(x Float :init 0.5) (n Int :init 0) (an Bool :init false) (text String :init "") (v Vec3 :init (vec3 0.0 0.0 0.0))
  (farbe Color :init (rgb 0.0 0.0 0.0)) (wer Person :init (Person :id 0 :pos (vec2 0.0 0.0))) (leute (List Person) :init (list Person))
  (go (Events Unit)) (op (Events Befehl)) (werte (Events (List Float)))])
(port a x)
```
```fuga clean value=0
(defrecord Messung (zeit WallTime) (temp Float))
(OscIn a :port 9000 :out [(messung (Events Messung)) (tag Date :init 2026-01-01) (um TimeOfDay :init 18:00)])
(count (port a messung))
```
```fuga finding=E-GERAET-02@1
(OscIn a :port 9000 :out [(bild (Texture Color) :init 0)])
(ok? a)
```
```fuga finding=E-GERAET-02@1
(OscIn a :port 9000 :out [(f (Fn [Float] Float) :init 0)])
(ok? a)
```
```fuga finding=E-GERAET-02@1
(OscIn a :port 9000 :out [(xs (List (List Float)) :init (list (List Float)))])
(ok? a)
```

`Unit` und ein Enum gibt es nur als Event, und ein Record oder ein Payload hat nur Felder, die ein Eintrag haben darf:

```fuga finding=E-GERAET-02@2
(defenum Modus (An) (Aus))
(OscIn a :port 9000 :out [(m Modus :init (An))])
(ok? a)
```
```fuga finding=E-GERAET-02@3
(defenum Modus (An) (Aus))
(defrecord Lage (m Modus))
(OscIn a :port 9000 :out [(l (Events Lage))])
(ok? a)
```
```fuga finding=E-GERAET-02@2
(defenum Befehl (Tu (f (List (List Float)))))
(OscIn a :port 9000 :out [(l (Events Befehl))])
(ok? a)
```

`(Events t)` nennt einen Typ, nicht keinen und nicht zwei:

```fuga finding=E-GERAET-02@1
(OscIn a :port 9000 :out [(go (Events))])
(ok? a)
```
```fuga finding=E-GERAET-02@1
(OscIn a :port 9000 :out [(xy (Events Float Float))])
(ok? a)
```

Einen Typ, den weder das Programm noch das Modell kennt, meldet diese Regel nicht; dort hält das Modell an (Kasten `library`):

```fuga open=library
(OscIn a :port 9000 :out [(l (Events Wolke))])
(count (port a l))
```

Auch wenn niemand den Eintrag liest, wie an einer Island; und was kein Typ ist, meldet auch hier [[TYPE-09]]:

```fuga open=library
(OscIn a :port 9000 :out [(l (Events Wolke))])
(ok? a)
```
```fuga finding=E-TYP-03@1
(OscIn a :port 9000 :out [(l (Events 3))])
(ok? a)
```

Eine Zeitspanne und eine Kamera kommen auch nicht über OSC:

```fuga finding=E-GERAET-02@1,E-GERAET-02@2
(OscIn a :port 9000 :out [(dauer Duration :init (seconds 1.0))
  (blick (Events Camera))])
(ok? a)
```

## Modell

```python
ONE_VALUE = ('Float', 'Int', 'Bool', 'String')
ONE_ARGUMENT = (*ONE_VALUE, *CALENDAR)       # what one argument of a message or a word of a line fills
NUMBERS = {'Vec2': (2, 'Float'), 'Vec3': (3, 'Float'), 'IVec2': (2, 'Int'), 'IVec3': (3, 'Int'), 'Color': (4, 'Float')}


def for_a_message(typ, found, lists=True, inside=()):
    """May a message fill this type: one value, a vector, Color, a record with such fields or a list of these; a field
    may be a list too (DEVICE-10). None where no one knows the name."""
    name = text_of(typ)
    if name in found.records:
        return name in inside or every_of(for_a_message(f[1], found, True, inside + (name,)) for f in found.records[name][1])
    if name in ONE_ARGUMENT or name in NUMBERS:
        return True
    if is_call(typ) and typ.items[0].text == 'List' and len(typ.items) == 2:
        return lists and for_a_message(typ.items[1], found, False, inside)
    return False if is_call(typ) or name in found.enums or name in KNOWN or name in LIBRARY_TYPES else None


def for_an_event(typ, found):
    """And as an event also Unit or an enum whose payloads are of such types."""
    if text_of(typ) in found.enums:
        return every_of(for_a_message(p, found) for payload in found.enums[text_of(typ)][1].values() for p in payload)
    return text_of(typ) == 'Unit' or for_a_message(typ, found)


ENTRY_TYPES = {'OscIn': lambda e, found: (for_an_event if is_events(e) else for_a_message)(carried(e), found)}    # kind -> function(entry, records and enums): False for a type no entry of it has


def entry_types(facts, kind):
    """(declaration, entry) for each entry of the devices of this kind."""
    return [(d, e) for d in facts.notes.get('devices', []) if d.items[0].text == kind for e in own_entries(d) or ()]


def wrong_types(facts, kind):
    return [(d, e) for d, e in entry_types(facts, kind) if ENTRY_TYPES[kind](e, defined_in(facts)) is False and not with_hole(e.type)]


@rule('DEVICE-08')
def type_of_a_message(facts):
    for d, e in wrong_types(facts, 'OscIn'):
        yield Finding('E-GERAET-02', e.node.line, f'aus einer Nachricht wird kein {text_of(e.type)}')
```
