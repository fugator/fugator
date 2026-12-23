---
type: rule
id: MOD-15
title: "Islands und Deklarationen sind im Programm eindeutig"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]] lässt den Namen einer Island, wie er ist; so meldet [[ISLAND-16]] zwei Islands desselben Namens auch aus zwei Modulen. Ein Control, einen Trigger, ein Gerät und ein `Stored` neben einer Island oder einer solchen Deklaration desselben Namens meldet `declared_twice` ([[ADR-0090]]); an einer anderen Deklaration hält das Modell am Kasten `library` an"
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

Andere Deklarationen als `Control`, `Trigger`, `Pen` und `Stored` kennt das Modell noch nicht (NG, NK); an ihnen hält es an:

```fuga clean open=library
(Camera kamera :device 0)
(Camera kamera :device 1)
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

Ein `Stored` und ein Control:

```fuga finding=E-NAME-02@2
(Stored a :type Int :else 0)
(Control a :default 0.0)
(control a)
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

## Modell

```python
@rule('MOD-15')
def declared_twice(facts):
    """An island, a Stored, a Control, a Trigger or a device whose name another of them has, where not both are islands
    (ISLAND-16) or both a Stored (STORE-12): at the later one, and in two modules at both (MOD-16)."""
    alone = [facts.notes.get(kind, []) for kind in ('island-names', 'stored')]
    nodes = sum(alone, []) + [n for kind in ('controls', 'triggers', 'devices') for n in facts.notes.get(kind, [])]
    for node in nodes:
        name = text_of(node.items[1])
        same = [n for n in nodes if n is not node and text_of(n.items[1]) == name and not any(n in a and node in a for a in alone)]
        if any(n.path < node.path or facts.modules and module_of(n, facts) is not module_of(node, facts) for n in same):
            yield Finding('E-NAME-02', node.line, f'{name} heißt im Programm noch eine Island oder Deklaration')
```
