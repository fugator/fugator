---
type: rule
id: INCR-34
title: "Rechnungen auf Bool sind klein"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "`not_small` in [[INCR-18]] nennt nur, was nicht klein ist"
---
# INCR-34 Rechnungen auf Bool sind klein

> Eine Rechnung auf `Bool` ohne Schleife, ohne Rekursion und ohne nativen Code ist klein.

Neuer Wortlaut N7, F5, Antwort A ([[ADR-0085]]). [[INCR-15]] nennt `Bool` nicht, und ein `Bool` ist kein Enum (`kern.md` 9.2); dieser Satz verengt die Zusage von [[INCR-07]] um Rechnungen auf `Bool`. `(not an)` und `(< n 3)` stehen nicht im Bericht:

```pycon
>>> report('(let [n (+ (prev n 0) 1) an (< n 3)] (if (not an) 1 2))')
```
