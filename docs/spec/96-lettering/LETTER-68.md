---
type: rule
id: LETTER-68
title: "Leerraum, den keine Schrift hat"
status: decided
decisions:
  - "[[ADR-0183]]"
implementation: "`picture_of` in [[LETTER-04]]"
---
# LETTER-68 Leerraum, den keine Schrift hat

> Hat keine der beiden Schriften ein Bild für einen Leerraum, steht dort kein Kästchen, sondern eine Lücke, so breit wie ein Leerzeichen.

Zu #1008, Punkt 2 ([[ADR-0183]]), die Ausnahme zu [[LETTER-04]]; „beide“ sind die des Textes und die mitgebrachte. Eine Textverarbeitung setzt manchmal ein U+2028 als Zeilentrenner, und kaum eine Schrift hat dafür ein Bild. Wer den Text in Fuga kopiert, sähe dort ein Kästchen, wo er eine Lücke erwartet. Was Leerraum ist, sagt [[TEXT-22]]; U+000A und die Steuerzeichen darunter kommen nicht bis hierher, denn eine neue Zeile beginnt nach [[LETTER-10]], und ein Steuerzeichen fällt nach [[LETTER-11]] weg:

```pycon
>>> inter = {'a': 'outline'}
>>> [picture_of(sign, inter, inter) for sign in ('\u2028', '\u1680', '🐋')]
['a gap', 'a gap', 'an empty box']
```

Wie breit die Lücke wird, rechnet das Modell nicht, denn seine Testschrift hat ein Bild für jedes Zeichen. Hat eine Schrift eines, gilt dessen Breite; ein halbes Leerzeichen bleibt ein halbes:

```pycon
>>> picture_of('\u2009', {}, {'\u2009': 'outline'})
'brought along'
```

Eine neue Zeile beginnt damit nicht, das tut nur U+000A ([[LETTER-10]]):

```pycon
>>> first_value('(layout "a\u2028b" :size 1.0)')
'Satz[1.0|a@-1.5/-0.5|b@0.5/-0.5]'
```
