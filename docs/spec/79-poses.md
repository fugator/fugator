---
type: chapter
title: "Posen im Raum"
status: draft
date: 2026-12-22
needs:
  - "[[77-draw]]"
  - "[[78-math]]"
---
# Posen im Raum

Das Kapitel bringt aus dem Paket „Gemälde und Animation“ ([[ADR-0105]]) die Pose, mit der ein Gemälde oder eine Gruppe von Gemälden im Raum liegt: ihren Ort, ihre Drehung als Quaternion und ihre Größe, dazu das Kreuzprodukt `cross`, das Malen auf eine Ebene im Raum mit `project` und die Pose am Strich von `draw-strokes` ([[77-draw]]), mit der Antwort auf Karte K1 („A: draw-strokes liest pose“) und auf Karte K2 („B: Nein, Breite bleibt in der Welt“). Gemälde und Gruppen selbst sind Records des Programms; die Bibliothek bringt die Posen und `compose`, und den Baum aus Gruppen läuft das Programm selbst ab (F1 in [[ADR-0105]], [[NR-101]]).

Gerechnet wird wie beim Zeichnen ([[76-camera]], „Rechnen beim Zeichnen“): jeder Schritt in `Float`, in der Folge, in der der Satz ihn schreibt, ein Produkt zweier Vektoren von links wie `dot` ([[LIB-36]]) und das Kreuzprodukt wie [[POSE-01]]. Das Modell hält eine Drehung als ihre vier Zahlen (w, x, y, z) und eine Pose als Ort, Drehung und Größe.

## Die Records

`Quat`, `Pose` und `Hit` sind Records der Bibliothek ([[POSE-02]], [[POSE-05]], [[POSE-14]]). Ihre Felder liest ein Feldpfad wie die eines eigenen Records ([[REC-04]]), und gebaut werden sie wie einer ([[POSE-25]]). Ob sie `=` haben, sagt die Bibliothek, wie bei jedem Record der Bibliothek (Z4 in [[ADR-0036]]); dort hält das Modell an. Ein eigener Typ desselben Namens verdeckt den der Bibliothek ([[MOD-30]]).

```python
QUAT, POSE, HIT = Con('Quat'), Con('Pose'), Con('Hit')


def library_record(name, fields):
    """A record the library brings (POSE-02, POSE-05, POSE-14): a type of the library with these fields."""
    LIBRARY_RECORDS[name] = fields
    LIBRARY_TYPES[name] = Con(name)


EQUALITY.append(lambda whole, node, t: ONLY_LIBRARY if isinstance(whole, Con) and whole.name in LIBRARY_RECORDS else None)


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


TAKES = {}                # head -> what each argument of a name of this chapter must be: a type, or several in a tuple


def of_type(v, want):
    """Is v a value of this type, with all its fields: a Float, a vector of Floats, a camera or a record of the library?"""
    if isinstance(want, tuple):
        return any(of_type(v, w) for w in want)
    fields = CAMERA_FIELDS if want == CAMERA else LIBRARY_RECORDS.get(want.name)
    if fields is not None:
        return isinstance(v, Record) and v.name == want.name and all(of_type(x, fields[f]) for f, x in v.fields)
    if want == FLOAT:
        return isinstance(v, float)
    return isinstance(v, Vector) and [type(c) for c in v.components] == [float] * {VEC2: 2, VEC3: 3}[want]


def arrived(v, want, node):
    """v, which must have the type want: the type of p in the delegate of generate the checker does not know."""
    if not of_type(v, want):
        not_modelled('raster-signatures', f'{node.items[0].text} mit {show_value(v)} in Zeile {node.line}')
    return v


def typed_values(head, node, env, run):
    return [arrived(v, want, node) for v, want in zip(library_values(head, node, env, run), TAKES[head])]


def fixed_call(head, wants, result):
    """A name of this chapter whose arguments have these types, in their order, and whose call has this type."""
    library_calls(head)
    TAKES[head] = wants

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
    return ', '.join(found) if found else show_value(*run_program(trees, 1))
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

Im Delegate von `generate` kennt der Prüfer den Typ von `p` und seiner Felder nicht (Kasten `raster-signatures` in [[67-rasters]]). Kommt dort beim Rechnen an einem Namen dieses Kapitels etwas anderes an, als er nimmt, auch als Feld einer Pose oder einer Kamera, hält das Modell an, wie bei den Namen der Vektoren ([[73-library]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [q (place (pose) p.uv.x)] q.x)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [q (place (pose) p.px)] q.x)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [c (cross p.uv (vec3 1.0 0.0 0.0))] c.x)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [e (invert p)] e.scale)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [e (compose (pose) (pose :scale p.uv))] e.scale)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (match (project p.uv (pose) :camera p) ((Some h) h.scale) (_ 0.0))))
```

Passt es, rechnet es:

```fuga clean value=2x1[0.5;1.5] size=2x1
(generate (rel 1.0) (fn [p] (let [q (place (pose :scale 2.0) p.uv)] q.x)))
```

## Malen auf eine Ebene im Raum

Julia sieht am Display das Bild einer Kamera und malt auf eine Ebene im Raum: Jeder Punkt des Stifts ist eine Lage in der Welt der Kamera ohne Angabe ([[CAM-08]], Z5 in [[ADR-0094]]), und `project` sucht den Punkt der Ebene, an dem die Kamera zeigt, was die Kamera ohne Angabe dort zeigt. Gefittet wird danach, in der Ebene, mit `fit-curve` über die projizierten Punkte ([[DRAW-73]], F5 in [[ADR-0105]]).

![[POSE-15]]

![[POSE-16]]

![[POSE-17]]

![[POSE-18]]

![[POSE-19]]

![[POSE-20]]

![[POSE-21]]

![[POSE-26]]

![[NR-110]]

## Die Pose am Strich

Ein Element ohne Feld `pose` und ein Aufruf ohne Slot `:pose` zeichnen, wie [[77-draw]] es sagt; mit einer Pose liegt die Kurve in der Ebene z = 0 ihres Bilds, `:offset` rückt in dieser Ebene, und erst die Pose legt den Strich in die Welt (F3 in [[ADR-0105]]). Seine Breite bleibt in Einheiten der Welt ([[DRAW-14]], [[DRAW-70]]), auch wenn die Pose ihn größer macht (Karte K2).

![[POSE-22]]

![[POSE-23]]

![[POSE-24]]
