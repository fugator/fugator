---
type: rule
id: FALLBACK-07
title: "Von einem Schritt zum nächsten"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "noch keine: Das Blenden ist Sache des Hosts; das Modell sagt nur, welcher Schritt gilt ([[FALLBACK-03]])"
---
# FALLBACK-07 Von einem Schritt zum nächsten

> Von einem Schritt zum nächsten blendet ein `Output` eine halbe Sekunde; ein Eintrag springt.

Satz S14g zu P14 ([[ADR-0125]]); „Übergänge blenden (Vorgabe eine halbe Sekunde)“, sagt `ne-abschluss.md` 6.3 Punkt 3. Punkt 2 sagt von `:installation`, die Wand blende „dann langsam nach Schwarz“, nennt die Vorgabe dort aber eine Kette, und für deren Übergänge gilt dieselbe halbe Sekunde. Dass ein Eintrag springt, ist eine Ausnahme von Punkt 3: Eine Lampe, die beim Ausfall langsam ihren sicheren Wert annimmt, ist so lange nicht sicher.

```fuga clean value=1
(Venue Foyer (Output wand :display 1 :fallback [:last-frame 2.0 (still "pause.png") 30.0 :black]))
1
```

Von Hand: Das letzte Bild kommt bei 0 s. Bei 2 s beginnt `pause.png` einzublenden und steht bei 2,5 s ganz da; bei 32 s beginnt das Schwarz und ist bei 32,5 s erreicht. Eine Lampe mit `[:hold 2.0 (value 0.0)]` steht bei 2 s auf 0.
