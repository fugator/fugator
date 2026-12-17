---
type: rule
id: PURE-36
title: "Rein ist ein Operator ohne Zustand und ohne send"
status: dropped
source: "kern 3 Nr. 1"
implementation: "kein eigener Code: Ob ein Operator Zustand hat, leitet [[DEFOP-19]] ab; Wirkungen meldet das Modell noch nicht als unrein (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-36 Rein ist ein Operator ohne Zustand und ohne `send`

> Rein ist er ohne Zustand und ohne `send` (W3, E2).

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[PURE-05]] sagt dasselbe genauer, mit „Wirkung“ statt „`send`“ (kern 9.4). Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der dritte Satz von `kern.md` 3 Nr. 1; „er“ ist ein Operator. [[PURE-05]] sagt dasselbe mit dem Wort aus [[ADR-0042]], ohne Zustand und ohne Wirkung, denn `kern.md` 9.4 rechnet zu „sendet“ `send` und die anderen Wirkungen. Wo Reinheit verlangt ist, fragt der Prüfer danach, unter `:pure` etwa ([[PURE-19]]).

`doppelt` hat keinen Zustand und sendet nicht; `p` darf ihn unter `:pure` aufrufen:

```fuga clean value=6
(defop doppelt [(x Int)] -> Int (* x 2))
(defop p [(x Int)] -> Int :pure (doppelt x))
(p 3)
```

`zaehler` hat Zustand und ist nicht rein; unter `:pure` ist sein Aufruf E-REIN-06 in Zeile 2:

```fuga finding=E-REIN-06@2
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop p [] -> Int :pure (zaehler))
(p)
```

`melde` sendet und ist nicht rein; der Satz verlangt auch hier E-REIN-06 in Zeile 2. Eine Wirkung meldet das Modell noch nicht als unrein. Über den Aufruf hält es an ihrem Ziel an, hier an `show`, das ein Operator ansprechen darf ([[EFFECT-07]]) und von dem das Modell nicht kennt, was es annimmt (Kasten `builtin-targets` in [[62-effects]]):

```fuga open=builtin-targets
(defop melde [(x Int)] -> Int (do (send x -> show) x))
(defop p [(x Int)] -> Int :pure (melde x))
(p 3)
```
