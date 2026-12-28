---
type: rule
id: STATES-02
title: "Gruppen und Zeilen"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FORM-03
implementation: "`line_parts` und `miswritten` in [[94-states]]"
---
# STATES-02 Gruppen und Zeilen

> Eine Gruppe ist ein Muster und dahinter mindestens eine Zeile, `(to ziel …)` oder `(back-to muster …)`; `to` und `back-to` haben ihre Bedeutung nur dort.

S2 des Pakets ([[ADR-0145]], R1). Eine Gruppe ohne Zeile, ein Zustand ohne Gruppe darum und eine Zeile mit einem anderen Kopf:

```fuga finding=E-FORM-03@3
(defenum Z (A) (B))
(states (A)
  ((A)))
```

```fuga finding=E-FORM-03@3,E-FORM-03@4,E-FORM-03@5,E-FORM-03@6
(defenum Z (A) (B))
(states (A)
  (A)
  7
  [(A) (to (B) :when true)]
  ((A) (go (B) :when true) (to (B) :when true)))
```

Außerhalb ist `to` ein Name wie jeder andere: Bindet ihn niemand, gibt es ihn nicht ([[LET-08]]), und ein Programm darf ihn selbst vergeben. In einem `states` heißt `(to …)` auch dann der Pfeil:

```fuga clean open=library
(defenum Z (A) (B))
(to (A))
```

```fuga clean value=1,2,2
(defenum Z (A) (B))
(defop to [(z Z)] -> Int (match z ((A) 1) ((B) 2)))
(to (states (A) ((A) (to (B) :when true))))
```

Ebenso in einem Programm aus Modulen, die beide ein `to` haben:

```fuga clean value=1,2,2
(module haupt)
(use teile :as t)
(defenum Z (A) (B))
(defop to [(z Z)] -> Int (match z ((A) 1) ((B) 2)))
(to (states (A) ((A) (to (B) :when true))))
;; ---
(module teile)
(defop to [] -> Float 1.0)
```

Mit Vorsatz ist es der Name aus dem anderen Modul ([[MOD-21]]) und nie der Pfeil:

```fuga finding=E-FORM-03@5
(module haupt)
(use teile :as t)
(defenum Z (A) (B))
(match (states (A)
         ((A) (t/to (B) :when true)))
  ((A) 1) ((B) 2))
;; ---
(module teile)
(defop to [] -> Float 1.0)
```

In einer Bedingung ist `to` auch dort der Operator des Moduls:

```fuga clean value=1,2,2
(module haupt)
(use teile)
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :when (> (to) 0.5))))
  ((A) 1) ((B) 2))
;; ---
(module teile)
(defop to [] -> Float 1.0)
```

Ebenso im Anfang, hinter `:events` und im Ziel:

```fuga clean value=1,1,1,2,2,1
(module haupt)
(use teile :as t)
(defenum Z (A) (B))
(defenum T (Los) (Halt))
(defop to [(x a)] -> a x)
(defop back-to [(x a)] -> a x)
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (to (to (A))) :events (to (to (port pult op)))
         ((A) (to (to (B)) :on (Los)))
         ((B) (back-to (A) :on (Halt))))
  ((A) 1) ((B) 2))
;; @ 4 pult op (Los)
;; @ 8 pult op (Halt)
;; ---
(module teile)
(defop to [] -> Float 1.0)
(defop back-to [] -> Float 1.0)
```
