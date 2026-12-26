---
type: rule
id: SRC-08
title: "Ein Eingang ohne :from"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`input_source` in [[61-ports]] gibt einem Eingang ohne `:from` den Sender `show` und als Port die Island mit dem Eingang; `show_sends` in [[72-sources]] sendet dorthin, was das Drehbuch in diesem Tick von `show` schreibt"
---
# SRC-08 Ein Eingang ohne `:from`

> Ein Eingang ohne `:from` liest, was die Show mit `Send` an ihn schickt; ihr Sender ist `show`.

Aus P2 ([[ADR-0090]]), als Satz N8, mit ADR-0056 F1 Folge 3: „er bekommt dann nur, was Aktionen der Show an ihn senden“ ([[PORT-07]]), und B2: „`:then [(Send world cmd (Clear))]` im Projekt leert die Leinwand“. Im Modell schreibt das Drehbuch, was die Show schickt ([[ADR-0091]]), oder eine Aktion eines Cues oder einer Taste tut es ([[CUE-33]], [[ADR-0170]]). Ohne Zeile kommt nichts an, und ein Wert-Eingang liest sein `:init` ([[PORT-06]]).

`show` schickt in ihrem Tick 1 zweimal an `cmd`; `welt` liest beide Events in Tick 2:

```pycon
>>> text = '''(defisland welt :tick 120
...   :in [(cmd (Events Int))]
...   (let [z (+ (prev z 0) (count cmd))] z))
... ;; @ 1 welt cmd 7
... ;; @ 1 welt cmd 8'''
>>> island_values(text, 'welt', 4)
[0, 0, 2, 2]
```

Das Beispiel von P2 schickt Fälle eines Enums. Ein Port trägt sie wie jeden Typ, den das Modell kennt ([[PORT-17]]), und `welt` gibt 0, 0, 2, 2:

```pycon
>>> text = '''(defenum Befehl (Leeren))
... (defisland welt :tick 120
...   :in [(cmd (Events Befehl))]
...   (let [z (+ (prev z 0) (count cmd))] z))
... ;; @ 1 welt cmd (Leeren)
... ;; @ 1 welt cmd (Leeren)'''
>>> island_values(text, 'welt', 4)
[0, 0, 2, 2]
```

Schickt das Drehbuch an diesen Eingang eine Zahl, sieht das der Prüfer der Typen nicht, denn was das Drehbuch schreibt, ist kein Ausdruck des Programms ([[ADR-0091]]); das Modell hält an, wenn der Lauf beginnt (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defenum Befehl (Leeren))
(defisland welt :tick 120
  :in [(cmd (Events Befehl))]
  (let [z (+ (prev z 0) (count cmd))] z))
;; @ 1 welt cmd 7
```

Ein Wert-Eingang liest vor der ersten Nachricht sein `:init`, danach mit `:latest`:

```fuga clean value=3,3,5
(defisland welt :tick 60 :in [(x Int :init 3)] :out [(n Int :init 0)]
  (send x -> n))
(port welt n :init 3)
;; @ 1 welt x 5
```
