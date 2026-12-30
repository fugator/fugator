---
type: rule
id: FALLBACK-09
title: "In `:develop` und in `:installation`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FALLBACK-09 In `:develop` und in `:installation`

> In `:develop` hält ein `Output` immer sein letztes Bild; in `:installation` gilt ohne Angabe `[:last-frame 30.0 :black]`.

Satz S14i zu P14 ([[ADR-0125]]), nach `ne-abschluss.md` 6.3 Punkt 2 und 3: In `:develop` hält der Ausgang, „damit beim Patchen kein Notbild aufspringt“. In den anderen Modi hält er ohne Angabe ebenso ([[DEVICE-63]]).

```pycon
>>> venue = '(Venue Foyer (Output wand :display 1 :fallback [:last-frame 2.0 :black]))'
>>> [shown_after(venue, 'wand', 10.0, mode) for mode in (':develop', ':rehearsal', ':show', ':installation')]
[':last-frame', ':black', ':black', ':black']
>>> venue = '(Venue Foyer (Output wand :display 1))'
>>> [shown_after(venue, 'wand', 60.0, mode) for mode in (':develop', ':rehearsal', ':show', ':installation')]
[':last-frame', ':last-frame', ':last-frame', ':black']
>>> [shown_after(venue, 'wand', s, ':installation') for s in (29.9, 30.0)]
[':last-frame', ':black']
```

Ein `NdiOut` ist kein `Output` und hält sein letztes Bild in jedem Modus ([[NDI-09]]). Auch `main` ist ein Bild-Ausgang ([[DEVICE-72]]):

```pycon
>>> [shown_after('1', 'main', 60.0, mode) for mode in (':show', ':installation')]
[':last-frame', ':black']
```

## Modell

```python
LAST_FRAME = [(hidden(':last-frame'), None)]
IN_AN_INSTALLATION = [(hidden(':last-frame'), 30.0), (hidden(':black'), None)]


def chain_in(mode, sink):
    """The chain that holds in a mode at an output for a picture or at a lamp (FALLBACK-10); without one it holds what came last (DEVICE-63)."""
    if sink.what == 'light':
        return held_first(chain_of(sink.entry.get(':fallback'), 'DmxOut'), ':hold') or [(hidden(':hold'), None)]
    written = held_first(chain_of(option(read_parts(sink.node, 1)[1], ':fallback'), 'Output'), ':last-frame') if sink.node is not None else None
    return LAST_FRAME if mode == ':develop' or is_device(sink.node) else written or (IN_AN_INSTALLATION if mode == ':installation' else LAST_FRAME)
```
