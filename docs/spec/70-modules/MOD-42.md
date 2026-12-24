---
type: rule
id: MOD-42
title: "module und use nur auf oberster Ebene"
status: decided
diagnostic: E-FORM-04
decisions:
  - "[[ADR-0073]]"
---
# MOD-42 module und use nur auf oberster Ebene

> `module` und `use` stehen nur auf oberster Ebene; sonst meldet der Prüfer `E-FORM-04`.

N47 zu P4 ([[ADR-0073]]).

```fuga finding=E-FORM-04@1
(let [a (use fx)] a)
```

```fuga finding=E-FORM-04@2
(defop f [] -> Int
  (module zwei))
1
```

Dort gilt die Form wie ein Loch ([[FIND-12]]), und ob `:key` hier etwas ändert ([[COLL-56]]), zeigt erst die Reparatur:

```fuga finding=E-FORM-04@1
(for-each [x (use fx) :key 1] 1)
```

## Modell

Auf oberster Ebene meldet `use` nichts:

```fuga clean value=5.0
(module haupt)
(use fx)
(let [a (glow 1.0)] a)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```python
@rule('MOD-42')
def module_elsewhere(facts):
    for node in facts.notes.get('nested-modules', []):
        yield Finding('E-FORM-04', node.line, 'module und use stehen nur auf oberster Ebene')
```
