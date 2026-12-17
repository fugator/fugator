---
type: rule
id: MOD-33
title: "Was zum Programm gehört"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`reached` in [[70-modules]]"
---
# MOD-33 Was zum Programm gehört

> Das Programm ist das Wurzelmodul mit jedem Modul des Projekts, das von ihm aus über `use` zu erreichen ist, jedes genau einmal.

N38 zu P2 ([[ADR-0073]]).

`anzeige` benutzt `takt` auch; `zaehl` gibt es einmal, ohne `E-NAME-02`:

```fuga clean value=0,2,2,2
(module haupt)
(use takt anzeige)
(+ (port zaehl n) (stand))
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

Ein Modul, das niemand benutzt, gehört nicht dazu, auch mit einem Fehler nicht:

```fuga clean value=1
(module haupt)
1
;; ---
(module nie)
(defop f [] -> Int true)
```
