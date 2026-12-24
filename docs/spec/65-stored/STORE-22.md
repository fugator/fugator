---
type: rule
id: STORE-22
title: ":resume true"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 4.2 Nr. 4"
---
# STORE-22 :resume true

> `:resume true` an der Island: Start aus Snapshot und Journal; CPU-Zustand zugesichert, GPU-Zustand auf Wunsch; ein Snapshot schlägt `Stored`.

Aus kern 4.2 Nr. 4 ([[ADR-0074]], Satz N22). Für das Modell legt [[STORE-23]] den Satz aus: Die Island rechnet weiter, als hätte sie nicht angehalten; Snapshot und Journal sind, wie ein Host das erreicht. Den GPU-Zustand kennt das Modell in einer Island außer `main` nicht (Kasten `island-rasters` in [[67-rasters]]), und `main` hat kein `:resume` ([[65-stored]]); was „auf Wunsch“ heißt, gehört deshalb zum Kasten `gpu-state` in [[69-swap]]. Eine Ausnahme von „CPU-Zustand zugesichert“ ist die Instanz eines nativen Operators ohne `:snapshot`; sie beginnt neu ([[NATIVE-46]]), und `check` sagt es vorher ([[NATIVE-47]]).

Die Island aus Z4 mit `:resume true`: `heute` rechnet nach dem Neustart weiter, 4 und 5, obwohl `besucher` 2 hält; der Snapshot schlägt `Stored`. `(entered?)` ist nach dem Neustart nicht wieder wahr; `frisch` steht als 1 oder 0 in der Liste, wie in [[STORE-21]]:

```fuga clean value=[0|0],[1|1],[2|0],[0|0],[4|0],[5|0]
(Stored besucher :type Int :else 0)
(defisland logik :tick 60 :resume true
  :out [(zahl Int :init 0) (frisch Bool :init false)]
  (let [t     (+ (prev t 0) 1)
        heute (+ (prev heute (stored besucher)) 1)]
    (when (< t 3) (Save besucher heute))
    (send (entered?) -> frisch)
    (send heute -> zahl)))
[(port logik zahl) (if (port logik frisch) 1 0)]
;; === restart 3
```

## Modell

```python
def resumes(head):
    """Does the island take its run up again after a restart: with :resume true, or exact (STORE-24)?"""
    resume = head.get(':resume')
    return is_exact(head) or (resume is not None and resume.text == 'true')
```
