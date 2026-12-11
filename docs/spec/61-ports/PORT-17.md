---
type: rule
id: PORT-17
title: "Der Typ des Ports"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-17 Der Typ des Ports

> Ein gesendeter Wert hat den Typ des Ports; gelesen wird der Typ des Ports, mit `:all` Events dieses Typs.

Aus Z10 ([[ADR-0056]]), mit kern 2 Nr. 8 und 9 und E15. Typen prüft das Modell nicht (Kasten `signatures` in [[20-expressions]]); wo ein gesendeter oder gelesener Wert eine andere Art hat als der Port, hält es dort an, ebenso an einem Port, dessen Typ nicht `Int`, `Float`, `Bool` oder Events eines davon ist.

Der Ausgang `n` hat den Typ `Float`, gesendet wird ein `Int`:

```fuga clean open=signatures
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1 -> n))
```

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.0 -> n))
(port a n)
```

Auch ein Startwert am Leser hat den Typ des Ports:

```fuga clean open=signatures
(defisland a :tick 60 :out [(n Float)]
  (send 1.0 -> n))
(port a n :init 0)
```

`:all` gibt Events vom Typ des Ports; `count` zählt sie (Z4):

```fuga clean value=0,2,2
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(count (port a n :read :all))
```
