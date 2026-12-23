---
type: rule
id: BYPASS-03
title: "Ohne ersten Eingang"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`first_input` in [[BYPASS-02]]; den Befund gibt [[FORM-01]]"
---
# BYPASS-03 Ohne ersten Eingang

> Hat, was in einem `bypass` steht, keinen ersten Eingang, ist es `E-FORM-03`.

Satz S3 ([[ADR-0132]]). Einen ersten Eingang haben ein Aufruf mit einem positionellen Argument, ein `for-each` und ein `bypass` ([[BYPASS-02]]). Jede andere Form hat keinen, auch wenn ein Ausdruck in ihr vorne steht:

```fuga finding=E-FORM-03@1
(bypass true (let [n (+ (prev n 0) 1)] n))
```

```fuga finding=E-FORM-03@1
(bypass true (if true 1 2))
```

```fuga finding=E-FORM-03@1
(let [a 1] (bypass true (every-when true a)))
```

Ein Name und ein Wert sind kein Aufruf, und ein Aufruf ohne Argument hat nichts, das durchlaufen könnte:

```fuga finding=E-FORM-03@1
(let [a 1] (bypass true a))
```

```fuga finding=E-FORM-03@2
(defop eins [] -> Int 1)
(bypass true (eins))
```

Ein benanntes Argument ist nicht positionell:

```fuga finding=E-FORM-03@2
(defop k [:a (a Int :default 1)] -> Int a)
(bypass true (k :a 2))
```

Hinter `port`, `control` und `stored` steht der Name einer Island, eines Controls oder eines Stored. Ein Name ist kein Eingang:

```fuga finding=E-FORM-03@2
(Control c :default 0.0)
(bypass true (control c))
```

Und geschrieben ist es immer mit genau einer Bedingung und einem Aufruf:

```fuga finding=E-FORM-03@1
(bypass (+ 1 2))
```

```fuga finding=E-FORM-03@1
(bypass true (+ 1 2) (+ 3 4))
```

Einen Befund gibt es je `bypass`, auch wenn eines im anderen steht und beiden der Eingang fehlt:

```fuga finding=E-FORM-03@1
(bypass true (bypass false 3))
```
