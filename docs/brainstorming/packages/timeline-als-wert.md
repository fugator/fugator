# Die Timeline als Wert: Sätze zum Bauen

Paket Timeline als Wert, [Issue #1170](https://github.com/fugator/fugator/issues/1170). Stand: 29.12.2026, geprüft an `main` bei 789c3294. Alle neun Karten sind beantwortet, bevor es dieses Dokument gab; ab hier kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. In einer `Timeline` darf statt eines Films eine Funktion stehen: `(Clip (fn [t] (ring t)) 0:28 :until 1:10)`. Sie darf Regler und Mikrofon lesen.
2. Eine Partitur ist ein Wert aus Clips. `record` schreibt sie mit, `play` spielt sie, `edit` ändert sie mit einzelnen Griffen. Damit geht Mitschreiben, Vorausplanen und Bearbeiten in einem laufenden Programm.
3. 37 Sätze werden Regeln, 12 zum Clip und 25 zur Partitur. Drei Sätze gelten dem Editor und werden keine.
4. Nichts davon ändert einen entschiedenen Satz im Wortlaut. Zwei bekommen eine Ausnahme: [[LINE-30]] und [[LINE-28]].

## Reihenfolge, anders als sonst

Sonst steht dieses Dokument vor der ersten Karte, und eine Prüfung mit frischem Blick auch (ADR-0043 Satz 4). Diesmal kamen die Karten zuerst: Johannes schrieb am 29.12.2026 um 13:32:29 UTC „Gib mal die TL karten“. Vor sich hatte er eine Vorbereitung vom 27.12. mit denselben acht Fragen, mit gerechneten Beispielen unter jeder Antwort. Die Wortlaute unten kannte er nicht. Er sieht sie hier und im Pull Request, und erst sein Merge entscheidet sie.

## Was er gewählt hat

| Karte | Frage | Antwort am 29.12.2026, UTC | Sätze |
| --- | --- | --- | --- |
| 1 | Wie kommt eine gerechnete Spur in die Timeline? | A „Als Clip, wie ein Film“, 13:34:38 | C1, C3, C4, C7 bis C12 |
| 2 | „Darf die Funktion in einem Clip Regler oder Mikrofon lesen?“ | **B** „Ja, auch Live-Werte“, 13:37:08 (empfohlen war A) | C2 |
| 3 | „Soll Fuga einen fertigen Typ für Mitschrift und Plan bekommen?“ | A „Ja, in der Bibliothek“, 13:34:50 | P1 bis P14, P21 bis P25 |
| 4 | „Wie sollen Editor, Tasten und LLM eine laufende Partitur ändern?“ | A „Mit einzelnen Griffen“, 13:35:03 | P15 bis P20 |
| 5 | „Soll dein von Hand gelegter Clip bleiben, wenn der Plan neu gerechnet wird?“ | A „Ja, er bleibt“, 13:35:41 | folgt aus P8 |
| 6 | „Wann soll eine Änderung an dem Clip gelten, der gerade läuft?“ | A „Sofort“, 13:35:47 | folgt aus P16 |
| 7 | „Darf man ändern, was schon gespielt und mitgeschrieben ist?“ | A „Nur in einer Kopie“, 13:36:37 | P13, E2 |
| 8 | „Wohin soll der Editor schreiben, wenn du etwas ziehst?“ | A „Dorthin, wo es herkommt“, 13:37:17 | E1, E3 |
| 9 | „Was gibt eine gerechnete Licht-Spur an Stellen, an denen kein Clip liegt?“ | A „Den Wert, den du dazuschreibst“, 13:44:08 | C5, C6 |

## Worum es geht

**Auftrag.** Johannes am 26.12.2026, 20:25:43 UTC: „Was wenn ... Und das ist eigentlich richtig spannend ... Die einzelnen Traks pure Funktionen sind ... Bzw. Die Tracks von z.b. einer Statemachine dynamisch erzeugt werden“. Um 20:33:05 UTC: „So etwas könnte auch wieder eine Funktion sein ... Es sollte beides gehen ... Mitschreiben was passiert ist ... Das ist mega stark .. weil dann bearbeitbar .. abspielbar ... Aber warum nicht auch in die Zukunft vorausplanen ... Also eigentlich sollte von überall dynamisch editierbar triggerbar etc. sein“. Um 20:36:21 UTC: „Keys und Clips braucht es trotzdem .. denk ich ...“.

**Was entschieden ist** und hier nicht zur Wahl steht:

- „Funktionen sind Programm, keine Daten“ (`kern.md` 3 Nr. 4). Eine Funktion steht nie in einem Wert, wohl aber „in einem Eintrag einer Deklaration“ ([[FN-05]]). Darum steht in der geschriebenen Timeline die Funktion selbst und in der Partitur nur, *was* zu spielen ist: ein Name mit Zahlen, etwa `(Welle 0.5)`.
- „Ein `fn` in einer Deklaration liest im Kontext dessen, der die Deklaration auswertet (Punkt 9)“ ([[FN-25]]).
- „Er definiert keinen Zustand und sendet nicht“ ([[FN-02]]).
- Die Timeline mit `Key` und `Clip` bleibt, wie sie ist (LINE-01 bis LINE-39, [[ADR-0145]]).
- „Alle Werte der `Key` eines `Track` sind umgebungsfrei“ ([[LINE-08]]). Das gilt den `Key`. Von einem `Clip` sagt es kein Satz, Antwort 2 stößt also an nichts.

## Ein ganzer Abend

```fuga
(defenum Look (Ruhe) (Welle (tempo Float)) (Blitz))
(defop spiel [(l Look) (t Duration)] -> Float
  (match l
    ((Ruhe)        0.2)
    ((Welle tempo) (+ 0.5 (* 0.5 (sin (* tempo (seconds t))))))
    ((Blitz)       (max 0.0 (- 1.0 (* 2.0 (seconds t)))))))

(defisland abend :tick 60
  :in [(taste (Events Taste)) (griffe (Events (Edit Look)))]
  (let [k     (playhead stueck)
        look  (states (Ruhe) :events taste …)
        log   (record (prev log (score [])) k look :from (state-time look))   ; mitschreiben
        hand  (edit (prev hand (score [])) griffe)                            ; bearbeiten, von überall
        licht (play hand k spiel :else (spiel look (state-time look)))]       ; die Hand liegt über dem Spiel
    …))
```

Heute braucht dasselbe einen eigenen Record und rund zwölf Zeilen zum Lesen, Beenden und Ändern.

## Der gerechnete Clip

**C1.** „An der Stelle der Quelle eines `Clip` darf ein `fn` mit einem Parameter stehen; er bekommt die Zeit der Quelle als `Duration`.“ Ausnahme von [[LINE-30]], das dort nur den Namen eines Bilds, eines Films oder eines Tons kennt und für jeden Namen weiter gilt. Die Zeit der Quelle ist `k` minus die Zeit des `Clip`, plus `:from` ([[LINE-16]]).

```fuga
(Timeline stueck (Track licht (Clip (fn [t] (* 0.5 (seconds t))) 0:02)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

gibt 0.5 · 3 = 1.5, und mit `:from 1.0` gibt es 2.0. Ein `fn` mit zwei Parametern ist ein Fehler, ebenso ein anderer Ausdruck an dieser Stelle (`E-TIMELINE-01`, [[LINE-29]]). Der Name eines Operators bleibt `E-DATEI-03`; die Meldung schlägt `(fn [t] (welle t))` vor.

**C2.** „Der `fn` eines `Clip` liest, was ein `fn` im Tick lesen darf, und er liest es dort, wo `track`, `texture` oder `audio` die Spur liest.“ Antwort 2.

```fuga
(Control hell :default 0.5)
(Timeline stueck (Track licht (Clip (fn [t] (* (control hell) (seconds t))) 0:00)))
(track stueck.licht (seconds 2.0) :else 0.0)
```

gibt 1.0 und, sobald `hell` auf 0.25 steht, 0.5. Dieselbe Stelle ist also nach einem Sprung zurück vielleicht anders, und eine Vorschau kennt nur den Regler von jetzt. Zustand und Wirkungen bleiben verboten: `(prev …)` im `fn` ist `E-REIN-01`, `(send …)` `E-REIN-02`. Eine Spur, deren `fn` liest, ist nicht umgebungsfrei: `(track stueck.licht …)` im `:init` eines Ports ist dann `E-FREI-01`.

**C3.** „Der `fn` eines `Clip` rechnet in einem Tick nur, wenn sein `Clip` an `k` gilt.“ Scheitert er, fehlt der Wert also nur, solange der Clip läuft.

**C4.** „`track` liest auch eine Spur aus `Clip`, deren Quellen alle ein `fn` sind.“ Ausnahme von dem, was [[LINE-28]] bisher zeigt: Eine Spur mit einem Film bleibt für `track` `E-TIMELINE-02`.

**C5.** „Über einer solchen Spur ist `(track t.s k :else x)` der Wert des `fn`, dessen `Clip` an `k` gilt, bei mehreren der des späteren im Text, und `x`, wo keiner gilt.“ Antwort 9.

```fuga
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:01 :until 0:04) (Clip (fn [t] 2.0) 0:03 :until 0:06)))
```

mit `:else 0.0` gibt bei 0, 1, 3, 4 und 6 Sekunden 0.0, 1.0, 2.0, 2.0 und 0.0. Wie lange ein Clip gilt, sagt weiter [[LINE-15]].

**C6.** „Fehlt `:else` an einem `track` über einer Spur aus `Clip` oder steht es an einem über einer Spur aus `Key`, ist es `E-FORM-03`.“ Eine Spur aus `Key` hat nie eine Lücke ([[LINE-11]]); das `:else` dort täte nichts.

**C7.** „In der Blende eines solchen `Clip` ist der Wert `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v dem Wert seines `fn` und u dem Anteil aus [[LINE-34]], wo beide laufen dem Produkt der beiden.“

