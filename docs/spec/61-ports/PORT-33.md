---
type: rule
id: PORT-33
title: "Ein Ziel von main, das keine Nachrichten annimmt"
status: decided
decisions:
  - "[[ADR-0073]]"
diagnostic: E-PORT-04
---
# PORT-33 Ein Ziel von main, das keine Nachrichten annimmt

> Nennt dort ein Ziel eine Island oder eine Deklaration, die keine Nachrichten annimmt, meldet der Prüfer `E-PORT-04`.

N31 zu F9, Karte 9 ([[ADR-0073]]).

`zaehl` ist eine Island:

```fuga finding=E-PORT-04@2
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(send 1 -> zaehl)
```

Auch eine Island aus einem anderen Modul:

```fuga finding=E-PORT-04@3
(module haupt)
(use takt)
(send 1 -> zaehl)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Welche Deklarationen Nachrichten annehmen, sagt [[86-devices]]: `OscOut`, `MidiOut` und `Serial`. Ein Control nimmt keine:

```fuga finding=E-PORT-04@2
(Control fader)
(send 1.0 -> fader)
```

Eine `Venue` auch nicht:

```fuga finding=E-PORT-04@2
(Venue saal (Output wand :display 1))
(send 1 -> saal)
```

Auch in einer Liste auf der obersten Ebene steht der `send` in `main`:

```fuga finding=E-PORT-04@2
(Control fader)
[(do (send 1.0 -> fader) 2)]
```

```fuga clean value=[3|2] effects=1->p
[(+ 1 2) (do (send 1 -> p) 2)]
```

```fuga clean value=() effects=/go->qlab
(OscOut qlab :address "10.0.0.5" :port 53000)
(send (osc "/go") -> qlab)
```

## Modell

Ebenso eine Island mit Vorsatz ([[MOD-21]]):

```fuga finding=E-PORT-04@3
(module haupt)
(use takt :as t)
(send 1 -> t/zaehl)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```python
NO_ISLAND = '{} ist eine Island und nimmt keine Nachricht an'       # the same in an operator (EFFECT-20), so that what stands in a clip is said once (LINE-41)


@rule('PORT-33')
def main_target_takes_none(facts):
    for node in facts.notes.get('island-targets', []):
        yield Finding('E-PORT-04', node.line, NO_ISLAND.format(node.items[3].text))
    for node, target in sends_to_none(facts, None):
        yield Finding('E-PORT-04', node.line, f'{target} nimmt keine Nachrichten')
```
