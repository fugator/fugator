---
type: rule
id: FALLBACK-10
title: "Eine Lampe in jedem Modus"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`chain_in` in [[FALLBACK-09]]"
---
# FALLBACK-10 Eine Lampe in jedem Modus

> Die Kette eines Eintrags gilt in jedem Modus.

Satz S14j zu P14 ([[ADR-0125]]). `ne-abschluss.md` 6.3 nimmt in Punkt 3 `:develop` von der Kette aus, „damit beim Patchen kein Notbild aufspringt“, und nach Punkt 7 tragen andere Senken „dasselbe Wort“. Der Satz macht für Lampen eine Ausnahme davon: An einer Nebelmaschine wäre Halten beim Patchen so falsch wie in der Show.

```pycon
>>> licht = '(DmxOut buehne :universe 0 :in [(nebel Float :at 40 :fallback [:hold 2.0 (value 0.0)]) (front Float :at 41)])'
>>> [shown_after(licht, 'buehne.nebel', 10.0, mode) for mode in (':develop', ':rehearsal', ':show', ':installation')]
['(value 0.0)', '(value 0.0)', '(value 0.0)', '(value 0.0)']
>>> [shown_after(licht, 'buehne.front', 60.0, mode) for mode in (':develop', ':installation')]
[':hold', ':hold']
```
