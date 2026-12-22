---
type: rule
id: ANIM-25
title: "Module"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-25 Module

> Von den Namen dieses Pakets liegen `Anim`, `anim`, `anim-at` und `fit-anim` in `time` und alle anderen in `core`.

Satz N20 ([[ADR-0105]], P1), wie [[LIB-02]]: bei `Duration`, was mit der Zeit rechnet; `cross`, `Quat`, `turn`, `Pose`, `pose`, `place`, `compose`, `invert`, `Hit` und `project` ([[79-poses]]) in `core`. Ohne Vorsatz sieht jedes Modul sie ohnehin ([[MOD-05]]); mit dem Vorsatz eines anderen Moduls ist es `E-NAME-07` ([[MOD-23]]):

```fuga finding=E-NAME-07@3
(defrecord Wuchs (t Duration) (scale Float))
(use core :as c)
(c/anim (list Wuchs))
```

```fuga clean value=anim[]
(defrecord Wuchs (t Duration) (scale Float))
(use time :as t)
(t/anim (list Wuchs))
```

```fuga clean value=1.0
(use core :as c)
(let [z (c/cross (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.0))] z.z)
```

## Modell

```python
LIBRARY_MODULES['time'].update({'Anim', 'anim', 'anim-at', 'fit-anim'})
LIBRARY_MODULES['core'].update({'cross', 'Quat', 'turn', 'Pose', 'pose', 'place', 'compose', 'invert', 'Hit', 'project'})
LIBRARY_NAMES.extend(sorted(set().union(*LIBRARY_MODULES.values()) - set(LIBRARY_NAMES)))    # what the library holds is given (MOD-05)
```
