---
type: rule
id: FADE-28
title: "Speicher einer Region mit Reset"
status: decided
source: "E3"
decisions:
  - "[[ADR-0070]]"
implementation: "Das Modell gibt keinen Speicher frei und hält ihn auch nicht für etwas anderes; die Werte hängen nicht daran ([[FADE-25]])"
---
# FADE-28 Speicher einer Region mit Reset

> Eine Region mit Reset beim Eintritt darf nach dem Verlassen ihren Speicher freigeben.

Aus E3 ([[ADR-0070]], Z1.16). Unter `:inactive :reset` beginnt der Zustand eines Zweigs bei jedem Eintritt neu ([[FADE-25]]); ob er dazwischen frei war, ändert keinen Wert:

```fuga clean value=1.0,2.0,0.0,0.0,1.0,2.0
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s :inactive :reset ((A) (zaehler)) ((B) 0.0)))
```
