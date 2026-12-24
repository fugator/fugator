---
type: rule
id: NATIVE-24
title: "Wo der Code liegt"
status: decided
implementation: "`code_fault` in [[NATIVE-25]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-24 Wo der Code liegt

> Ein `defnative` nennt seinen Code mit `:crate` und `:symbol` oder mit `:wasm` und `:export`, jeweils mit einem Text dahinter.

Satz N24 zu P8 ([[ADR-0131]]), wie in `23-auswege`: ein Stück aus einer Rust-Crate oder eine Funktion aus einer WASM-Datei.

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :wasm "plugins/f.wasm" :export "f")
(f 1.0)
```

Fehlt eines von beiden, steht der Befund an der Definition ([[FIND-07]]):

```fuga finding=E-FORM-03@1
(defnative f [(x Float)] -> Float
  :crate "a")
1
```

```fuga finding=E-FORM-03@1
(defnative f [(x Float)] -> Float
  :deterministic)
1
```

```fuga finding=E-FORM-03@1
(defnative f [(x Float)] -> Float
  :crate "a" :export "f")
1
```

Beide Arten zugleich nennen keinen eindeutigen Code:

```fuga finding=E-FORM-03@1
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :wasm "a.wasm" :export "f")
1
```

```fuga finding=E-FORM-03@2
(defnative f [(x Float)] -> Float
  :crate a :symbol "f")
1
```
