---
type: rule
id: PURE-22
title: "Eine Methode ist umgebungsfrei"
status: proposed
decisions:
  - "[[ADR-0042]]"
diagnostic: E-FREI-01
implementation: "`not_free_of_environment` in [[59-interfaces]]: an jedem `prev`, `every-when` und `(entered?)` in der Methode und an jedem Aufruf dort, der zu einer Zelle, zum Gelesenen oder zum Bit eines Elements führt; an einer Wirkung hält das Modell an (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-22 Eine Methode ist umgebungsfrei

> Eine Methode ist umgebungsfrei: Liest sie etwas, auch über einen Aufruf, oder hat sie Zustand oder eine Wirkung, steht der Fehler in der Instanz und nennt den Weg.

Der erste Satz von Z11 ([[ADR-0042]]). `kern.md` 3 Nr. 3: „Methoden von Interfaces sind immer rein“, mit dem Nachtrag vom 03.12.2026: „Sie sind umgebungsfrei.“ Der Code ist E-FREI-01 ([[PURE-21]]); wo genau in der Instanz er steht, sagt [[PURE-24]]. Gebaut wird das mit den Interfaces des Pakets „Werte und Typen“, wie Z11 weiter sagt; das Modell rechnet es in [[59-interfaces]].

F28 aus der Probe ohne seine Kopfzeilen, mit der Deklaration des Controls, ohne die es `E-PORT-03` wäre ([[PORT-18]]): Die Methode liest ein Control, und der Satz verlangt E-FREI-01 in Zeile 6, in der Instanz. Das Modell hält an `fill` an (Kasten `library` in [[20-expressions]]) und an `output` (Kasten `outputs` in [[62-effects]]), und `Lerp` ist ein Interface der Bibliothek ([[REC-14]]):

```fuga open=library
(Control traegheit :default 0.5)
(definterface Lerp [t]
  (lerp [(a t) (b t) (w Float)] -> t))

(instance Lerp Float
  (lerp [a b w] (+ a (* (- b a) (* w (control traegheit))))))

(let [x (lerp 0.0 1.0 0.5)]
  (output main (fill (rel 1.0) x)))
```

Über einen Aufruf: Die Methode ruft `frisch` aus [[DEFOP-17]] auf, das `(entered?)` liest. Der Satz verlangt E-FREI-01 am Aufruf `(frisch)` in Zeile 5, und der Satz der Meldung nennt `frisch` und `(entered?)`:

```fuga finding=E-FREI-01@5
(defop frisch [] -> Bool (entered?))
(definterface Pruef [t]
  (pruef [(x t)] -> Bool))
(instance Pruef Int
  (pruef [x] (frisch)))
(pruef 1)
```

Ohne den Aufruf liest die Methode nichts und ist umgebungsfrei; `(pruef 1)` ergibt true:

```fuga clean value=true
(definterface Pruef [t]
  (pruef [(x t)] -> Bool))
(instance Pruef Int
  (pruef [x] (< 0 x)))
(pruef 1)
```