```fuga
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:00) (Clip (fn [t] 3.0) 0:04 :until 0:10 :fade-in 2.0 :fade-out 2.0)))
```

gibt mit `:else 0.0` bei 5 s (lerp 1.0 3.0 0.5) = 2.0, bei 7 s 3.0 und bei 9 s (lerp 0.0 3.0 0.5) = 1.5, denn der erste Clip endet mit der Blende des zweiten ([[LINE-15]]).

**C8.** „Alle `fn` einer Spur, die `track` liest, und jeder Wert hinter `:else` an ihr haben einen Typ.“ `1.0` neben `true` ist `E-TYP-09`. Es darf jeder Typ sein, auch ein Enum oder ein Raster.

**C9.** „Blendet ein `Clip` einer solchen Spur, hat ihr Typ `Lerp`; sonst ist es `E-TYP-12`.“ Wie an `xfade` ([[FADE-20]]). Eine Kurve an einem `Key`, dessen Wert springt, ändert dagegen nichts ([[LINE-13]]); eine Blende, die man hinschreibt und nie sieht, ist ein Fehler, den man lieber gleich erfährt.

**C10.** „An `texture` gibt der `fn` eines `Clip` ein Raster aus `Color` mit zwei Dimensionen in der Bezugsgröße der Island.“ Es liegt über den Clips davor wie ein Film ([[LINE-17]]) und blendet wie er ([[LINE-34]]). Ein anderer Typ ist `E-TYP-09`, eine andere Größe `E-GROESSE-01`, wo sie beim Übersetzen feststeht, und sonst zur Laufzeit das, was [[RASTER-21]] sagt.

