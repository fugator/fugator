---
type: rule
id: MOD-07
title: "use bringt die öffentlichen Namen ohne Vorsatz"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` und `public` in [[70-modules]]"
---
# MOD-07 use bringt die öffentlichen Namen ohne Vorsatz

> `(use m)` bringt jeden öffentlichen Namen von `m` ohne Vorsatz in das Modul.

N7 zu F3, Karte 3 ([[ADR-0073]]).

```fuga clean value=5.0
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Auch `helfer`, den `glow` ruft:

```fuga clean value=10.0
(module haupt)
(use fx)
(helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Auch in den Grenzen eines Controls und in einem Vektor im Körper einer Island, wo `(halb)` ein Aufruf ist und kein Eintrag. Das Control beginnt mit 0.25 unter seiner Grenze 0.5 ([[SRC-12]]):

```fuga finding=E-QUELLE-01@3
(module haupt)
(use teile)
(Control h :default 0.25 :range [(halb) 1.0])
;; ---
(module teile)
(defop halb [] -> Float 0.5)
```

```fuga clean value=1
(module haupt)
(use teile)
(defisland a :tick 60 [(halb)])
1
;; ---
(module teile)
(defop halb [] -> Float 0.5)
```

Ein Feld, ein Payload, ein Ausgang und ein Name als Muster dürfen heißen wie eine Form, die eine Deklaration liest, etwa `age` oder `stored`. Dann ist ihre Klammer kein Aufruf dieser Form, und was darin steht, meint die Namen, die das Modul sieht:

```fuga clean value=1
(module haupt)
(use zeit)
(defrecord Clip (duration Laenge))
(let [c (Clip :duration (Kurz))]
  (match c.duration ((Kurz) 1) ((Lang) 2)))
;; ---
(module zeit)
(defenum Laenge (Kurz) (Lang))
```

```fuga clean value=2
(module haupt)
(use zeit)
(defenum Form (Eckig) (Rund (age Laenge)))
(match (Rund (Lang)) ((Rund (Lang)) 2) (_ 3))
;; ---
(module zeit)
(defenum Laenge (Kurz) (Lang))
```

```fuga clean value=1,2
(module haupt)
(use zeit)
(defisland i :tick 60 :out [(age Laenge :init (Kurz))] (send (Lang) -> age))
(match (port i age) ((Kurz) 1) ((Lang) 2))
;; ---
(module zeit)
(defenum Laenge (Kurz) (Lang))
```

```fuga clean value=7
(module haupt)
(use zeit)
(OscIn uhr :port 9000 :out [(age Alter :init (Alter :tage 7))])
(let [a (port uhr age)] a.tage)
;; ---
(module zeit)
(defrecord Alter (tage Int))
```

```fuga clean value=2
(module haupt)
(use zeit)
(match 1 (stored (zwei)))
;; ---
(module zeit)
(defop zwei [] -> Int 2)
```

`age` ist hier der Name, den das Muster bindet, eine Funktion; ihr Argument `zwei` ist der `defop` aus `zeit`:

```fuga clean value=3
(module haupt)
(use zeit)
(match (Some (fn [f] (+ (f) 1))) ((Some age) (age zwei)) (_ 0))
;; ---
(module zeit)
(defop zwei [] -> Int 2)
```

Der Typ hinter `:type` ist auch mit einem Argument ein Name wie jeder andere:

```fuga clean value=0
(module haupt)
(use zeit)
(Stored marken :type (List Marke) :else [])
(count (stored marken))
;; ---
(module zeit)
(defrecord Marke (bei Float))
```

Vor den Zweigen steht ein Aufruf: `(control lang)` liest das Control, auch wo ein `defop` so heißt ([[MOD-15]]):

```fuga clean value=2
(module haupt)
(use zeit)
(match (control lang) (_ 2))
;; ---
(module zeit)
(Control lang :default 1.0)
(defop lang [] -> Int 2)
```

```fuga clean value=1.0
(module haupt)
(use zeit)
(match 1 (_ (control lang)))
;; ---
(module zeit)
(Control lang :default 1.0)
(defop lang [] -> Int 2)
```

Bringen zwei Module einen `defop` dieses Namens, bleibt es dabei; mehrdeutig wäre erst ein Wort, das ihn meint ([[MOD-12]]):

```fuga clean value=1.0
(module haupt)
(use zeit)
(use takt)
(match 1 (_ (control lang)))
;; ---
(module zeit)
(Control lang :default 1.0)
(defop lang [] -> Int 2)
;; ---
(module takt)
(defop lang [] -> Int 3)
```

```fuga clean value=0.5
(module haupt)
(use zeit)
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :time (control lang) ((Hell) 0.5) ((Dunkel) 1.0))
;; ---
(module zeit)
(Control lang :default 1.0)
(defop lang [] -> Int 2)
```

Mit Vorsatz ebenso ([[MOD-21]]):

```fuga clean value=0.5
(module haupt)
(use zeit :as z)
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :time (control z/lang) ((Hell) 0.5) ((Dunkel) 1.0))
;; ---
(module zeit)
(Control lang :default 1.0)
```

Ein eigenes Rechenzeichen ist kein Name; `use` bringt es nicht, und es gilt auch ohne `use` ([[SIGN-02]], [[SIGN-04]]).
