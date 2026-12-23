---
type: rule
id: NATIVE-04
title: "Ein Aufruf bricht ab"
status: decided
source: "kern 4.1 Nr. 9"
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-04 Ein Aufruf bricht ab

> Bricht ein Aufruf ab, ist undurchsichtiger Zustand, der in place geändert wird, unbrauchbar; die Instanz wird nicht mit `zurücksetzen` weiterbenutzt, sondern freigegeben und neu angelegt.

Aus dem zweiten Nachtrag zu `kern.md` 4.1 Nr. 9, wörtlich ([[ADR-0131]], Satz N4). Ein abgebrochener Aufruf kann mitten im Schreiben aufgehört haben; was dann im Speicher steht, weiß niemand, auch `zurücksetzen` nicht. Gibt es einen Snapshot, beginnt die neue Instanz beim ersten Versuch mit dem letzten von vor dem Abbruch; bricht auch die ab, beginnt die nächste frisch (`ne-abschluss.md` 6.4 Nr. 4 und L5). Was der Ausdruck in dem Tick gibt, in dem sein Aufruf abbricht, gehört zu den Fehlern (Kasten `failure` in [[20-expressions]]).

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
```
