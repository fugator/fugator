---
type: rule
id: FADE-47
title: "Doppelte Schlüssel"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`ranked` aus [[EACH-28]] in `eval_retain` in [[FADE-43]]; die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])"
---
# FADE-47 Doppelte Schlüssel

> Doppelte Schlüssel zählen in `retain` wie bei `for-each`: jedes Element nach seinem Rang unter den Gleichen, dazu eine Warnung zur Laufzeit.

Aus P13 ([[ADR-0070]]), nach [[EACH-27]] und [[EACH-28]]. Zwei Elemente mit dem Schlüssel 1 sind zwei Einträge; fehlt im dritten Tick das zweite, bleibt es mit seinem Rang:

```fuga clean value=[1|1],[1|1],[1|0]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 1] [1])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    (if r.alive 1 0)))
```

Die Warnung zur Laufzeit zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]), wie bei [[EACH-27]].
