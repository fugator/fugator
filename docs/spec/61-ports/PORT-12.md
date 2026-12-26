---
type: rule
id: PORT-12
title: "Mehrmals an denselben Wert-Port"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: Die Nachrichten eines Ticks tragen ihre Nummer in der Folge des Sendens (`compute` in [[61-ports]]), und `read_port` ([[PORT-04]]) liest die letzte in der Folge von [[ISLAND-08]]"
---
# PORT-12 Mehrmals an denselben Wert-Port

> Sendet ein Tick mehrmals an denselben Wert-Port, liest `:latest` den letzten Wert in der Folge des Sendens.

Aus F9, Antwort A ([[ADR-0056]]), als Satz N21; `:all` liest jeden, in dieser Folge ([[PORT-04]]). Die Folge des Sendens ist die der Wirkungen ([[EFFECT-14]]). Im Dokument stehen die beiden `send` als zwei Ausdrücke des Körpers ([[LET-05]]); hier bindet das erste `send` ein `_`, wie im Beispiel von [[ADR-0041]] zur Folge der Wirkungen.

`a` sendet in jedem Tick 1.0, dann 2.0; `main` liest 2.0:

```fuga clean value=0.0,2.0,2.0
(defisland a :tick 120 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send 2.0 -> p)))
(port a p)
```

Mit `:all` kommen beide an, in der Folge des Sendens. `fold` schreibt sie als Ziffern hintereinander; `b` rechnet mit 60 Hz, so liest jeder Tick von `main` genau einen Tick von `b`:

```fuga clean value=0.0,12.0,12.0
(defisland b :tick 60 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send 2.0 -> p)))
(fold 0.0 (port b p :read :all) (fn [s x] (+ (* s 10.0) x)))
```

Die dritte Zeile von F9: zwei `when`, beide wahr. `:latest` liest den zweiten Wert, 0.0; `:all` liest in jedem Tick von `a` 1.0, dann 0.0, und `main` bekommt in Tick 1 die von zwei Ticks:

```fuga clean value=5.0,0.0,0.0
(defisland a :tick 120 :out [(p Float :init 5.0)]
  (let [hoch true
        tief true]
    (when hoch (send 1.0 -> p))
    (when tief (send 0.0 -> p))))
(port a p)
```

```fuga clean value=0.0,1010.0,1010.0
(defisland a :tick 120 :out [(p Float :init 5.0)]
  (let [hoch true
        tief true]
    (when hoch (send 1.0 -> p))
    (when tief (send 0.0 -> p))))
(fold 0.0 (port a p :read :all) (fn [s x] (+ (* s 10.0) x)))
```

Ein `if` sendet nur einen der beiden Werte (die zweite Zeile von F9):

```fuga clean value=0.0,1.0,0.0
(defisland c :tick 60 :out [(p Float :init 0.0)]
  (let [k (+ (prev k -1) 1)]
    (if (< k 1) (send 1.0 -> p) (send 0.0 -> p))))
(port c p)
```

Ist der letzte Wert keine endliche Zahl, bleibt der davor gesendete stehen ([[PORT-53]]):

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send (/ 0.0 0.0) -> p)))
(port a p)
```
