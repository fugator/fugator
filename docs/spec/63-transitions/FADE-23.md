---
type: rule
id: FADE-23
title: "Was `:inactive` nimmt"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: E-FORM-03
implementation: "`xfade_parts` und `resets` in [[63-transitions]]; den Befund gibt [[FORM-01]]"
---
# FADE-23 Was `:inactive` nimmt

> `:inactive` nimmt `:freeze` oder `:reset`, ohne die Angabe gilt `:freeze`, und jeder andere Wert ist `E-FORM-03`.

Aus P7 ([[ADR-0070]]), nach kern 1.2 und W9 Regel 3 ([[FADE-24]]). Ohne die Angabe und mit `:inactive :freeze` ist es dasselbe:

```fuga clean value=1.0,2.0,0.0,0.0,3.0,4.0
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s :inactive :freeze ((A) (zaehler)) ((B) 0.0)))
```

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :inactive :weg ((Hell) 1.0) ((Dunkel) 0.25))
```

Ebenso ein Aufruf oder ein Vektor, auch einer, der `:freeze` enthält:

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :inactive (weg) ((Hell) 1.0) ((Dunkel) 0.25))
```

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :inactive [:freeze] ((Hell) 1.0) ((Dunkel) 0.25))
```
