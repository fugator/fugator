---
type: rule
id: IFACE-39
title: "Derselbe Name in verschiedenen Arten"
status: proposed
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0150]]"
implementation: "`defop_and_method` in [[IFACE-13]], `type_names_of` in [[56-records]]"
---
# IFACE-39 Derselbe Name in verschiedenen Arten

> Haben Definitionen verschiedener Arten denselben Namen, steht `E-NAME-02` einmal an jeder, vor der schon eine steht.

Satz K16 ([[ADR-0150]]), zu Issue #456 (Punkte 4 und 5). Dass es ein Fehler ist, sagen [[REC-14]], [[IFACE-13]] und [[MOD-18]]; dieser Satz sagt, wo er steht. Es ist wie bei zwei `defop` ([[DEFOP-11]]): an der späteren, gleich, welche Art zuerst kommt.

```fuga finding=E-NAME-02@2
(definterface E [t] (z [(x t)] -> Int))
(defenum E (A) (B))
```

```fuga finding=E-NAME-02@2
(defenum E (A) (B))
(definterface E [t] (z [(x t)] -> Int))
```

```fuga finding=E-NAME-02@2
(definterface A [t] (z [(x t)] -> Int))
(defenum E (A) (B))
```

Eine dritte Definition bekommt ihn auch, und auch nur einmal, wenn vor ihr zwei verschiedene Arten stehen:

```fuga finding=E-NAME-02@2,E-NAME-02@3
(definterface P [t] (z [(x t)] -> Int))
(definterface Q [t] (z [(x t)] -> Int))
(defop z [(x Int)] -> Int x)
```

```fuga finding=E-NAME-02@2,E-NAME-02@3
(defop z [(x Int)] -> Int x)
(definterface P [t] (z [(x t)] -> Int))
(defop z [(x Int)] -> Int x)
```

Heißt jede anders, ist nichts zu melden:

```fuga clean value=1
(definterface P [t] (z [(x t)] -> Int))
(defenum E (A) (B))
(defop f [] -> Int 1)
(f)
```
