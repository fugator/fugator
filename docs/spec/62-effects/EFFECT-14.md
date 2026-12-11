---
type: rule
id: EFFECT-14
title: "Die Folge der Wirkungen eines Ticks"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung (Kasten `library` in [[20-expressions]]), und ein Beispiel hält ihre Folge noch nicht fest (Kasten `effect-sequence` in [[62-effects]])"
---
# EFFECT-14 Die Folge der Wirkungen eines Ticks

> Die Wirkungen eines Ticks folgen ihrer Stelle im Text des umgeschriebenen Programms, gleich in welcher Reihenfolge gerechnet wird.

Aus P5 ([[ADR-0041]]), als Satz N10. K4 sagt von den Wirkungen eines Körpers: "sie geschehen in Textreihenfolge" ([[ADR-0003]]); die Einzelheiten gab kern 2 Nr. 12 an NG. Gemeint ist der Text nach den Umschreibungen (kern 1.2, K2), in dem `when` und `do` als die Formen stehen, für die sie stehen. Die Bindungen eines `let` kommen vor seinem Körper, jede an ihrer Stelle, und die Bedingung einer Form vor ihrem Zweig. In welcher Reihenfolge gerechnet wird, ändert an der Folge nichts: Die Wirkungen sind Daten, die der Tick zurückgibt (N1).

Nach dem Satz sendet der Tick erst 1, dann 2 an `p` und dann die Warnung an `system`: die Bindung an `_` vor dem Körper ([[EFFECT-08]]), im Körper der Reihe nach. Das Modell hält heute an `emit` im Körper des `defop` an (Kasten `library`) und an `_` an der Stelle eines Namens ([[NR-30]]). Was im `let` steht, liest es dann nicht, auch den Aufruf von `warne` nicht; darum hält es zudem mit dem Grund an, niemand rufe `warne` auf (Kasten `signatures`), was für dieses Programm nicht stimmt:

```fuga clean open=library
(defop warne [(text String)] -> Unit
  (emit (Warn text)))
(let [_ (send 1 -> p)]
  (send 2 -> p)
  (warne "x"))
```
