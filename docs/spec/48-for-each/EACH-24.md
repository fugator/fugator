---
type: rule
id: EACH-24
title: "Wann ein Enum ein Schlüssel ist"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`enum_key` in [[56-records]], über den Haken `KEYS` von `is_key` in [[54-types]]"
---
# EACH-24 Wann ein Enum ein Schlüssel ist

> Ein Enum ist ein Schlüssel, wenn jeder Payload jedes seiner Fälle ein Schlüssel ist.

Satz N17 zu P5, Antwort A ([[ADR-0052]]): „Payloads müssen Schlüssel sein“. Ein Enum ohne Payload und eines, dessen Payloads `Int` sind, sind Schlüssel; ein Payload `Float` macht das Enum zu keinem, und `:key` darauf ist `E-TYP-02` ([[EACH-22]]):

```fuga clean value=[1|2],[2|4],[3|6],[4|8]
(defenum Ziel (Wand (nr Int)) (Boden))
(for-each [x [1 2] :key (Wand x)]
  (let [n (+ (prev n 0) x)] n))
```

```fuga finding=E-TYP-02@2
(defenum Ton (Hz (f Float)))
(for-each [x [1.5 2.5] :key (Hz x)]
  (prev x 0.0))
```

Ebenso `Option` ([[LIB-44]]), auch wenn erst ein Aufruf den Typ festlegt:

```fuga finding=W-HINWEIS-01@1 value=[1|2]
(let [f (fn [a] (for-each [k [1 2] :key (Some (Some (+ k a)))] k))]
  (f 1))
```

```fuga finding=W-HINWEIS-01@1,E-TYP-02@1
(let [f (fn [a] (for-each [k [1 2] :key (Some (Some a))] k))]
  (f 1.5))
```