**C11.** „An `audio` gibt der `fn` eines `Clip` den Typ, den `audio` dort hat.“ Also `Audio` und im Sample-Takt `Stereo` ([[FILE-19]]). `(Clip (fn [t] (* (control laut) (audio musik t))) 0:10)` ist Musik, die an einem Regler hängt.

**C12.** „Liest der `fn` eines `Clip` die Spur, in der er steht, auch über einen Operator oder eine andere Spur, ist es `E-KAUSAL-01`.“ Eine andere Spur und eine andere `Timeline` darf er lesen; so steht ein Stück in einem Stück.

## Die Partitur

**P1.** „Eine Partitur ist ein unveränderlicher Wert aus Clips; ihr Typ nennt, was in ihnen steht: `(Score A)`.“ Wie `(Anim S)` ([[ANIM-01]], [[ANIM-02]]).

**P2.** „Ein Clip einer Partitur hat den Typ `(Clip A)` und die Felder `nr`, ein `Int`, `what` vom Typ `A`, `at`, `until`, eine `(Option Duration)`, `from`, `fade-in` und `fade-out`; die übrigen sind `Duration`.“ `with` ändert ein Feld: `(with c :what (Blitz))`.

**P3.** „`(clip x a)` ist ein Clip mit `what` = `x` und `at` = `a`; `:until`, `:from`, `:fade-in` und `:fade-out` setzen die Felder dieses Namens, und ohne sie sind sie `(None)` und dreimal null Sekunden.“ Seine Nummer bekommt er in der Partitur, bis dahin ist sie -1.

