---
type: rule
id: MOD-24
title: "Einen Namen mit Vorsatz bindet nichts"
status: decided
diagnostic: E-NAME-04
decisions:
  - "[[ADR-0073]]"
---
# MOD-24 Einen Namen mit Vorsatz bindet nichts

> Einen Namen mit Vorsatz bindet kein `let`, kein Parameter und keine Definition; sonst meldet der Prüfer `E-NAME-04`.

N24 zu F6, Karte 6 ([[ADR-0073]]).

Heute ist `l/glow` ein gewöhnlicher Name, und das Programm ergibt 1.5; nach dem Satz nicht mehr:

```fuga finding=E-NAME-04@1
(let [l/glow 1.5] l/glow)
```

Ein Parameter:

```fuga finding=E-NAME-04@1
(defop f [(a/b Float)] -> Float a/b)
(f 1.0)
```

Ein `defop`:

```fuga finding=E-NAME-04@1
(defop a/f [] -> Float 1.0)
(a/f)
```

Auch einer, der nicht auf oberster Ebene steht, und auch wo etwas anderes ohne Vorsatz so heißt:

```fuga finding=E-NAME-04@2
(Trigger P)
(let [y/P 1] 1)
```

```fuga finding=E-FORM-04@2,E-NAME-04@2
(use fx :as x)
(let [z 1] (defop y/f [] -> Int 1))
;; ---
(module fx)
(Control f :default 1)
```

In einer Form, in der der Prüfer nichts prüft ([[FIND-10]]), steht der Befund nicht:

```fuga finding=E-FORM-03@1
(let (count (defop a/f [] -> Float 1.0)) 1)
(not (a/f))
```

## Modell

Ein Name ohne Vorsatz lässt sich binden:

```fuga clean value=1.5
(let [glow 1.5] glow)
```

```python
@rule('MOD-24')
def prefix_bound(facts):
    for b in facts.bindings:
        if is_prefixed(b.name) and not unchecked(node_at(facts, b.place), facts, False):
            yield Finding('E-NAME-04', b.line, 'einen Namen mit Vorsatz bindet nichts')
```
