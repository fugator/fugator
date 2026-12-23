---
type: rule
id: FALLBACK-08
title: "Wenn wieder ein Bild kommt"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "noch keine: Das Blenden ist Sache des Hosts; das Modell sagt nur, welcher Schritt gilt ([[FALLBACK-03]])"
---
# FALLBACK-08 Wenn wieder ein Bild kommt

> Kommt wieder ein Bild, blendet der `Output` zurück, so lange, wie er ohne Bild war, höchstens eine halbe Sekunde.

Satz S14h zu P14 ([[ADR-0125]]); „Kommt wieder ein Bild, blendet der Ausgang zurück (W9), kein harter Schnitt“, sagt `ne-abschluss.md` 6.3 Punkt 4. Eine feste halbe Sekunde legte nach jedem Fehler von einem Tick das alte Bild über das laufende. So lange, wie das Bild fehlte, ist nach einem Tick nicht zu sehen und nach einem langen Ausfall weich.

```fuga finding=W-HINWEIS-30@2 effects=1x1[1.0]->main,1x1[1.0]->main,-,1x1[1.0]->main size=1x1
(let [n (+ (prev n 0) 1)]
  (output main (generate (rel (if (= n 3) (raise "kaputt") 1.0)) (fn [p] 1.0))))
```

Von Hand: Hier fehlt das Bild von Tick 2, also für 1/60 s, und so kurz blendet der Ausgang danach zurück. Fehlt es zehn Sekunden, dauert es eine halbe.
