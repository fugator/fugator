---
type: rule
id: PURE-55
title: "Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "noch keine: Das Modell kennt Funktionen als Argument nicht (Kasten `function-values` in [[50-fn]]) und keine Typparameter (Kasten `options` in [[52-defop]])"
---
# PURE-55 Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten

> Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten; die Liste der abgeleiteten Eigenschaften steht in 9.4.

Der letzte Satz von `kern.md` 3 Nr. 8. Z15 von [[ADR-0042]] wiederholt seinen ersten Teil und sagt, was daraus folgt ([[PURE-15]]). `kern.md` 9.4 führt die abgeleiteten Eigenschaften auf, darunter hat Zustand, sendet, liest und kann scheitern.

`wende` ruft seinen Funktionsparameter auf. Was die übergebene Funktion hat, sendet oder liest, bekommt `wende` nicht: Er bleibt ohne Zustand, und ein `fn` darf ihn aufrufen. Hier ergibt das 3. Das Modell kennt eine Funktion als Argument nicht (Kasten `function-values` in [[50-fn]]):

```fuga clean open=function-values
(defop wende [(g (Fn [Int] Int)) (x Int)] -> Int (g x))
(let [h (fn [] (wende (fn [y] (+ y 1)) 2))]
  (h))
```

Hat die übergebene Funktion selbst eigenen Zustand, ist sie E-REIN-01 ([[FN-02]]); `wende` bekommt davon trotzdem keinen Zustand.
