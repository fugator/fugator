---
type: rule
id: PURE-37
title: "Lesen macht nicht unrein"
status: proposed
source: "kern 3 Nr. 1 (Nachtrag vom 03.12.2026, NF Schritt 2)"
implementation: "kein eigener Code: Was ein Operator liest, ist keine Zelle ([[DEFOP-19]]), und wo Reinheit verlangt ist, fragt der Prüfer nur nach Zustand ([[PURE-10]])"
---
# PURE-37 Lesen macht nicht unrein

> Lesen macht einen Operator nicht unrein (K9).

Aus dem Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 1 (NF Schritt 2, `nf-abschluss.md` Abschnitt 4). Was ein Operator lesen darf, zählt [[PURE-49]] auf; Lesen ist kein Zustand und keine Wirkung ([[PURE-52]]).

`frisch` liest `(entered?)` an seiner Aufrufstelle ([[DEFOP-17]]) und ist rein: `p` darf ihn unter `:pure` aufrufen, und das ergibt true, false, false, false:

```fuga clean value=true,false,false,false
(defop frisch [] -> Bool (entered?))
(defop p [] -> Bool :pure (frisch))
(p)
```

Ebenso im Startwert eines `prev`, wo kein Zustand sein darf ([[PREV-09]]):

```fuga clean value=true,true,true
(defop frisch [] -> Bool (entered?))
(let [a (prev a (frisch))]
  a)
```
