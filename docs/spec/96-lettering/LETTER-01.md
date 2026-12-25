---
type: rule
id: LETTER-01
title: "Eine Schrift aus einer Datei"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`FILES` und `MEASURES` in [[87-files]]"
---
# LETTER-01 Eine Schrift aus einer Datei

> `(Font f :file pfad)` ist eine Quelle aus einer Datei, eine Schrift, mit den Angaben `:file`, `:watch` und `:preload`.

Satz N1 zu P1 ([[ADR-0161]]). Eine Schrift steht als Deklaration auf oberster Ebene wie ein `Image` ([[87-files]]): Der Pfad zählt ab dem Ordner des Projekts ([[FILE-74]]), ein neuer Inhalt kommt an wie eine Nachricht ([[FILE-65]]), und `ok?` sagt, ob die Datei da ist ([[FILE-69]]). Die Zeile `(Font)` im Drehbuch sagt, dass sie da ist:

```fuga clean value=false,true,true
(Font schrift :file "assets/Inter.ttf" :watch true)
(ok? schrift)
;; @ 1 schrift (Font)
```

```fuga clean value=true
(Font schrift :file "assets/Inter.ttf" :preload :on-use)
(ok? schrift)
;; @ 0 schrift (Font)
```

Eine Angabe, die sie nicht kennt, ist ein Fehler wie an jedem Gerät ([[DEVICE-57]]); ohne `:file` ist sie nicht eingerichtet ([[DEVICE-58]]), und ein absoluter Pfad verlässt das Projekt:

```fuga finding=E-GERAET-01@1
(Font schrift :file "assets/Inter.ttf" :loop true)
(ok? schrift)
```

```fuga finding=W-HINWEIS-23@1 value=false
(Font schrift)
(ok? schrift)
```

```fuga finding=E-DATEI-02@1
(Font schrift :file "/usr/share/fonts/Inter.ttf")
(ok? schrift)
```

Ein fetter Schnitt ist eine zweite Datei. Wer zwischen zweien wählt, schreibt zwei Aufrufe:

```fuga clean value=Satz[0.5|a@-0.25/-0.25]
(Font mager :file "assets/Inter.ttf")
(Font fett :file "assets/Inter-Bold.ttf")
(if true (layout "a" :font fett :size 0.5) (layout "a" :font mager :size 0.5))
```
