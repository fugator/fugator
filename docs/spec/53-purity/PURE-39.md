---
type: rule
id: PURE-39
title: "Rein und umgebungsfrei leitet der Compiler ab"
status: decided
implementation: "[[DEFOP-19]] leitet ab, ob ein Operator Zustand hat, [[DEFOP-17]], was er an seiner Aufrufstelle liest; Wirkungen meldet das Modell noch nicht als unrein (Kasten `effect-purity` in [[62-effects]])"
decisions:
  - "[[ADR-0080]]"
---
# PURE-39 Rein und umgebungsfrei leitet der Compiler ab

> Ob ein Operator rein und ob er umgebungsfrei ist, leitet der Compiler ab.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Beides leitet der Compiler ab.“, mit der Quelle kern 3 Nr. 1 (Nachtrag vom 03.12.2026, NF Schritt 2). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der letzte Satz von `kern.md` 3 Nr. 1; „beides“ ist rein und umgebungsfrei ([[PURE-05]], [[PURE-38]]). Am `defop` muss dafür nichts stehen: `:pure` ist eine freiwillige Zusage ([[PURE-40]]), und für umgebungsfrei gibt es keine ([[PURE-42]]).

`doppelt` sagt nichts zu und ist rein; ein `fn` darf ihn aufrufen:

```fuga clean value=6
(defop doppelt [(x Int)] -> Int (* x 2))
(let [f (fn [y] (doppelt y))]
  (f 3))
```

`weiter` hat keine eigene Zelle, ruft aber `zaehler` auf. Der Prüfer leitet durch den Aufruf ab, dass `weiter` Zustand hat, und ein `fn`, der `weiter` aufruft, ist E-REIN-01 am Aufruf `(weiter)` in Zeile 3 ([[FN-13]]):

```fuga finding=E-REIN-01@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop weiter [] -> Int (zaehler))
(let [f (fn [] (weiter))]
  (f))
```
