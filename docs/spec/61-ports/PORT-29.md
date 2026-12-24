---
type: rule
id: PORT-29
title: "Ein Control vor der ersten Nachricht"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`read_control` in [[PORT-26]]: vor der ersten Nachricht `start_value` ([[PORT-09]]) mit dem `:default` der Deklaration an der Stelle des Startwerts am Port; was das Modell von den anderen Angaben kennt, sagt [[72-sources]] (`option_stops`)"
---
# PORT-29 Ein Control vor der ersten Nachricht

> Vor der ersten Nachricht aus `show` liest `(control c)` den `:default` der Deklaration, außer am Leser steht ein `:init`.

Aus F6, Antwort A ([[ADR-0056]]), als Satz N14. Das ist eine Ausnahme von kern 7 Nr. 7 ([[PORT-06]]): Controls tragen kein `:init`, sondern einen `:default`, „was gilt, solange nichts angegeben ist“ (N11). Von einer Deklaration `Control` las das Modell nach F6 Folge 3 nur den Namen und `:default`; `:range`, `:slew` und `:owner` bringt [[ADR-0090]] ([[72-sources]]). Das Beispiel der Karte schreibt dazu `:range [0 1]`; hier fehlt es.

Das Beispiel der Karte: Der Fader steht beim Start auf 0.3. `main` liest in Tick 0 den `:default`, in Tick 1 den Wert aus `show`; eine Island mit 120 Hz ebenso:

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 2, faders={'helligkeit': {0: 0.3}})
[0.800000011920929, 0.30000001192092896]
>>> text = '''(Control helligkeit :default 0.8)
... (defisland licht :tick 120 (control helligkeit))'''
>>> island_values(text, 'licht', 3, faders={'helligkeit': {0: 0.3}})
[0.800000011920929, 0.30000001192092896, 0.30000001192092896]
```

Ein `:init` am Leser geht dem `:default` vor:

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit :init 0.5)'''
>>> island_values(text, 'main', 2, faders={'helligkeit': {0: 0.3}})
[0.5, 0.30000001192092896]
```

Mit `:range [0 1]`, wie die Karte es schreibt ([[SRC-10]]):

```fuga clean value=0.800000011920929,0.800000011920929,0.800000011920929
(Control helligkeit :default 0.8 :range [0 1])
(control helligkeit)
```

Scheitert der `:default`, liest der Leser vor der ersten Nachricht nichts ([[FAIL-02]]); danach gilt der Fader, und ein `:init` am Leser braucht den `:default` nicht. Der Hinweis steht an der Deklaration ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@1 value=_,_,0.5,0.5
(Control c :default (at! [0.8] 3))
(control c)
;; @ 2 c 0.5
```

```fuga finding=W-HINWEIS-30@1 value=0.25,0.25,0.5,0.5
(Control c :default (at! [0.8] 3))
(control c :init 0.25)
;; @ 2 c 0.5
```

```fuga clean value=_ unfinished=1
(defop f [] -> Float _)
(Control c :default (f))
(control c)
```
