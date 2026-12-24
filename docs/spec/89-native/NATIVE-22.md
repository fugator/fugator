---
type: rule
id: NATIVE-22
title: "Die Gestalt eines `defnative`"
status: decided
implementation: "`natives_read` und `code_fault` in [[89-native]]; die Gestalt prüft `defop_parts` in [[DEFOP-01]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-22 Die Gestalt eines `defnative`

> Ein `defnative` hat die Gestalt `(defnative name [(p Typ) …] -> Typ angaben…)`, ohne Körper.

Satz N22 zu P8 ([[ADR-0131]]). Er steht da wie ein `defop` ([[DEFOP-01]]); wo dort der Körper steht, stehen hier Angaben. Was sie heißen, sagen [[NATIVE-24]] und [[NATIVE-25]].

```fuga clean open=native-code
(defnative fft-real [(x (List Float))] -> (List Float)
  :crate "fugator-dsp" :symbol "fft_real" :deterministic)
(count (fft-real [1.0 2.0]))
```

```fuga clean open=native-code
(defnative zufall [] -> Float
  :crate "fugator-test" :symbol "zufall")
(zufall)
```

Anders geschrieben ist es ein Fehler, wie an jeder Form ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(defnative f [(x Float)] Float :crate "a" :symbol "f")
1
```

```fuga finding=E-FORM-03@1
(defnative f :crate "a" :symbol "f")
1
```

Mit einem Körper ist es keiner:

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  (* 2.0 x))
1
```

Eine falsch geschriebene Definition vergibt ihren Namen trotzdem, und jeder Gebrauch ist wie ein Loch ([[FIND-11]], [[FIND-12]]):

```fuga finding=E-FORM-03@2
(defnative f [(x Float)] -> Float
  :crate 1 :symbol "f")
(f true)
```
