---
type: rule
id: ENTER-05
title: "Nicht in Delegates und Texel-Operatoren"
status: proposed
source: "kern 4.4 Nr. 5 (E7)"
implementation: "für einen `fn` in [[FN-02]], mit E-REIN-01 ([[ADR-0032]]); für einen Texel-Operator lifted_state in [[GPU-31]], mit E-LIFT-02 ([[ADR-0058]])"
---
# ENTER-05 Nicht in Delegates und Texel-Operatoren

> In einem eigenen Zweig eines Delegates oder Texel-Operators ist `(entered?)` nicht erlaubt.

Ein Delegate definiert keinen Zustand (kern 3 Nr. 4), und ein Texel-Operator muss beim Lifting rein sein (kern 9.1). Ein eigener Zweig mit `(entered?)` zählt zu dem, worin eine Zelle entsteht (kern 3 Nr. 1), und kern 9.1 verlangt für ihn in beiden Fällen "rein". Steht `(entered?)` dagegen außerhalb jedes eigenen Zweigs, liest es den Kontext, an dem der Delegate steht ([[ENTER-02]]), und ist erlaubt. Im Startwert eines `prev` ist ein eigener Zweig mit `(entered?)` ebenso nicht erlaubt ([[ENTER-09]]).

Für einen `fn` meldet der Prüfer den Befund mit E-REIN-01, wie jeden anderen eigenen Zustand ([[FN-02]], [[ADR-0032]]). Das erste Programm verstößt gegen den Satz. Das zweite liest nur den Kontext, an dem der Delegate steht, hier die oberste Ebene, und ist erlaubt:

```fuga finding=E-REIN-01@1
(let [f (fn [] (if true (entered?) false))]
  (f))
```

```fuga clean value=true,false,false
(let [f (fn [] (entered?))]
  (f))
```

Ein Operator über `Float`, mit einem Raster aufgerufen, wird geliftet und ist dabei ein Texel-Operator (kern 6.2 Nr. 3). Mit dem Bit eines eigenen Zweigs hat `abdunkeln` Zustand, und geliftet ist das `E-LIFT-02` am Aufruf (Z11 in [[ADR-0058]], [[GPU-31]]):

```fuga finding=E-LIFT-02@3 size=2x1
(defop abdunkeln [(c Float)] -> Float
  (if (< c 0.5) (if (entered?) 0.0 c) c))
(abdunkeln (generate (rel 1.0) (fn [p] 0.25)))
```
