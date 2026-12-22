---
type: rule
id: DEVICE-80
title: "Die Lampen eines DmxOut"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-02
---
# DEVICE-80 Die Lampen eines DmxOut

> Ein Gerät der Art `DmxOut` nennt seine Lampen selbst: Hinter `:in` steht ein Vektor von Einträgen `(name Typ :at kanal)`.

Satz N80 zu F6 ([[ADR-0124]]). Deine Antwort „Einmal oben, mit Namen“ auf Karte 6. Man denkt in Lampen, nicht in Kanälen: Hängt die Frontlampe auf Tour an Kanal 101, ändert sich eine Zahl oben.

```fuga clean value=() effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1) (wand Color :at 4)])
(output licht.front 0.5)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front Float)])
(output licht.front 0.5)
```
```fuga finding=E-FORM-03@1
(DmxOut licht :universe 1 :in [(front Float :kanal 1)])
(ok? licht)
```

## Modell

```python
@rule('DEVICE-80')
def lamp_without_channel(facts):
    for d, e in entry_types(facts, 'DmxOut'):
        if e.get(':at') is None:
            yield Finding('E-GERAET-02', e.node.line, f'{e.name.text} nennt keinen Kanal; es heißt (name Typ :at kanal)')
```
