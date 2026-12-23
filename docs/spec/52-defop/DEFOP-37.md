---
type: rule
id: DEFOP-37
title: "Ein `defop`, der `_` heißt"
status: decided
decisions:
  - "[[ADR-0071]]"
implementation: "`scan_defop` ([[52-defop]]) gibt ihm eine Bindung, die kein Gebrauch findet; `top_level` legt ihn nicht auf die oberste Ebene, denn `_` ist kein Name ([[READ-08]]). [[DEFOP-11]] und [[DEFOP-12]] zählen ihn nicht"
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

Zustand darf er haben wie jeder andere. Das `+` darin ist kein Aufruf dieses `defop`, und so ist er nicht rekursiv ([[PURE-27]]):

```fuga clean value=1
(defop _ [] -> Int (let [n (+ (prev n 0) 1)] n))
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
