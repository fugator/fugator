---
type: rule
id: PORT-06
title: "Startwert"
status: decided
source: "kern 7 Nr. 7"
decisions:
  - "[[ADR-0056]]"
implementation: "`start_value` in [[PORT-09]]; den Fehler meldet [[PORT-07]]"
---
# PORT-06 Startwert

> vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler.

Wortgleich aus kern 7 Nr. 7, wie [[ADR-0056]] es unter Z1 zitiert; E15 sagt dort noch `:start`, was N11 in `:init` geändert hat. Welcher Fehler es ist, sagt [[PORT-07]]: `E-PORT-02` beim Übersetzen. Steht an beiden ein `:init`, gilt das am Leser ([[PORT-09]]).

Startwert am Port:

```fuga clean value=-1,1,3
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n)
```

Startwert am Leser:

```fuga clean value=7,1,3
(defisland a :tick 120 :out [(n Int)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n :init 7)
```

Keiner:

```fuga finding=E-PORT-02@3
(defisland a :tick 120 :out [(n Int)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n)
```