```fuga
(clip (Blitz) (seconds 4.0) :until (Some (seconds 4.5)))
```

**P4.** „`(score xs)` ist die Partitur aus den Clips der Liste `xs`, die darin die Nummern 0, 1, 2 und so fort bekommen, in der Folge der Liste.“

**P5.** „`(clips s)` ist die Liste der Clips von `s`, geordnet nach `at` und bei gleichem `at` nach `nr`; wer in ihr weiter hinten steht, ist der spätere.“

**P6.** „Ein Clip einer Partitur gilt an `k`, wenn `k` nicht vor seinem `at` und vor seinem `until` liegt; ist `until` `(None)`, endet er nicht.“ In der geschriebenen Spur endet ein Clip ohne `:until` mit dem nächsten ([[LINE-15]]). In der Partitur liegt er offen darunter: Endet ein Blitz, den die Hand gelegt hat, läuft wieder, was vorher lief.

**P7.** „`(score-at s k)` ist `(Some c)` mit dem spätesten Clip `c` von `s`, der an `k` gilt, und `(None)`, wenn keiner gilt.“

**P8.** „`(play s k f :else x)` ist `(f c.what t)` mit dem spätesten Clip `c` von `s`, der an `k` gilt, und t = `k` − `c.at` + `c.from`, und `x`, wo keiner gilt.“

Damit steht Antwort 5 im Programm: `(play hand k spiel :else (play plan k spiel :else 0.0))`. Der Plan darf sich in jedem Tick ändern; was die Hand gelegt hat, liegt in einer eigenen Partitur darüber und bleibt, bis man es wegnimmt.

```fuga
(let [plan (score [(clip 1.0 (seconds 0.0))])
      hand (score [(clip 5.0 (seconds 2.0) :until (Some (seconds 3.0)))])
      f    (fn [x t] (+ x (seconds t)))]
  (play hand k f :else (play plan k f :else 0.0)))
```

gibt bei 1 s 2.0, bei 2 s 5.0, bei 2.5 s 5.5 und bei 3 s 4.0.

