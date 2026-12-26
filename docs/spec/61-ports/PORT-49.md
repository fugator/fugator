---
type: rule
id: PORT-49
title: "output an etwas anderes"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-04
---
# PORT-49 output an etwas anderes

> Ein `output` an einen Namen, der kein Ausgang für Bild, Ton oder Licht ist, meldet der Prüfer mit `E-PORT-04`.

Satz N96 zu F5 ([[ADR-0124]]).

```fuga finding=E-PORT-04@2
(OscOut qlab :address "10.0.0.5" :port 53000)
(output qlab 0.5)
```
```fuga finding=E-PORT-04@1
(output wand 0.5)
```

Eine `Venue` ist keiner, ihre `Output` sind welche ([[DEVICE-73]]):

```fuga finding=E-PORT-04@2 size=1x1
(Venue saal (Output wand :display 1))
(output saal (generate (rel 1.0) (fn [p] 1.0)))
```

Der eigene Ausgang einer Island ist auch keiner; an ihn sendet sie:

```fuga finding=E-PORT-04@2
(defisland a :tick 60 :out [(hell Float :init 0.0)]
  (output hell 0.5))
(port a hell)
```

Heißt er wie ein Ausgang für Ton, meint `output` diesen, und der eigene behält seinen Wert:

```fuga clean value=0.25,0.25
(AudioOut boxen)
(defisland a :tick 48000 :block 256 :out [(boxen Float :init 0.25)]
  (output boxen 0.75))
(port a boxen)
```
```fuga clean value=() effects=1x1[1.0]->main size=1x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga finding=E-MODUL-01@1
(use buehne)
(output wand 0.5)
```
```fuga open=library
(Stream netz :url "x")
(output netz 0.5)
```

## Modell

```python
@rule('PORT-49')
def output_to_none(facts):
    for node, target, how in named_targets(facts):
        if how == 'output' and '.' not in target and not shows(target, facts) and not from_outside(node, target, facts):
            if declaration_of(target, facts) is None and not venue_unfinished(facts) or of_known_kind(target, facts):
                yield Finding('E-PORT-04', node.line, f'{target} ist kein Ausgang für Bild, Ton oder Licht')
```
