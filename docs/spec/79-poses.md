---
type: chapter
title: "Posen im Raum"
status: draft
date: 2026-12-22
needs:
  - "[[77-draw]]"
---
# Posen im Raum

Das Kapitel bringt aus dem Paket „Gemälde und Animation“ ([[ADR-0105]]) die Pose, mit der ein Gemälde oder eine Gruppe von Gemälden im Raum liegt: ihren Ort, ihre Drehung als Quaternion und ihre Größe, dazu das Kreuzprodukt `cross`, das Malen auf eine Ebene im Raum mit `project` und die Pose am Strich von `draw-strokes` ([[77-draw]]), mit der Antwort auf Karte K1 („A: draw-strokes liest pose“) und auf Karte K2 („B: Nein, Breite bleibt in der Welt“). Gemälde und Gruppen selbst sind Records des Programms; die Bibliothek bringt die Posen und `compose`, und den Baum aus Gruppen läuft das Programm selbst ab (F1 in [[ADR-0105]], [[NR-101]]).

Gerechnet wird wie beim Zeichnen ([[76-camera]], „Rechnen beim Zeichnen“): jeder Schritt in `Float`, in der Folge, in der der Satz ihn schreibt, ein Produkt zweier Vektoren von links wie `dot` ([[LIB-36]]) und das Kreuzprodukt wie [[POSE-01]]. Das Modell hält eine Drehung als ihre vier Zahlen (w, x, y, z) und eine Pose als Ort, Drehung und Größe.

## Die Records

`Quat`, `Pose` und `Hit` sind Records der Bibliothek ([[POSE-02]], [[POSE-05]], [[POSE-14]]). Ihre Felder liest ein Feldpfad wie die eines eigenen Records ([[REC-04]]), und gebaut werden sie wie einer ([[POSE-25]]). Ob sie `=` haben, sagt die Bibliothek, wie bei jedem Record der Bibliothek (Z4 in [[ADR-0036]]); dort hält das Modell an. Ein eigener Typ desselben Namens verdeckt den der Bibliothek ([[MOD-30]]).

```python
QUAT, POSE, HIT = Con('Quat'), Con('Pose'), Con('Hit')
POSE_RECORDS = {}         # name of a record of the library from this chapter -> {field: its type}, in their order


def library_record(name, fields):
    """A record the library brings (POSE-02, POSE-05, POSE-14): a type of the library with these fields."""
    POSE_RECORDS[name] = fields
    LIBRARY_TYPES[name] = Con(name)


FIELD_TYPES.append(lambda whole, name, node, t: POSE_RECORDS[whole.name].get(name)
                   if isinstance(whole, Con) and whole.name in POSE_RECORDS else None)
EQUALITY.append(lambda whole, node, t: ONLY_LIBRARY if isinstance(whole, Con) and whole.name in POSE_RECORDS else None)


def quat_of(q):
    """The four numbers of a Quat: (w, x, y, z)."""
    f = dict(q.fields)
    return tuple(f[name] for name in 'wxyz')


def quat_value(q):
    return Record('Quat', tuple(zip('wxyz', q)))


def pose_of(e):
    """(pos, rot, scale) of a Pose: pos as three numbers, rot as four."""
    f = dict(e.fields)
    return f['pos'].components, quat_of(f['rot']), f['scale']


def pose_value(pos, rot, scale):
    return Record('Pose', (('pos', Vector(pos)), ('rot', quat_value(rot)), ('scale', scale)))


def fixed_call(head, wants, result):
    """A name of this chapter whose arguments have these types, in their order, and whose call has this type."""
    library_calls(head)

    def typed(node, t):
        def check(args):
            for want, got, a in zip(wants, args, node.items[1:]):
                t.expect(want, got, a.line, head)
            return result
        return library_typed(head, node, t, len(wants), len(wants), check)
    TYPERS[head] = typed


def first_value(text):
    """For the examples: what a program gives in its first tick, as the model shows it; what the checker finds or
    where it stops, instead (as picture in 76-camera does for an image)."""
    trees = read(text)
    facts = gather(trees)
    found = [f.code for check in RULES.values() for f in check(facts)] + list(facts.undetermined)
    return ', '.join(found) if found else show_value(run_ticks(trees, 1, ())[0][0])
```

![[POSE-02]]

![[POSE-05]]

![[POSE-14]]

![[POSE-25]]

## Das Kreuzprodukt

![[POSE-01]]

## Drehungen

Eine Drehung ist eine `Quat` der Länge 1. Eine andere rechnen `place`, `compose` und `invert` nach denselben Sätzen, ohne Warnung; dann ist es keine Drehung mehr (P8 in [[ADR-0105]]).

![[POSE-03]]

![[POSE-04]]

![[POSE-10]]

![[POSE-12]]

## Posen

![[POSE-06]]

![[POSE-07]]

![[POSE-08]]

![[POSE-09]]

![[POSE-11]]

![[POSE-13]]

## Malen auf eine Ebene im Raum

Julia sieht am Display das Bild einer Kamera und malt auf eine Ebene im Raum: Jeder Punkt des Stifts ist eine Lage in der Welt der Kamera ohne Angabe ([[CAM-08]], Z5 in [[ADR-0094]]), und `project` sucht den Punkt der Ebene, an dem die Kamera zeigt, was die Kamera ohne Angabe dort zeigt. Gefittet wird danach, in der Ebene, mit `fit-curve` über die projizierten Punkte ([[DRAW-73]], F5 in [[ADR-0105]]).

![[POSE-15]]

![[POSE-16]]

![[POSE-17]]

![[POSE-18]]

![[POSE-19]]

![[POSE-20]]

![[POSE-21]]

![[NR-110]]

## Die Pose am Strich

Ein Element ohne Feld `pose` und ein Aufruf ohne Slot `:pose` zeichnen, wie [[77-draw]] es sagt; mit einer Pose liegt die Kurve in der Ebene z = 0 ihres Bilds, `:offset` rückt in dieser Ebene, und erst die Pose legt den Strich in die Welt (F3 in [[ADR-0105]]). Seine Breite bleibt in Einheiten der Welt ([[DRAW-14]], [[DRAW-70]]), auch wenn die Pose ihn größer macht (Karte K2).

![[POSE-22]]

![[POSE-23]]

![[POSE-24]]
