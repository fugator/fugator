---
type: rule
id: FAIL-42
title: "In welchem Modul die Namen liegen"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-42 In welchem Modul die Namen liegen

> `raise`, `oks`, `and-then`, `first!`, `last!` und `get!` liegen in `core`; `Result`, `Ok`, `Err`, `Error`, `catch` und `try` sind eingebaut und liegen in keinem Modul.

Satz S15e aus dem Bau ([[ADR-0125]]), wie bei den anderen Namen der Bibliothek ([[LIB-02]]) und bei `Option`, `Some` und `None`, die eingebaut sind:

```fuga clean value="leer"
(use core :as c)
(match (catch (if (< 1 2) (c/raise "leer") 1))
  ((Ok _) "voll")
  ((Err f) f.text))
```

```fuga clean value=7
(use core :as c)
(+ (c/or-else (c/and-then (Some 3) (fn [x] (Some (* x 2)))) 0)
   (count (c/oks [(catch (c/first! [5]))])))
```

```fuga clean value=5
(use core :as c)
(+ (c/last! [1 2]) (c/get! {"a" 3} "a"))
```

Mit einem Vorsatz sind die eingebauten Namen `E-NAME-07` ([[MOD-23]]):

```fuga finding=E-NAME-07@2,E-NAME-07@3,E-NAME-07@4,E-NAME-07@5,E-NAME-07@6
(use core :as c)
(let [a (c/Ok 1)
      b (c/Err "x")
      d (c/Error :text "x" :unfinished false)
      e (c/catch 1)
      f (c/try 1 :else 2)]
  1)
```

```fuga finding=E-NAME-07@2,E-TYP-03@2
(use core :as c)
(defop f [(x (c/Result Int))] -> Int 1)
(f (Ok 1))
```

## Modell

```python
FAILURE_NAMES = ['raise', 'oks', 'and-then', 'first!', 'last!', 'get!']
LIBRARY_MODULES['core'].update(FAILURE_NAMES)
LIBRARY_NAMES.extend(FAILURE_NAMES)
IN_NO_MODULE.extend([RESULT, 'Ok', 'Err', 'catch', 'try'])
```
