---
type: rule
id: TEXT-14
title: "Klammern im Muster"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-FORM-03
implementation: "`pattern_parts` in [[TEXT-12]] liest das Muster, `scan_format` in [[TEXT-13]] meldet es"
---
# TEXT-14 Klammern im Muster

> In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}` oder zu einem `{:.n}` mit genau einer Ziffer `n` gehört, ist `E-FORM-03`.

Satz N9 in seinem neuen Wortlaut aus Nachtrag 1, zu P3 und P18 ([[ADR-0112]]). Gelesen wird von links, wie in Rust und Python:

```fuga clean value="{3}"
(format "{{{}}}" 3)
```

```fuga clean value="{}"
(format "{{}}")
```

```fuga finding=E-FORM-03@1
(format "{0}" 3)
```

```fuga finding=E-FORM-03@1
(format "a}" 3)
```

```fuga finding=E-FORM-03@1
(format "{}}" 3)
```

Zwischen Punkt und Klammer steht genau eine Ziffer:

```fuga finding=E-FORM-03@1
(format "{:.10}" 0.5)
```

```fuga finding=E-FORM-03@1
(format "{:.}" 0.5)
```

```fuga finding=E-FORM-03@1
(format "{:1}" 0.5)
```
