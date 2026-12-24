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

> In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}`, zu einem `{:.n}` mit genau einer Ziffer `n` oder zu einem `{:0n}` mit genau einer Ziffer `n` von 1 bis 9 gehört, ist `E-FORM-03`.

Satz N9 in seinem Wortlaut aus Nachtrag 5, zu P3, P18 und P23 ([[ADR-0112]]). Gelesen wird von links, wie in Rust und Python:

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

Hinter der Null auch, und eine andere als 0:

```fuga finding=E-FORM-03@1
(format "{:00}" 5)
```

```fuga finding=E-FORM-03@1
(format "{:0}" 5)
```

```fuga finding=E-FORM-03@1
(format "{:12}" 5)
```

```fuga finding=E-FORM-03@1
(format "{:012}" 5)
```

```fuga finding=E-FORM-03@1
(format "{:02.1}" 5.0)
```

```fuga finding=E-FORM-03@1
(format "{:0" 5)
```
