---
type: rule
id: PREV-14
title: "An welchem `prev` der Hinweis steht"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "in [[PREV-04]]"
---
# PREV-14 An welchem `prev` der Hinweis steht

> `W-HINWEIS-02` steht an jedem `prev`, dessen Startwert anders geschrieben ist als der des ersten `prev` auf denselben Namen im Text.

Satz S2g zu P2 ([[ADR-0109]]). [[PREV-04]] sagt „einen Hinweis“ und lässt offen, an welchem Leser. Er steht am zweiten und am dritten `prev`:

```fuga finding=W-HINWEIS-02@1,W-HINWEIS-02@1 value=3,3
(let [x 1] (+ (prev x 0) (+ (prev x 1) (prev x 2))))
```

Verglichen wird mit dem ersten, nicht mit dem davor:

```fuga finding=W-HINWEIS-02@2 value=1
(let [x 1] (+ (prev x 0)
              (+ (prev x 1)
                 (prev x 0))))
```

Leerraum und Kommentare zählen beim Vergleich nicht:

```fuga clean value=0
(let [x 1] (+ (prev x (+ 0 0)) (prev x (+   0 ; null
                                          0))))
```
