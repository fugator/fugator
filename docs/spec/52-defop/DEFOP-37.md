---
type: rule
id: DEFOP-37
title: "Ein `defop`, der `_` heißt"
status: decided
decisions:
  - "[[ADR-0071]]"
implementation: "kein eigener Code: `top_level` ([[52-defop]]) und `define_operators` ([[DEFOP-02]]) legen einen `defop`, der `_` heißt, auf die oberste Ebene wie jeden anderen; `_` ist kein Name ([[READ-08]]), und nichts sucht ihn dort. [[DEFOP-11]] und [[DEFOP-12]] zählen ihn nicht"
---
# DEFOP-37 Ein `defop`, der `_` heißt

> Ein `defop`, der `_` heißt, definiert keinen Namen.

Der Satz N12 aus [[ADR-0071]]; mit [[DEFOP-36]] beantwortet er [[NR-48]] mit Antwort 1 (Karte 4). Aufrufen kann einen solchen `defop` kein Programm, und ein Fehler ist er nicht:

```fuga clean value=1
(defop _ [] -> Int 1)
1
```

Weil er keinen Namen definiert, sind zwei davon kein `E-NAME-02` ([[DEFOP-11]]), und `_` ist kein Name, der mit einem Großbuchstaben beginnt ([[DEFOP-12]]):

```fuga clean value=1
(defop _ [] -> Int 1)
(defop _ [] -> Int 2)
1
```

Zwei mit demselben Namen dagegen sind `E-NAME-02`, am zweiten:

```fuga finding=E-NAME-02@2
(defop g [] -> Int 1)
(defop g [] -> Int 2)
1
```

Seinen Körper prüft der Prüfer wie jeden anderen:

```fuga finding=E-NAME-02@1
(defop _ [] -> Int (let [b 1 b 2] b))
1
```

Auch seine Typen, bei jedem für sich, und neben einem Aufruf, den er nicht betrifft:

```fuga finding=E-TYP-09@1
(defop _ [] -> Int true)
(+ 1 2)
```

```fuga clean value=3
(defop _ [] -> Int 1)
(defop _ [] -> Bool true)
(+ 1 2)
```
