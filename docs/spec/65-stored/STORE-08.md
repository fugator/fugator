---
type: rule
id: STORE-08
title: "Kein Funktionstyp im Stored"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-FUNKTION-02"
implementation: "`declare_stored` ([[STORE-14]]) meldet einen Funktionstyp hinter `:type` mit `E-FUNKTION-02`, und die Regel aus [[FN-27]] gibt den Befund weiter"
---
# STORE-08 Kein Funktionstyp im Stored

> Ein Funktionstyp hinter `:type` eines `Stored` ist `E-FUNKTION-02`.

Aus NF Schritt 1, Vorgabe aus ND: Eine Funktion steht nicht in `Stored` ([[ADR-0074]], Satz N8). Der Code ist der aus [[FN-27]] für eine Funktion in einer Zelle:

```fuga finding=E-FUNKTION-02@1
(Stored regel :type (Fn [Int] Int) :else (fn [x] x))
0
```

```fuga clean value=0
(Stored regel :type Int :else 0)
(stored regel)
```
