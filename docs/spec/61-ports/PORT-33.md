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

Welche Deklarationen Nachrichten annehmen, weiß das Modell noch nicht (NG, NK); an einem `send` an eine Deklaration hält es an (Kasten `sources`):

```fuga clean open=sources
(Control fader)
(send 1.0 -> fader)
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
@rule('PORT-33')
def main_target_takes_none(facts):
    for node in facts.notes.get('island-targets', []):
        yield Finding('E-PORT-04', node.line, f'{node.items[3].text} ist eine Island und nimmt keine Nachricht an')
```
