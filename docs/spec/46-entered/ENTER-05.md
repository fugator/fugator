---
type: rule
id: ENTER-05
title: "Nicht in Delegates und Texel-Operatoren"
status: proposed
source: "kern 4.4 Nr. 5 (E7)"
implementation: "noch keine: Welchen Code der Befund hat, fragt [[NR-32]]. Bis dahin hält das Modell an, wo ein `fn` `(entered?)` enthält (`entered_in_body` in [[50-fn]]), und es kennt keine Texel-Operatoren (Kasten `texel-entry` in [[46-entered]])"
---
# ENTER-05 Nicht in Delegates und Texel-Operatoren

> In einem eigenen Zweig eines Delegates oder Texel-Operators ist `(entered?)` nicht erlaubt.

Ein Delegate definiert keinen Zustand (kern 3 Nr. 4), und ein Texel-Operator muss beim Lifting rein sein (kern 9.1). Ein eigener Zweig mit `(entered?)` zählt zu dem, worin eine Zelle entsteht (kern 3 Nr. 1), und kern 9.1 verlangt für ihn in beiden Fällen "rein". Steht `(entered?)` dagegen außerhalb jedes eigenen Zweigs, liest es den Kontext, an dem der Delegate steht ([[ENTER-02]]), und ist erlaubt. Im Startwert eines `prev` ist ein eigener Zweig mit `(entered?)` ebenso nicht erlaubt ([[ENTER-09]]).

Welchen Code der Befund dafür hat, fragt [[NR-32]]. Das erste Programm verstößt gegen den Satz, und das Modell hält bei dieser Frage an. Das zweite liest nur den Kontext, an dem der Delegate steht, und ist erlaubt; das Modell hält trotzdem an, denn den Hinweis zu einer Funktion, die in einem anderen Kontext aufgerufen wird, als sie steht, gibt das Modell nicht (Kasten `context` in [[50-fn]]):

```fuga clean open=NR-32
(let [f (fn [] (if true (entered?) false))]
  (f))
```

```fuga clean open=context
(let [f (fn [] (entered?))]
  (f))
```

Ein Operator über `Float`, mit einem Raster aufgerufen, wird geliftet und ist dabei ein Texel-Operator (kern 6.2 Nr. 3). Auch das kennt das Modell nicht:

```fuga clean open=library
(defop abdunkeln [(c Float)] -> Float
  (if (< c 0.5) (if (entered?) 0.0 c) c))
(abdunkeln (generate (rel 1.0) (fn [p] 0.25)))
```
