---
type: rule
id: MOD-49
title: "Instanzen gelten im ganzen Programm"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`modules_read` in [[70-modules]] nimmt jede `instance` und jedes `derive` jedes Moduls des Programms in das eine Programm, das die anderen Kapitel lesen"
---
# MOD-49 Instanzen gelten im ganzen Programm

> Eine `instance` und ein `derive` gelten im ganzen Programm, auch in Modulen, die ihr Modul nicht benutzen.

N54 zu P7 ([[ADR-0073]]).

Die Instanz steht in `extra`; das Wurzelmodul benutzt `extra` nicht:

```fuga clean value=0.75
(module haupt)
(use formen masse wiegen)
(+ (wiege) (groesse (P :x 0.25)))
;; ---
(module formen)
(defrecord P (x Float))
;; ---
(module masse)
(definterface Groesse [t] (groesse [(a t)] -> Float))
;; ---
(module extra)
(use formen masse)
(instance Groesse P (groesse [a] a.x))
;; ---
(module wiegen)
(use formen masse extra)
(defop wiege [] -> Float (groesse (P :x 0.5)))
```
