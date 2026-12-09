---
type: rule
id: ENTER-05
title: "Nicht in Delegates und Texel-Operatoren"
status: proposed
source: "kern 4.4 Nr. 5 (E7)"
implementation: "noch keine: Das Modell kennt weder `fn` noch Texel-Operatoren, und ein Programm mit ihnen hält bei `library` an (Kästen `delegate-entry` und `texel-entry` in [[46-entered]])"
---
# ENTER-05 Nicht in Delegates und Texel-Operatoren

> In einem eigenen Zweig eines Delegates oder Texel-Operators ist `(entered?)` nicht erlaubt.

Ein Delegate definiert keinen Zustand (kern 3 Nr. 4), und ein Texel-Operator muss beim Lifting rein sein (kern 9.1). Das Bit eines eigenen Zweigs wäre Zustand im Delegate oder im Operator ([[ENTER-04]]). Steht `(entered?)` dagegen außerhalb jedes eigenen Zweigs, liest es den Kontext, an dem der Delegate steht ([[ENTER-02]]), und ist erlaubt.

Eine Meldung nennt kern 9.1 dafür noch nicht ("fehlt"); die Probe `F50-entered-im-delegate.fuga` erwartet E-REIN-04. Das Modell kennt `fn` nicht, und beide Programme sind nicht bestimmt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(let [f (fn [] (if true (entered?) false))]
  (f))
```

```fuga clean open=library
(let [f (fn [] (entered?))]
  (f))
```
