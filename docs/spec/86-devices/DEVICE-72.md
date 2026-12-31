---
type: rule
id: DEVICE-72
title: "Der Bild-Ausgang main"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-72 Der Bild-Ausgang main

> Ein Programm ohne `Venue` hat einen Bild-Ausgang, `main`.

Satz N72 zu F5 ([[ADR-0124]]). Ein `NdiOut` kommt dazu ([[NDI-09]]).

```fuga clean value=() effects=1x1[1.0]->main size=1x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga finding=E-PORT-04@1 size=1x1
(output wand (generate (rel 1.0) (fn [p] 1.0)))
```

Mit einer `Venue` gibt es nur, was sie nennt, auch wenn sie nichts nennt:

```fuga finding=E-PORT-04@2 size=1x1
(Venue saal)
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

## Modell

```python
def places(trees):
    """The declarations (Venue name (Output n …) …), each with its Outputs."""
    return [(t, [o for o in t.items[2:] if is_call(o) and o.items[0].text == 'Output' and read_parts(o, 1) is not None])
            for t in trees if is_call(t) and t.items[0].text == 'Venue' and len(t.items) > 1 and is_name(t.items[1])]


def for_pictures(trees):
    """The outputs for a picture: those the Venue names, else main (SOURCES in 61-ports)."""
    venues = places(trees)
    outputs = {o.items[1].text: Sink(o, 'image') for t, shown_ in venues for o in shown_}
    return outputs if venues else {'main': Sink(None, 'image')}


@scanner('Venue')
def scan_venue(node, scope, owner, facts):
    found = [shown_ for t, shown_ in places([node])]
    if len(node.path) != 1 or not found or len(found[0]) != len(node.items) - 2 or any(
            key.text not in (':display', ':fallback', ':rate') for o in found[0] for key, value in read_parts(o, 1)[1]):
        leave_open(facts, 'library', f'Venue in Zeile {node.line}')
        return
    if facts.notes.get('venues'):                          # its outputs may name the same places again: no text says so
        leave_open(facts, 'library', f'eine zweite Venue in Zeile {node.line}')
        found = [[]]
    for o in found[0]:
        if twice(read_parts(o, 1)[1]):
            leave_open(facts, 'signatures', f'eine Angabe zweimal an {given_name(o)} in Zeile {o.line}')
    for named in (node, *found[0]):
        facts.note('venues', named)


SOURCES.append(for_pictures)
```
