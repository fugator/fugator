---
type: rule
id: TIME-47
title: "Wochentag und Monat als Wort"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`pattern_fits` in [[TIME-46]] und `WORDS_FOR` in [[TIME-44]]"
---
# TIME-47 Wochentag und Monat als Wort

> `EEEE` und `MMMM` brauchen `:lang "de"` oder `:lang "en"` und sind sonst `E-FORM-03`.

Satz N120 zu P4 ([[ADR-0133]]).

```fuga clean value=true
(= (format-time 2026-12-24 "EEEE, d. MMMM" :lang "de") "Donnerstag, 24. Dezember")
```

```fuga clean value=true
(= (format-time 2027-03-01 "EEEE, MMMM d" :lang "en") "Monday, March 1")
```

```fuga clean value="Dienstag"
(format-time wall-clock "EEEE" :lang "de")
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga finding=E-FORM-03@1
(format-time 2026-12-24 "EEEE")
```

```fuga finding=E-FORM-03@1
(format-time 2026-12-24 "MMMM")
```

```fuga finding=E-FORM-03@1
(format-time 2026-12-24 "EEEE" :lang "fr")
```
