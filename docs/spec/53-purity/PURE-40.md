---
type: rule
id: PURE-40
title: ":pure und :gpu sind freiwillige, geprüfte Zusagen"
status: proposed
source: "kern 3 Nr. 2"
implementation: "[[PURE-19]] prüft `:pure` am Körper; `:gpu` kennt das Modell nicht (Kasten `options` in [[52-defop]])"
---
# PURE-40 `:pure` und `:gpu` sind freiwillige, geprüfte Zusagen

> `:pure` und `:gpu` am `defop` sind freiwillige, geprüfte Zusagen; verletzt der Körper sie, steht der Fehler an der Definition (W3, W7).

Der erste Satz von `kern.md` 3 Nr. 2. Freiwillig: Ob ein Operator rein ist, leitet der Compiler ab, ob er es zusagt oder nicht ([[PURE-39]]), und die Zusage ändert seinen Wert nicht. Geprüft: Verletzt der Körper sie, ist das ein Fehler, für `:pure` E-REIN-06 im Körper ([[PURE-19]], [[PURE-20]]).

Mit und ohne Zusage ergibt `doppelt` dasselbe:

```fuga clean value=6
(defop doppelt [(x Int)] -> Int (* x 2))
(doppelt 3)
```

```fuga clean value=6
(defop doppelt [(x Int)] -> Int :pure (* x 2))
(doppelt 3)
```

Mit einer Zelle im Körper ist die Zusage verletzt, und der Fehler steht an der Definition, in Zeile 2, nicht am Aufruf in Zeile 3:

```fuga finding=E-REIN-06@2
(defop zaehler [] -> Int :pure
  (let [n (+ (prev n 0) 1)] n))
(zaehler)
```

`:gpu` kennt das Modell nicht (Kasten `options` in [[52-defop]]):

```fuga clean open=options
(defop doppelt [(x Int)] -> Int :gpu (* x 2))
(doppelt 3)
```
