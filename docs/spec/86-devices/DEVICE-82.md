---
type: rule
id: DEVICE-82
title: "Welche Typen eine Lampe hat"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-02
---
# DEVICE-82 Welche Typen eine Lampe hat

> Der Typ eines Eintrags unter `:in` ist `Float`, `Color` oder `Int`; ein anderer ist `E-GERAET-02`.

Satz N82 zu P13 ([[ADR-0124]]).

```fuga clean value=() effects=128->licht.roh
(DmxOut licht :universe 1 :in [(front Float :at 1) (wand Color :at 4) (roh Int :at 9)])
(output licht.roh 128)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front Bool :at 1)])
(ok? licht)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front Bool :at 1) (hinten Float :at 2)])
(ok? licht)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front (Events Float) :at 1)])
(ok? licht)
```

Was man an die Lampe ausgibt, hat ihren Typ:

```fuga finding=E-TYP-09@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front (rgb 1.0 0.0 0.0))
```
```fuga clean value=() effects=1.0->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front 1)
```

Das gilt auch für den Ausgang einer Island, der mit `:to` an die Lampe geht ([[PORT-45]]):

```fuga finding=E-TYP-09@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 :out [(hell String :to licht.front)] (send "an" -> hell))
```

Ein Raster und ein Wert auf der GPU gehen an keine Lampe; zurück kommt ein Wert nur mit `readback` ([[GPU-11]]). Wo der Text es nicht zeigt, hält erst der Lauf an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga finding=E-TYP-09@2 size=2x1
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga finding=E-TYP-09@3 size=2x1
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(let [hell (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  (output licht.front hell))
```
```fuga clean open=raster-signatures size=2x1
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defop hell [] -> Float (generate (rel 1.0) (fn [p] 1.0)))
(output licht.front (hell))
```

## Modell

```python
LAMP_TYPES = {'Float': 1, 'Color': 3, 'Int': 1}      # the channels of each


ENTRY_TYPES['DmxOut'] = lambda e, found: text_of(e.type) in LAMP_TYPES


@rule('DEVICE-82')
def type_of_a_lamp(facts):
    for d, e in wrong_types(facts, 'DmxOut'):
        yield Finding('E-GERAET-02', e.node.line, f'eine Lampe hat den Typ Float, Color oder Int, nicht {text_of(e.type)}')


def for_a_lamp(sink, value, got, node, t):
    typ = type_from(sink.entry.type, t)
    t.expect(typ if sink.entry.get(':count') is None else Con('List', (typ,)), got, node.line, f'was {sink.entry.name.text} leuchtet')


TAKEN['light'] = for_a_lamp
```
