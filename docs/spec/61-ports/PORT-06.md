---
type: rule
id: PORT-06
title: "Startwert"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0080]]"
implementation: "`start_value` in [[PORT-09]]; den Fehler meldet [[PORT-07]]"
---
# PORT-06 Startwert

> Liest ein Programm einen Wert-Port vor seiner ersten Nachricht, gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler.“, mit der Quelle kern 7 Nr. 7. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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
