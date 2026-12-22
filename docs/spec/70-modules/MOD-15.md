---
type: rule
id: MOD-15
title: "Islands und Deklarationen sind im Programm eindeutig"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]] lässt den Namen einer Island, wie er ist; so meldet [[ISLAND-16]] zwei Islands desselben Namens auch aus zwei Modulen. Ein Control, einen Trigger, ein Gerät, eine `Venue` und ihre `Output` neben einer Island oder einer solchen Deklaration desselben Namens meldet `declared_twice` ([[ADR-0090]], [[ADR-0124]]); an einer anderen Deklaration hält das Modell am Kasten `library` an"
---
# MOD-15 Islands und Deklarationen sind im Programm eindeutig

> Zwei Islands, zwei Deklarationen oder eine Island und eine Deklaration desselben Namens sind `E-NAME-02`, auch in verschiedenen Modulen.

N15 zu F4, Karte 4 ([[ADR-0073]]).

Das Wurzelmodul hat eine Island `zaehl`, und `takt` auch; der Befund steht an beiden ([[MOD-16]]):

```fuga finding=E-NAME-02@3,E-NAME-02@7
(module haupt)
(use takt)
(defisland zaehl :tick 60 :out [(n Int :init 5)] (send 2 -> n))
(port zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Zwei Geräte desselben Namens:

```fuga finding=E-NAME-02@2
(Camera kamera :device 0)
(Camera kamera :device 1)
1
```

Eine Art, die das Modell nicht kennt, prüft es nicht:

```fuga clean open=library
(Tracker kinect)
(Tracker kinect)
1
```

Zwei Islands melden [[ISLAND-16]] und [[MOD-16]]. Ein Control, ein Trigger oder ein Gerät, dessen Namen weiter oben schon eine Island oder eine solche Deklaration trägt, meldet `declared_twice` ([[ADR-0090]]):

```fuga finding=E-NAME-02@2
(Control a :default 0.0)
(Trigger a)
(fired? a)
```

```fuga finding=E-NAME-02@2
(defisland stift :tick 60 :out [(pen Int :init 0)] (send 1 -> pen))
(Pen stift)
(port stift pen)
```

```fuga finding=E-NAME-02@2
(Trigger t)
(Trigger t)
1
```

In zwei Modulen steht der Befund an beiden ([[MOD-16]]):

```fuga finding=E-NAME-02@3,E-NAME-02@7
(module haupt)
(use takt)
(Control hell :default 0.0)
(control hell)
;; ---
(module takt)
(Control hell :default 0.5)
```

Eine Island nach einem Control desselben Namens:

```fuga finding=E-NAME-02@2
(Control a :default 0.0)
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(control a)
```

Eine `Venue` und die Bild-Ausgänge, die sie nennt, ebenso ([[DEVICE-73]]):

```fuga finding=E-NAME-02@2
(Venue Foyer (Output wand :display 1)
  (Output wand :display 2))
1
```
```fuga finding=E-NAME-02@2
(Venue Foyer (Output wand :display 1))
(Camera wand)
1
```
```fuga finding=E-NAME-02@2
(Venue hell (Output wand :display 1))
(Control hell :default 0.5)
(control hell)
```
```fuga finding=E-NAME-02@3,E-NAME-02@6 size=1x1
(module haupt)
(use saal)
(Trigger wand)
;; ---
(module saal)
(Venue Foyer (Output wand :display 1))
```

Eine Definition desselben Namens daneben ändert daran nichts:

```fuga finding=E-NAME-02@3,E-NAME-02@8
(module haupt)
(use technik)
(Venue foyer (Output wand :display 1))
(defop foyer [] -> Float 0.5)
1
;; ---
(module technik)
(Trigger foyer)
```
```fuga clean value=0.75
(module haupt)
(use technik)
(defop hell [] -> Float 0.25)
(+ (hell) (control hell))
;; ---
(module technik)
(Control hell :default 0.5)
```

## Modell

```python
@rule('MOD-15')
def declared_twice(facts):
    """An island, a Control, a Trigger, a device, a Venue or an Output of it whose name another of them has, where not
    both are islands (ISLAND-16): at the later one, and in two modules at both (MOD-16)."""
    islands = facts.notes.get('islands', [])
    nodes = islands + [n for kind in ('controls', 'triggers', 'devices', 'venues') for n in facts.notes.get(kind, [])]

    def place(node):
        return module_of(facts.top[node.path[0]], facts)       # an Output stands in its Venue

    for node in nodes:
        name = text_of(node.items[1])
        same = [n for n in nodes if n is not node and text_of(n.items[1]) == name and not (n in islands and node in islands)]
        if any(n.path < node.path or facts.modules and place(n) is not place(node) for n in same):
            yield Finding('E-NAME-02', node.line, f'{name} heißt im Programm noch eine Island oder Deklaration')
```
