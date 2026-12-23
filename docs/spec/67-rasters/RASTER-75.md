---
type: rule
id: RASTER-75
title: "Der Hinweis, wo sample eine Instanz übergeht"
status: decided
diagnostic: W-HINWEIS-17
decisions:
  - "[[ADR-0104]]"
---
# RASTER-75 Der Hinweis, wo `sample` eine Instanz übergeht

> Ein solches `sample` gibt den Hinweis `W-HINWEIS-17`.

Satz S27 aus F10 ([[ADR-0104]], ohne Karte; beantwortet [[NR-83]]); „ein solches“ ist das `sample` aus [[RASTER-74]]. Der Hinweis sagt, was ein Mensch übersehen kann: dass seine Instanz hier nicht gilt. Der Prüfer gibt ihn, wo der Text zeigt, dass die Texel Records eines solchen Typs sind, an `generate` durch den Körper seines Delegate, auch über einen Namen, den ein `let` bindet. Ein Raster aus Records rechnet das Modell nicht, und es hält an (Kasten `raster-signatures`):

```fuga finding=W-HINWEIS-17@4 open=raster-signatures size=2x1
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(let [r (generate (rel 1.0) (fn [p] (Ton :h 0.9 :s 1.0)))]
  (sample r (vec2 0.5 0.5)))
```

```fuga finding=W-HINWEIS-17@3 open=raster-signatures size=2x1
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(sample (generate (rel 1.0) (fn [p] (Ton :h 0.9 :s 1.0))) (vec2 0.5 0.5))
```

Mit `:filter :nearest` filtert `sample` nicht, mit `derive` schreibt das Programm die Instanz feldweise ([[IFACE-07]]), und ohne Instanz gibt es nichts zu übergehen; dort gibt es keinen Hinweis:

```fuga clean open=raster-signatures size=2x1
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(let [r (generate (rel 1.0) (fn [p] (Ton :h 0.9 :s 1.0)))]
  (sample r (vec2 0.5 0.5) :filter :nearest))
```

```fuga clean open=raster-signatures size=2x1
(defrecord Ton (h Float) (s Float))
(derive Lerp Ton)
(let [r (generate (rel 1.0) (fn [p] (Ton :h 0.9 :s 1.0)))]
  (sample r (vec2 0.5 0.5)))
```

```fuga clean open=raster-signatures size=2x1
(defrecord Ton (h Float) (s Float))
(defrecord Hell (v Float))
(instance Lerp Hell (lerp [a b w] (if (< w 0.5) a b)))
(let [r (generate (rel 1.0) (fn [p] (Ton :h 0.9 :s 1.0)))]
  (sample r (vec2 0.5 0.5)))
```

Ebenso bei einer Instanz eines anderen Interface:

```fuga clean open=raster-signatures size=2x1
(defrecord Ton (h Float) (s Float))
(definterface Hell [t] (hell [(a t)] -> Float))
(instance Hell Ton (hell [a] a.h))
(let [r (generate (rel 1.0) (fn [p] (Ton :h 0.9 :s 1.0)))]
  (sample r (vec2 0.5 0.5)))
```

## Modell

```python
def texel_type_shown(node, facts, t, visited=()):
    """The type of the texels of a raster where the text shows it: of a generate, also through a name a let binds; None
    elsewhere."""
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None or e.path in visited else texel_type_shown(e, facts, t, visited + (e.path,))
    return generated(node, facts, t)


def own_lerp(facts):
    """The types for which the program writes an instance of Lerp with instance."""
    parts = [instance_parts(node) for node in facts.notes.get('instance-forms', [])]
    return {p[1].text for p in parts if p is not None and p[0].text == 'Lerp' and is_name(p[1])}


@rule('RASTER-75')
def lerp_passed_over(facts):
    t, own = typing(facts), own_lerp(facts)
    for node in facts.notes.get('sample', []):
        r, options = call_parts(node)[0][0], call_parts(node)[1]
        typ = None if ':filter' in options else texel_type_shown(r, facts, t)
        if is_record(typ, t) and typ.name in own:
            yield Finding('W-HINWEIS-17', node.line, f'sample filtert ein Raster aus {typ.name} Feld für Feld und übergeht die eigene Instanz von Lerp; wer sie will, liest die Texel mit texel und mischt selbst')
```
