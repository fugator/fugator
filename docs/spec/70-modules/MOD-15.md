---
type: rule
id: MOD-15
title: "Islands und Deklarationen sind im Programm eindeutig"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]] lässt den Namen einer Island, wie er ist; so meldet [[ISLAND-16]] zwei Islands desselben Namens auch aus zwei Modulen. An einer Deklaration hält das Modell am Kasten `library` an"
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

Deklarationen kennt das Modell noch nicht (NG, NK); an ihnen hält es an:

```fuga clean open=library
(Camera kamera :device 0)
(Camera kamera :device 1)
1
```

Zwei Islands melden [[ISLAND-16]] und [[MOD-16]]; dieser Satz bringt keinen eigenen Code.
