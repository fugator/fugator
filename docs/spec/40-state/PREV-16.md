---
type: rule
id: PREV-16
title: "Was hinter dem Startwert eines `prev` steht"
status: decided
decisions:
  - "[[ADR-0113]]"
diagnostic: E-FORM-03
implementation: "in `scan_prev` ([[PREV-01]]); den Befund meldet [[FORM-01]] (`malformed_form`), und ein `:resize` liest [[RASTER-70]]"
---
# PREV-16 Was hinter dem Startwert eines `prev` steht

> Steht hinter dem Startwert eines `prev` etwas anderes als `:reset` mit einem Ausdruck oder `:resize`, ist es `E-FORM-03`.

Satz N41 zu P12 ([[ADR-0113]]), mit dem Zusatz „oder `:resize`“ aus dem Nachtrag 2: `:resize` an der Zelle nennt schon [[RASTER-59]], und was dahinter steht, sagen [[RASTER-70]] und [[RASTER-73]].

```fuga finding=E-FORM-03@2
(let [a 1]
  (prev a 0 1))
```

```fuga finding=E-FORM-03@2
(let [a 1]
  (prev a 0 :reset))
```

```fuga finding=E-FORM-03@2
(let [a 1]
  (prev a 0 :reste true))
```

```fuga finding=E-FORM-03@2
(let [a 1]
  (prev a 0 :reset true false))
```

Fehlt der Startwert, steht an seiner Stelle das Wort `:reset`, und hinter ihm nur ein Ausdruck:

```fuga finding=E-FORM-03@2
(let [a 1]
  (prev a :reset true))
```

`:resize` bleibt, was es war:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] 1.0)) :resize :nearest)]
  s)
```

Beides zusammen nimmt ein `prev` nicht, und hinter `:resize` steht ein Wert:

```fuga finding=E-FORM-03@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] 1.0)) :resize :nearest :reset true)]
  s)
```

```fuga finding=E-FORM-03@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] 1.0)) :resize)]
  s)
```

Den Befund meldet `scan_prev` ([[PREV-01]]).
