---
type: rule
id: ANIM-24
title: "Eine Animation auf der GPU"
status: decided
decisions:
  - "[[ADR-0105]]"
diagnostic: E-GPU-04
---
# ANIM-24 Eine Animation auf der GPU

> Im GPU-Körper gilt eine Animation wie eine Liste wechselnder Länge.

Satz N45 ([[ADR-0105]], F10), neben [[GPU-41]] und [[GPU-28]], deren Wortlaut bleibt. Eingefangen ist sie `E-GPU-04` wie eine Liste ([[GPU-24]]), am Aufruf, als Feld im GPU-Körper `E-GPU-03` wie ein Feld wechselnder Größe:

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Schwung (t Duration) (winkel Float))
(let [wind (anim (list (Schwung :t (seconds 0) :winkel 0.1))) f (fn [x] (match (anim-at wind (seconds 0)) ((Some k) (+ x k.winkel)) (_ x)))]
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
```

Auf der CPU aufgerufen geht es, in binary32 0.35:

```fuga clean value=0.3499999940395355
(defrecord Schwung (t Duration) (winkel Float))
(let [wind (anim (list (Schwung :t (seconds 0) :winkel 0.1))) f (fn [x] (match (anim-at wind (seconds 0)) ((Some k) (+ x k.winkel)) (_ x)))]
  (f 0.25))
```

```fuga finding=E-GPU-03@3 size=2x1
(defrecord Schwung (t Duration) (winkel Float))
(defrecord Wind (a (Anim Schwung)) (stark Float))
(let [w (Wind :a (anim (list Schwung)) :stark 1.0)] (generate (rel 1.0) (fn [p] (let [b w.a] p.uv.x))))
```

Ebenso hinter `Some`:

```fuga finding=E-GPU-03@3 size=2x1
(defrecord Schwung (t Duration) (winkel Float))
(defrecord Wind (a (Option (Anim Schwung))))
(let [w (Wind :a (None))] (generate (rel 1.0) (fn [p] (if (is w.a None) p.uv.x 0.0))))
```

Reicht der GPU-Körper sie an einen Operator, steht der Fehler einmal da, wo er sie einfängt:

```fuga finding=E-GPU-04@5 size=2x1
(defrecord Schwung (t Duration) (winkel Float))
(defop halb [(a (Anim Schwung)) (x Float)] -> Float (let [b a] (* 0.5 x)))
(let [wind (anim (list (Schwung :t (seconds 0) :winkel 0.1)))]
  (generate (rel 1.0) (fn [p] (halb
    wind p.uv.x))))
```

Ein Feld fester Größe daneben liest der GPU-Körper ([[GPU-28]]); was eine Animation gibt, rechnet ein Programm vorher auf der CPU, wie SZ-17 die Pose jedes Strichs ([[POSE-23]]):

```fuga clean value=2x1[1.25;1.75] size=2x1
(defrecord Schwung (t Duration) (winkel Float))
(defrecord Wind (a (Anim Schwung)) (stark Float))
(let [w (Wind :a (anim (list Schwung)) :stark 1.0)] (generate (rel 1.0) (fn [p] (+ p.uv.x w.stark))))
```

## Modell

```python
def on_the_gpu_as_a_list(facts, kind, what):
    """A value of this type of the library that a GPU body reads from outside, as GPU-41 a list, or as a field, as GPU-28 a field."""
    t = typing(facts)
    bodies = gpu_bodies(facts)
    captured, fields = set(), set()
    for use in facts.uses:
        typ = seen(t.types.get(use.path, ANY), t)
        if use.binding is not None and not is_field_path(node_at(facts, use.path)) and isinstance(typ, Con) and typ.name == kind:
            captured |= {use.line if line is None else line for place, line in bodies
                         if lies_in(use.path, place) and not belongs_to(use.binding.place, place)}
    for path, typ in t.types.items():
        node = node_at(facts, path)
        if is_field_path(node) and unfixed(typ, t, kinds=(kind,)) is not None:
            fields |= {node.line if line is None else line for place, line in bodies if lies_in(path, place)}
    for line in sorted(captured):
        yield Finding('E-GPU-04', line, f'{what} im GPU-Körper gilt wie eine Liste wechselnder Länge; auf der CPU lesen')
    for line in sorted(fields):
        yield Finding('E-GPU-03', line, f'{what} als Feld im GPU-Körper; Felder fester Größe')


@rule('ANIM-24')
def anim_on_the_gpu(facts):
    return on_the_gpu_as_a_list(facts, ANIM, 'eine Animation')
```
