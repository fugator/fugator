---
type: rule
id: MOD-15
title: "Islands und Deklarationen sind im Programm eindeutig"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]] lässt den Namen einer Island, wie er ist; so meldet [[ISLAND-16]] zwei Islands desselben Namens auch aus zwei Modulen. Ein Control, einen Trigger, ein Gerät, eine `Venue`, ihre `Output`, `Presets`, `Cues`, `Bindings` und ein `Stored` neben einer Island oder einer solchen Deklaration desselben Namens meldet `declared_twice` ([[ADR-0090]], [[ADR-0124]], [[ADR-0170]]); an einer anderen Deklaration hält das Modell am Kasten `library` an"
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

Zwei Islands melden [[ISLAND-16]] und [[MOD-16]], zwei `Stored` [[STORE-12]] und [[MOD-16]]. Ein Control, ein Trigger, ein Gerät oder ein `Stored`, dessen Namen weiter oben schon eine Island oder eine andere solche Deklaration trägt, meldet `declared_twice` ([[ADR-0090]]):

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
(Camera foyer)
```

Das Wort `Output` gehört der `Venue`, auch wo ein Modul einen Fall so nennt:

```fuga clean value=1
(module haupt)
(use technik)
(defenum Teil (Output) (Eingang))
(Venue foyer (Output wand :display 1))
1
;; ---
(module technik)
(defenum Seite (Output) (Rand))
```

Ein `Stored` und ein Control:

```fuga finding=E-NAME-02@2
(Stored a :type Int :else 0)
(Control a :default 0.0)
(control a)
```

Zwei Cue-Listen, und Presets, die heißen wie ein Control ([[99-cues]]):

```fuga finding=E-NAME-02@3,E-NAME-02@4
(Control w :default 0.0)
(Cues M (Cue 1 :set {w 0.5}))
(Cues M (Cue 1 :set {w 1.0}))
(Presets w (Preset hell {w 1.0}))
(control w)
```

Auch neben zwei `Stored` steht an jeder Stelle ein Befund; den am zweiten `Stored` gibt [[STORE-12]]:

```fuga finding=E-NAME-02@2,E-NAME-02@3
(Control a :default 0.0)
(Stored a :type Int :else 0)
(Stored a :type Int :else 0)
1
```

Ein `defop` ist keine von beiden ([[ADR-0073]]): Er darf heißen wie ein Control, ein Trigger oder ein `Stored`, und wo das Programm die Deklaration liest, ist sie gemeint, auch in einem Programm aus mehreren Modulen:

```fuga clean value=1.5,1.5
(module haupt)
(use takt)
(Control hell :default 1.0)
(Trigger los)
(Stored start :type Float :else 0.5)
(defop hell [] -> Float 7.0)
(defop los [] -> Float 7.0)
(defop start [] -> Float 7.0)
(if (fired? los) (hell) (+ (control hell) (stored start)))
;; ---
(module takt)
(defop eins [] -> Int 1)
```

Ebenso, wenn beide aus einem anderen Modul kommen, mit und ohne Vorsatz:

```fuga clean value=8.0,8.0
(module haupt)
(use pult)
(+ (hell) (control hell))
;; ---
(module pult)
(Control hell :default 1.0)
(defop hell [] -> Float 7.0)
```

```fuga clean value=8.0,8.0
(module haupt)
(use pult :as p)
(+ (p/hell) (control p/hell))
;; ---
(module pult)
(defop hell [] -> Float 7.0)
(Control hell :default 1.0)
```

Zwei Module, die einen `defop` bringen, streiten um den Namen auch dann, wenn eines ihn dazu deklariert ([[MOD-12]]):

```fuga finding=E-NAME-06@4
(module haupt)
(use pult)
(use wand)
(hell)
;; ---
(module pult)
(defop hell [] -> Float 7.0)
(Control hell :default 1.0)
;; ---
(module wand)
(defop hell [] -> Float 9.0)
```

## Modell

```python
@rule('MOD-15')
def declared_twice(facts):
    """An island, a Stored, a Control, a Trigger, a device, a Venue or an Output of it, a Timeline, Presets, Cues or
    Bindings whose name another of them has: at the later one, and in two modules at both (MOD-16). An island beside an island and a Stored beside a Stored have
    their own rules (ISLAND-16, STORE-12, MOD-16); what one of those reports is not reported again."""
    alone = [facts.notes.get(kind, []) for kind in ('island-names', 'stored')]
    nodes = sum(alone, []) + [n for kind in ('controls', 'triggers', 'devices', 'venues', 'timelines', 'desk') for n in facts.notes.get(kind, [])]

    def place(node):
        return module_of(facts.top[node.path[0]], facts)       # an Output stands in its Venue

    for node in nodes:
        name = text_of(node.items[1])
        against = [n for n in nodes if text_of(n.items[1]) == name
                   and (n.path < node.path or facts.modules and place(n) is not place(node))]
        if against and not any(n in a and node in a for n in against for a in alone):
            yield Finding('E-NAME-02', node.line, f'{name} heißt im Programm noch eine Island oder Deklaration')
```
