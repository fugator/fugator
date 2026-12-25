---
type: rule
id: PORT-47
title: "Eine Lampe beim Namen"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-04
---
# PORT-47 Eine Lampe beim Namen

> `g.n` nennt als Ziel den Eintrag `n` des Geräts `g`; gibt es `g` nicht oder hat es keinen, meldet der Prüfer `E-PORT-04`.

Satz N81 zu F6, W3 ([[ADR-0124]]). `licht.front` liest sich wie `par.dimmer` in `09-licht`. In einem anderen Modul steht der Vorsatz davor, `l/licht.front` ([[MOD-21]]). Ein Name, den ein `let` bindet, verdeckt auch ein solches Ziel nicht ([[PORT-14]]).

```fuga clean value=() effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(let [licht 0.5] (output licht.front licht))
```
```fuga finding=E-PORT-04@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.frnt 0.5)
```
```fuga finding=E-PORT-04@1
(output saal.front 0.5)
```
```fuga finding=E-PORT-04@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 :out [(hell Float :to licht.frnt)] (send 0.5 -> hell))
```
```fuga finding=E-PORT-04@1
(send 1.0 -> saal.front)
```

Unter `:out` steht nichts, an das man ausgibt:

```fuga finding=E-PORT-04@2
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(output sensor.abstand 0.5)
```
```fuga finding=E-PORT-04@2
(Control hell :default 0.5)
(output hell.wert 0.5)
```

Ein `Output` einer `Venue` heißt für sich; er steht nicht unter ihrem Namen ([[DEVICE-73]]):

```fuga finding=E-PORT-04@2 size=1x1
(Venue saal (Output wand :display 1))
(output saal.wand (generate (rel 1.0) (fn [p] 1.0)))
```

An einer Deklaration, deren Art das Modell nicht kennt, hält es an:

```fuga clean open=library
(Fixture par :profile "par64")
(output par.dimmer 0.5)
```
```fuga finding=E-MODUL-01@1
(use buehne)
(output licht.front 0.5)
```
```fuga clean value=() effects=0.5->licht.front
(module haupt)
(use technik :as l)
(output l/licht.front 0.5)
;; ---
(module technik)
(DmxOut licht :universe 1 :in [(front Float :at 1)])
```

## Modell

```python
@rule('PORT-47')
def no_such_entry(facts):
    devices = heads_in(facts).devices
    for node, target, how in named_targets(facts):
        device = target.partition('.')[0]
        waits = device in devices and unfinished(devices[device]) or declaration_of(device, facts) is not None and not of_known_kind(device, facts)
        if '.' in target and target not in heads_in(facts).sinks and not waits and not from_outside(node, target, facts):
            yield Finding('E-PORT-04', node.line, f'das Ziel {target} gibt es nicht')
```