**P9.** „In der Blende eines Clips ist `(play …)` `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v = `(f c.what t)` und u dem Anteil seiner Blende wie in C7.“ `fade-out` an einem offenen Clip tut nichts, denn er hat kein Ende; eine Blende von null oder weniger Sekunden ist keine. Hier sind es Werte, die erst im Lauf feststehen; darum gibt es keinen Fehler wie bei [[LINE-20]] und [[LINE-39]].

**P10.** „Der Typ, den `f` und `x` geben, hat `Lerp`; sonst ist das `play` `E-TYP-12`.“ Ob ein Clip blendet, weiß der Prüfer nicht, denn die Partitur entsteht im Lauf. Wer wissen will, *was* gilt, nimmt `score-at`.

**P11.** „`(record s k x)` ist `s`, wenn der späteste Clip von `s` offen ist und `x` hält; sonst endet dieser, wenn er offen ist, an `k`, und ein neuer offener Clip mit `x` beginnt dort.“ Offen heißt: `until` ist `(None)`. Verglichen wird mit `=`, der Typ braucht also `Eq` (sonst `E-TYP-12`); ein Enum hat es von selbst.

```fuga
(let [log (record (prev log (score [])) k look)] …)
```

schreibt eine Show mit: `Ruhe` von 0 bis 1 s, `(Welle 0.5)` von 1 bis 3 s, `(Blitz)` ab 3 s, offen.

**P12.** „Mit `:from t` hat ein neuer Clip an `k` die Zeit `t`, und auch ein offener mit demselben `x` endet, wenn seine Zeit an `k` nicht `t` ist; ohne `:from` beginnt jeder neue bei null.“ So gibt das Abspielen dasselbe wie live, auch wenn derselbe Blitz zweimal hintereinander kommt oder jemand während der Welle am Tempo dreht:

`(play (record s k x :from t) k f …)` ist `(f x t)`, wenn `k` nicht vor dem spätesten Clip liegt.

**P13.** „Liegt `k` vor dem `at` des spätesten Clips von `s`, ist `(record s k x)` `s`.“ Mitschreiben hängt nur hinten an und überschreibt nie, was schon da steht (Antwort 7). Wer eine Stelle neu einspielt, beginnt eine neue Partitur.

**P14.** „Endet der offene Clip an der Stelle, an der er begann, fällt er weg.“ Sonst sammeln sich Clips ohne Dauer, wenn der Kopf steht und jemand umschaltet.

**P15.** „`(Edit A)` ist ein Enum der Bibliothek mit den Fällen `(Insert c)`, `(Remove n)` und `(Replace n c)`, mit `c` vom Typ `(Clip A)` und `n` vom Typ `Int`.“ Ein Griff ist damit ein Wert, den ein Editor, eine Taste, eine andere Island oder ein LLM über MCP an einen Eingang vom Typ `(Events (Edit Look))` schickt.

**P16.** „`(edit s es)` ist `s`, nachdem die Griffe der Liste `es` der Reihe nach gewirkt haben.“ Events nimmt es wie jeder Operator der Bibliothek, der eine Liste nimmt ([[COLL-74]]), in der Folge, in der sie ankommen. Ein Griff gilt damit ab dem Tick, in dem er ankommt, auch an dem Clip, der gerade läuft (Antwort 6).

**P17.** „`(Insert c)` legt `c` unter der nächsten freien Nummer in die Partitur.“ **P18.** „`(Remove n)` nimmt den Clip mit der Nummer `n` weg.“ **P19.** „`(Replace n c)` setzt `c` an die Stelle des Clips mit der Nummer `n`, und die Nummer bleibt.“ **P20.** „Hat kein Clip die Nummer `n`, ändert der Griff nichts.“

Zwei Hände ändern im selben Tick zwei Clips, und beides gilt; ändern sie denselben, gilt der spätere Griff (Antwort 4).

**P21.** „Eine Nummer, die eine Partitur einmal vergeben hat, vergibt sie nicht wieder.“ Sonst träfe ein Griff, der etwas später ankommt, einen fremden Clip. Aus `(score xs)` wird eine neue Partitur, und sie zählt wieder von 0.

**P22.** „Zwei Partituren sind gleich, wenn ihre Clips mit ihren Nummern gleich sind und dieselbe Nummer als nächste frei ist; `=` gibt es, wenn `A` `Eq` hat, und ebenso an zwei Clips.“

**P23.** „Im GPU-Körper gilt eine Partitur wie eine Liste wechselnder Länge.“ Wie eine Animation ([[ANIM-24]]). Gelesen wird sie auf der CPU, und was `play` gibt, geht in den Körper.

**P24.** „`score-at`, `play`, `record` und `edit` sind klein, `score` und `clips` nicht.“ Wie `anim-at` ([[INCR-42]]): Eine Partitur ist dazu da, dass man sie in jedem Tick liest und an ihr schreibt; `check` gibt darum keinen Hinweis. Wie die Engine das schnell macht, sagt die Regel nicht.

**P25.** „`Score`, `Clip`, `Edit`, die Fälle von `Edit` und `clip`, `score`, `clips`, `score-at`, `play`, `record` und `edit` liegen in `time`.“ Wie `Anim` ([[ANIM-25]]). Ein Programm darf eigene Namen so nennen ([[DEFOP-08]]).

## Der Editor

Diese drei stehen in der Entscheidung und werden keine Regel, denn sie sagen nichts über ein Programm:

- **E1.** „Der Editor schreibt dorthin, wo etwas herkommt: Was in einer `Timeline` steht, ändert er im Text, was in einer Partitur steht, mit einem `Edit`.“ (Antwort 8)
- **E2.** „Was `record` geschrieben hat, ändert der Editor nur in einer Kopie.“ (Antwort 7)
- **E3.** „Mit einem Griff übernimmt er eine Partitur in den Text, als Spur aus `Clip` mit einem `fn`.“ (Antwort 8) Das geht, weil `play` die Funktion nennt: Aus `(Welle 0.5)` von 1 bis 3 s wird `(Clip (fn [t] (spiel (Welle 0.5) t)) 0:01 :until 0:03)`.

Wie der Editor aussieht, ist Sache des Termins im Januar.

## Punkte ohne Karte

Wurzeln und Konflikte:

- **C1 und C4** sind Ausnahmen von LINE-30 und LINE-28. Empfohlen und mit Karte 1 gewählt; der Wortlaut der beiden bleibt.
- **P6** weicht von LINE-15 ab: Ein offener Clip einer Partitur endet nicht mit dem nächsten. Grund: Eine Partitur wird aus mehreren Händen geschrieben, und „der nächste“ ist dort oft ein kurzer Einwurf. So hat es auch Beispiel 4 der Vorbereitung gerechnet.
- **P22** gibt `=`, obwohl `Anim` keines hat, denn `changed?` und ein Vergleich zweier Fassungen sind an einer Partitur nützlich.

Kleine Folgen, je mit der empfohlenen Antwort: C3, C7, C8, C9, C10, C11, C12, P2 bis P5, P7, P9, P10, P12, P14, P17 bis P21, P23 bis P25. Gegenprobe zu P12: Ohne `:from` wäre das Mitschreiben kürzer erklärt, aber ein zweiter Blitz direkt nach dem ersten fehlte in der Mitschrift.

Aus der Vorbereitung, als Vorschlag genannt und ohne Widerspruch: Die Zeit zählt in Sekunden ab dem Anfang, die Länge einer Mitschrift hat keine feste Grenze, und mitgeschrieben wird nur, wo es im Programm steht.

## Was nicht dazugehört

- **Töne aus einer Partitur** blenden nicht mit `play`, denn `Audio` hat kein `Lerp`. Mit `score-at` und `audio` spielt man sie ohne Blende. Ein `Lerp` für `Audio` wäre eine eigene, kleine Frage; dann könnte auch `xfade` Musik blenden.
- **Ein neuer Fall im Enum, während eine Partitur in einer Zelle liegt.** Heute hält das Modell dort an (Kasten `shapes` in [[69-swap]]), bei jeder Liste. Das ist eine eigene Frage.
- **In Keys umwandeln** braucht keinen neuen Namen: `fit-anim` ([[ANIM-16]]) nimmt die Werte, die `play` gibt.

## Zusagen

- Gleiches Programm, gleiche Eingänge, gleiche Werte: `record`, `edit`, `play` und `score-at` sind rein. Den Zustand hält das `prev`, das im Programm steht.
- Ein `fn` in einer `Timeline` hat keinen Zustand; der Kopf bleibt das einzige, was sich eine Timeline merkt. Zurückspringen ist damit für jede Spur genau, die nichts Lebendiges liest.
- Reinheit: Was der `fn` liest, liest für den Prüfer die Form, die die Spur liest. An den Stellen, die umgebungsfrei sein müssen, bleibt es also ein Fehler.
