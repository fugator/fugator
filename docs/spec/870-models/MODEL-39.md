---
type: rule
id: MODEL-39
title: "Das Modul der neuen Namen"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-39 Das Modul der neuen Namen

> Die Namen `Model`, `model`, `Joint`, `Motion`, `Part` und `Corner` liegen in `media`.

Satz N39 ([[ADR-0200]]). Wie bei `Image` und `Video` ([[FILE-93]]) gehen sie auch ohne `use` ([[MOD-05]]):

```fuga clean value=0
(use media :as m)
(m/Model puppe :file "puppe.fbx")
(let [f (m/model puppe)] (count f.joints))
```

```fuga finding=E-NAME-07@2
(use files :as f)
(f/model puppe)
(Model puppe :file "puppe.fbx")
```

Ein Programm mit einem eigenen Record `Model` nennt die Quelle mit dem Vorsatz:

```fuga clean value=[0.0|1.5]
(use media :as m)
(defrecord Model (hoehe Float))
(m/Model puppe :file "puppe.fbx")
(let [f (m/model puppe) g (Model :hoehe 1.5)] [(float (count f.joints)) g.hoehe])
```

## Modell

```python
MODEL_NAMES = ['Model', 'model', 'Joint', 'Motion', 'Part', 'Corner']
LIBRARY_MODULES['media'].update(MODEL_NAMES)
LIBRARY_NAMES.extend(MODEL_NAMES)
```
