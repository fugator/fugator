---
type: rule
id: ISLAND-14
title: "Ein falscher Kopf"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
---
# ISLAND-14 Ein falscher Kopf

> Ein anderes Schlüsselwort, ein Schlüsselwort zum zweiten Mal und ein fehlendes `:tick` meldet der Prüfer mit `E-FORM-03`.

Aus F1 ([[ADR-0056]]), Satz N7. Der Code ist der aus [[FORM-01]]: "Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler." Was die Schreibweise ist, sagen [[ISLAND-09]] bis [[ISLAND-13]] und [[PORT-01]].

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :farbe 3 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :out [(n Int :init 0)] (send 1 -> n))
```
