# Die Timeline als Wert: Sätze zum Bauen

Paket „Timeline als Wert“, [Issue #1170](https://github.com/fugator/fugator/issues/1170). Stand: 29.12.2026, geprüft an `main` bei 789c3294. Alle zehn Karten waren beantwortet, bevor dieses Dokument fertig war; ab dem Pull Request kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. In einer `Timeline` darf statt eines Films eine Funktion stehen: `(Clip (fn [t] (ring t)) 0:28 :until 1:10)`. Sie darf Regler und Mikrofon lesen.
2. Eine Partitur ist ein Wert aus Clips. `record` schreibt sie mit, `play` spielt sie, `edit` ändert sie mit einzelnen Griffen. Damit geht Mitschreiben, Vorausplanen und Bearbeiten in einem laufenden Programm.
3. 56 Sätze werden Regeln, 15 zum Clip und 41 zur Partitur. Drei Sätze gelten dem Editor und werden keine.
4. Nichts davon ändert einen entschiedenen Satz im Wortlaut. Zwei bekommen eine Ausnahme, LINE-30 und LINE-28, und einer, PURE-13, gilt zum ersten Mal für etwas, das das Modell rechnet.

## Reihenfolge, anders als sonst

Sonst steht dieses Dokument vor der ersten Karte, und eine Prüfung mit frischem Blick auch (ADR-0043 Satz 4). Diesmal kamen die Karten zuerst: Johannes schrieb am 29.12.2026 um 13:32:29 UTC „Gib mal die TL karten“. Vor sich hatte er eine Vorbereitung vom 27.12. mit acht Fragen und gerechneten Beispielen unter jeder Antwort. Zwei Fragen kamen beim Schreiben dazu, die neunte und die zehnte.

Die Wortlaute unten kannte er bei den Karten nicht. Er sieht sie hier und im Pull Request, und erst sein Merge entscheidet sie. Eine Prüfung mit frischem Blick hat das Dokument danach gegen den entschiedenen Text gehalten: neun zwingende Einwände und sechs weitere. Alle sind hier eingearbeitet; was sich dadurch geändert hat, steht unter „Was die Prüfung geändert hat“.

## Was er gewählt hat

| Karte | Frage | Antwort am 29.12.2026, UTC | Sätze |
| --- | --- | --- | --- |
| 1 | Wie kommt eine gerechnete Spur in die Timeline? | A „Als Clip, wie ein Film“, 13:34:38 | LINE-40, LINE-43, LINE-44, LINE-48 bis LINE-54 |
| 2 | „Darf die Funktion in einem Clip Regler oder Mikrofon lesen?“ | **B** „Ja, auch Live-Werte“, 13:37:08 (empfohlen war A) | LINE-41 |
| 3 | „Soll Fuga einen fertigen Typ für Mitschrift und Plan bekommen?“ | A „Ja, in der Bibliothek“, 13:34:50 | SCORE-01 bis SCORE-27, SCORE-36 bis SCORE-41 |
| 4 | „Wie sollen Editor, Tasten und LLM eine laufende Partitur ändern?“ | A „Mit einzelnen Griffen“, 13:35:03 | SCORE-28 bis SCORE-35 |
| 5 | „Soll dein von Hand gelegter Clip bleiben, wenn der Plan neu gerechnet wird?“ | A „Ja, er bleibt“, 13:35:41 | ein Muster mit zwei Partituren, SCORE-12 |
| 6 | „Wann soll eine Änderung an dem Clip gelten, der gerade läuft?“ | A „Sofort“, 13:35:47 | folgt aus SCORE-29 |
| 7 | „Darf man ändern, was schon gespielt und mitgeschrieben ist?“ | A „Nur in einer Kopie“, 13:36:37 | SCORE-18, E2 |
| 8 | „Wohin soll der Editor schreiben, wenn du etwas ziehst?“ | A „Dorthin, wo es herkommt“, 13:37:17 | E1, E3 |
| 9 | „Was gibt eine gerechnete Licht-Spur an Stellen, an denen kein Clip liegt?“ | A „Den Wert, den du dazuschreibst“, 13:44:08 | LINE-45 bis LINE-47, SCORE-13 |
| 10 | „Du legst einen kurzen Blitz auf eine laufende Ruhe. Was läuft danach?“ | A „Die Ruhe läuft weiter“, 14:10:34 | SCORE-10 |

## Worum es geht

**Auftrag.** Johannes am 26.12.2026, 20:25:43 UTC: „Was wenn ... Und das ist eigentlich richtig spannend ... Die einzelnen Traks pure Funktionen sind ... Bzw. Die Tracks von z.b. einer Statemachine dynamisch erzeugt werden“. Um 20:33:05 UTC: „So etwas könnte auch wieder eine Funktion sein ... Es sollte beides gehen ... Mitschreiben was passiert ist ... Das ist mega stark .. weil dann bearbeitbar .. abspielbar ... Aber warum nicht auch in die Zukunft vorausplanen ... Also eigentlich sollte von überall dynamisch editierbar triggerbar etc. sein“. Um 20:36:21 UTC: „Keys und Clips braucht es trotzdem .. denk ich ...“.

**Was entschieden ist** und hier nicht zur Wahl steht:

- „Funktionen sind Programm, keine Daten“ (`kern.md` 3 Nr. 4). Eine Funktion steht nie in einem Wert, wohl aber „in einem Eintrag einer Deklaration“ (FN-05). Darum steht in der geschriebenen Timeline die Funktion selbst und in der Partitur nur, *was* zu spielen ist: ein Name mit Zahlen, etwa `(Welle 0.5)`.
- „Ein `fn` in einer Deklaration liest im Kontext dessen, der die Deklaration auswertet (Punkt 9)“ (FN-25).
- „Was in einem Ausdruck oder Delegate einer Deklaration nicht rein ist, ist `E-REIN-03`“ (PURE-13), und „Ein `fn` definiert keinen Zustand und sendet nicht“ (FN-02).
- Die Timeline mit `Key` und `Clip` bleibt, wie sie ist (LINE-01 bis LINE-39, ADR-0145).
- „Alle Werte der `Key` eines `Track` sind umgebungsfrei“ (LINE-08). Das gilt den `Key`. Von einem `Clip` sagt es kein Satz; Antwort 2 stößt also an nichts.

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
        log   (record (prev log (score Look)) k look :from (state-time look))   ; mitschreiben
        hand  (edit (prev hand (score Look)) griffe)                            ; bearbeiten, von überall
        licht (play hand k spiel :else (spiel look (state-time look)))]         ; die Hand liegt über dem Spiel
    …))
```

Heute braucht dasselbe einen eigenen Record und rund zwölf Zeilen zum Lesen, Beenden und Ändern.

## Der gerechnete Clip

- **LINE-40.** „An der Stelle der Quelle eines `Clip` darf ein `fn` mit einem Parameter stehen; er bekommt die Zeit der Quelle als `Duration`.“
- **LINE-41.** „Der `fn` eines `Clip` liest, was ein `fn` im Tick lesen darf, und er liest es dort, wo `track`, `texture` oder `audio` die Spur liest.“
- **LINE-42.** „Der `fn` eines `Clip` rechnet nur, wenn sein `Clip` an `k` gilt und sein Wert in das eingeht, was die Form gibt.“
- **LINE-43.** „`track` liest auch eine Spur aus `Clip`, deren Quellen alle ein `fn` sind.“
- **LINE-44.** „Über einer solchen Spur ist `(track t.s k :else x)` der Wert des `fn`, dessen `Clip` an `k` gilt, bei mehreren der des späteren im Text.“
- **LINE-45.** „Gilt an `k` kein `Clip` einer solchen Spur, ist `(track t.s k :else x)` `x`.“
- **LINE-46.** „Fehlt `:else` an einem `track` über einer solchen Spur, ist es `E-AUFRUF-01`.“
- **LINE-47.** „Was hinter diesem `:else` steht, rechnet in jedem Tick, und fehlt sein Wert, fehlt der der Form.“
- **LINE-48.** „In der Blende eines solchen `Clip` ist der Wert `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v dem Wert seines `fn` und u dem Anteil aus [[LINE-34]], wo beide laufen dem Produkt der beiden.“
- **LINE-49.** „Alle `fn` einer Spur, die `track` liest, und jeder Wert hinter `:else` an ihr haben einen Typ.“
- **LINE-50.** „Blendet ein `Clip` einer Spur, die `track` liest, und hat ihr Typ kein `Lerp`, ist es `E-TYP-12`.“
- **LINE-51.** „An `texture` gibt der `fn` eines `Clip` ein Raster aus `Color` mit zwei Dimensionen in der Bezugsgröße der Island.“
- **LINE-52.** „An `audio` gibt der `fn` eines `Clip` den Typ, den `audio` dort hat.“
- **LINE-53.** „Liest der `fn` eines `Clip` die Spur, in der er steht, auch über einen Operator oder eine andere Spur, ist es `E-KAUSAL-01`.“
- **LINE-54.** „Was im `fn` eines `Clip` nach seiner Stelle im Text zählt, wie `random`, `new-id` und ein Ton, zählt je Form, die die Spur liest, und je `Clip` für sich.“

„Solche Spur“ ist überall die aus LINE-43. Beispiele, von Hand gerechnet:

```fuga
(Timeline stueck (Track licht (Clip (fn [t] (* 0.5 (seconds t))) 0:02)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

gibt 0.5 · 3 = 1.5, und mit `:from 1.0` gibt es 2.0.

```fuga
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:00) (Clip (fn [t] 3.0) 0:04 :until 0:10 :fade-in 2.0 :fade-out 2.0)))
```

gibt mit `:else 0.0` bei 5 s (lerp 1.0 3.0 0.5) = 2.0, bei 7 s 3.0 und bei 9 s (lerp 0.0 3.0 0.5) = 1.5, denn der erste Clip endet mit der Blende des zweiten (LINE-15).

Liest der `fn` einen Regler, ist dieselbe Stelle nach einem Sprung zurück vielleicht anders, und eine Vorschau kennt nur den Regler von jetzt. Das ist der Preis von Antwort 2; die Karte hat ihn genannt.

## Die Partitur

### Was sie ist

- **SCORE-01.** „Eine Partitur ist ein unveränderlicher Wert aus Clips.“
- **SCORE-02.** „Der Typ einer Partitur nennt, was ihre Clips tragen: `(Score A)`.“
- **SCORE-03.** „Ein Clip einer Partitur ist ein Record der Bibliothek vom Typ `(Clip A)` mit den Feldern `nr`, ein `Int`, `what` vom Typ `A`, `at`, `until`, eine `(Option Duration)`, `from`, `fade-in` und `fade-out`; die übrigen sind `Duration`.“
- **SCORE-04.** „`(clip x a)` ist ein Clip mit `what` = `x` und `at` = `a`; `:until`, `:from`, `:fade-in` und `:fade-out` setzen die Felder dieses Namens.“
- **SCORE-05.** „Ohne diese Angaben sind an einem `(clip x a)` `until` `(None)` und `from`, `fade-in` und `fade-out` null Sekunden; sein `nr` ist -1.“
- **SCORE-06.** „`(score xs)` ist die Partitur aus den Clips der Liste `xs`; sie bekommen darin die Nummern 0, 1, 2 und so fort in der Folge der Liste.“
- **SCORE-07.** „`(score A)` mit einem Typ `A` ist die leere Partitur vom Typ `(Score A)`.“

### Lesen und spielen

- **SCORE-08.** „`(clips s)` ist die Liste der Clips von `s`, geordnet nach `at` und bei gleichem `at` nach `nr`.“
- **SCORE-09.** „Von zwei Clips einer Partitur ist der spätere, der in `(clips s)` weiter hinten steht.“
- **SCORE-10.** „Ein Clip einer Partitur gilt an `k`, wenn `k` nicht vor seinem `at` und vor seinem `until` liegt; ist `until` `(None)`, endet er nicht.“
- **SCORE-11.** „`(score-at s k)` ist `(Some c)` mit dem spätesten Clip `c` von `s`, der an `k` gilt, und `(None)`, wenn keiner gilt.“
- **SCORE-12.** „`(play s k f :else x)` ist `(f c.what t)` mit dem spätesten Clip `c` von `s`, der an `k` gilt, und t = `k` − `c.at` + `c.from`.“
- **SCORE-13.** „Gilt an `k` kein Clip von `s`, ist `(play s k f :else x)` `x`.“
- **SCORE-14.** „In der Blende eines Clips ist `(play s k f :else x)` `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v = `(f c.what t)` und u dem Anteil seiner Blende, wo beide laufen dem Produkt der beiden.“
- **SCORE-15.** „Beim Einblenden ist der Anteil (k − at) / fade-in, solange der kleiner als 1 ist, beim Ausblenden (until − k) / fade-out ebenso; eine Blende von null oder weniger Sekunden und ein `fade-out` an einem offenen Clip sind keine.“
- **SCORE-16.** „Hat der Typ, den `f` und `x` geben, kein `Lerp`, ist das `play` `E-TYP-12`.“

In der geschriebenen Spur endet ein Clip ohne `:until` mit dem nächsten (LINE-15). In der Partitur liegt er offen darunter: Endet ein Blitz, den die Hand gelegt hat, läuft wieder, was vorher lief (Antwort 10).

Antwort 5 steht als Muster im Programm: `(play hand k spiel :else (play plan k spiel :else 0.0))`. Der Plan darf sich in jedem Tick ändern; was die Hand gelegt hat, liegt in einer eigenen Partitur darüber und bleibt, bis man es wegnimmt.

```fuga
(let [plan (score [(clip 1.0 (seconds 0.0))])
      hand (score [(clip 5.0 (seconds 2.0) :until (Some (seconds 3.0)))])
      f    (fn [x t] (+ x (seconds t)))]
  (play hand k f :else (play plan k f :else 0.0)))
```

gibt bei 1 s 2.0, bei 2 s 5.0, bei 2.5 s 5.5 und bei 3 s 4.0.

### Mitschreiben

- **SCORE-17.** „Der Stand einer Partitur ist die Stelle, an der `record` zuletzt in sie geschrieben hat; eine, in die es nie geschrieben hat, hat keinen.“
- **SCORE-18.** „Liegt `k` vor dem Stand von `s` oder vor dem `at` ihres spätesten Clips, ist `(record s k x)` `s`.“
- **SCORE-19.** „Sonst ist `k` der Stand von `(record s k x)`.“
- **SCORE-20.** „Ist der späteste Clip von `s` dann offen und hält er `x`, hat `(record s k x)` die Clips von `s`.“
- **SCORE-21.** „Sonst beginnt in `(record s k x)` an `k` ein neuer offener Clip mit `x` unter der nächsten freien Nummer.“
- **SCORE-22.** „Ist der späteste Clip von `s` dabei offen, endet er an `k`.“
- **SCORE-23.** „Ein neuer Clip von `(record s k x :from t)` hat an `k` die Zeit `t`, einer ohne `:from` null Sekunden.“
- **SCORE-24.** „Mit `:from t` beginnt auch dann ein neuer Clip, wenn der offene `x` hält und seine Zeit an `k` nicht `t` ist.“
- **SCORE-25.** „Endet der offene Clip dabei an der Stelle, an der er begann, fällt er weg.“
- **SCORE-26.** „Ist eine Zahl in `x` nicht endlich, ist `(record s k x)` `s`.“
- **SCORE-27.** „`record` vergleicht `x` mit `=`; gibt es das an seinem Typ nicht, ist es `E-TYP-12`.“

So gibt das Abspielen dasselbe wie live, auch wenn derselbe Blitz zweimal hintereinander kommt oder jemand während der Welle am Tempo dreht: `(play (record s k x :from t) k f …)` ist `(f x t)`, wenn `k` nicht vor dem Stand und nicht vor dem spätesten Clip liegt und kein Clip dort blendet.

Eine Folge, die man kennen muss: Ein Clip, den jemand für später in *dieselbe* Partitur legt, hält das Mitschreiben an, bis der Kopf dort ist. Plan und Mitschrift gehören darum in zwei Partituren.

### Bearbeiten

- **SCORE-28.** „`(Edit A)` ist ein Enum der Bibliothek mit den Fällen `(Insert c)`, `(Remove n)` und `(Replace n c)`, mit `c` vom Typ `(Clip A)` und `n` vom Typ `Int`.“
- **SCORE-29.** „`(edit s es)` ist `s`, nachdem die Griffe der Liste `es` der Reihe nach gewirkt haben.“
- **SCORE-30.** „`(Insert c)` legt `c` unter der nächsten freien Nummer in die Partitur.“
- **SCORE-31.** „`(Remove n)` nimmt den Clip mit der Nummer `n` aus der Partitur.“
- **SCORE-32.** „`(Replace n c)` setzt `c` an die Stelle des Clips mit der Nummer `n`, und die Nummer bleibt.“
- **SCORE-33.** „Hat kein Clip der Partitur die Nummer `n`, ändern `(Remove n)` und `(Replace n c)` nichts.“
- **SCORE-34.** „Eine Nummer, die eine Partitur einmal vergeben hat, vergibt sie nicht wieder.“
- **SCORE-35.** „`edit` ändert den Stand einer Partitur nicht.“

Zwei Hände ändern im selben Tick zwei Clips, und beides gilt; ändern sie denselben, gilt der spätere Griff.

### Der Rest

- **SCORE-36.** „Eine Partitur hat kein `=`.“
- **SCORE-37.** „`=` gibt es an zwei Clips einer Partitur und an zwei Griffen, wenn es eines an dem gibt, was sie tragen.“
- **SCORE-38.** „Im GPU-Körper gilt eine Partitur wie eine Liste wechselnder Länge.“
- **SCORE-39.** „`score-at`, `play` und `record` sind klein, `score`, `clips` und `edit` nicht.“
- **SCORE-40.** „`Score`, `Clip`, `Edit`, die Fälle von `Edit` und `clip`, `score`, `clips`, `score-at`, `play`, `record` und `edit` liegen in `time`.“
- **SCORE-41.** „Was eine Zelle an einer Partitur nicht annimmt, sucht sie je Clip nach seiner Nummer.“

## Der Editor

Diese drei stehen in der Entscheidung und werden keine Regel, denn sie sagen nichts über ein Programm:

- **E1.** „Der Editor schreibt dorthin, wo etwas herkommt: Was in einer `Timeline` steht, ändert er im Text, was in einer Partitur steht, mit einem `Edit`.“ (Antwort 8)
- **E2.** „Was `record` geschrieben hat, ändert der Editor nur in einer Kopie.“ (Antwort 7)
- **E3.** „Mit einem Griff übernimmt er eine Partitur in den Text, als Spur aus `Clip` mit einem `fn`, die an jeder Stelle dasselbe gibt wie das `play`, das sie spielt.“ (Antwort 8) Aus `(Welle 0.5)` von 1 bis 3 s wird `(Clip (fn [t] (spiel (Welle 0.5) t)) 0:01 :until 0:03)`. Weil ein offener Clip in der Spur anders endet als in der Partitur, teilt er offene Clips dabei auf.

Wie der Editor aussieht, ist Sache des Termins im Januar.

## Punkte ohne Karte

Wurzeln und Konflikte, je mit der empfohlenen Antwort:

- **LINE-40 und LINE-43** sind Ausnahmen von LINE-30 und LINE-28. Der Wortlaut der beiden bleibt.
- **LINE-41 mit PURE-13.** Zustand im `fn` eines Clips bekommt zwei Codes, `E-REIN-01` wie jeder `fn` und `E-REIN-03`, weil er in einer Deklaration steht. So verlangt es PURE-09.
- **SCORE-10** weicht von LINE-15 ab. Dafür gab es Karte 10.
- **SCORE-17 bis SCORE-19, der Stand.** Eine Partitur merkt sich, bis wohin `record` geschrieben hat. Ohne das überschriebe ein Sprung zurück mitten in einem langen Clip die Mitschrift, gegen Antwort 7.
- **SCORE-36.** Kein `=` an einer Partitur, wie an `Anim`. Vergleichen kann man `(clips s)`.
- **SCORE-39** ist wie INCR-42 eine Ausnahme vom Wortlaut von INCR-15: Lesen und Mitschreiben gilt als klein, damit `check` nicht in jeder Show warnt.

Kleine Folgen, je mit der empfohlenen Antwort: LINE-42, LINE-44, LINE-46 bis LINE-54, SCORE-02 bis SCORE-09, SCORE-11 bis SCORE-16, SCORE-20 bis SCORE-27, SCORE-30 bis SCORE-35, SCORE-37, SCORE-38, SCORE-40 und SCORE-41.

Gegenprobe zu SCORE-23 und SCORE-24: Ohne `:from` wäre das Mitschreiben kürzer erklärt, aber ein zweiter Blitz direkt nach dem ersten fehlte in der Mitschrift. Gegenprobe zu LINE-50 und SCORE-16: Statt eines Fehlers könnte eine Blende, die nicht geht, still springen. `xfade` tut das nicht (FADE-20).

Aus der Vorbereitung, als Vorschlag genannt und ohne Widerspruch: Die Zeit zählt in Sekunden ab dem Anfang, die Länge einer Mitschrift hat keine feste Grenze, und mitgeschrieben wird nur, wo es im Programm steht.

## Was die Prüfung geändert hat

- Der Stand (SCORE-17 bis SCORE-19, SCORE-35) kam dazu; vorher zählte nur der Anfang des spätesten Clips.
- Eine kaputte Zahl schreibt `record` nicht mit (SCORE-26), und eine Zelle sucht nach der Nummer des Clips (SCORE-41).
- `(score Look)` für die leere Partitur (SCORE-07); mit `(score [])` hinter `prev` weiß niemand den Typ (`E-TYP-01`).
- Fehlt `:else`, ist es `E-AUFRUF-01` wie an jedem Aufruf, nicht `E-FORM-03`; was hinter `:else` steht, rechnet immer (LINE-47).
- `=` an Partituren entfiel (SCORE-36).
- Eine andere Größe an `texture` scheitert im Lauf (RASTER-24).
- Karte 10 kam dazu, und aus manchem Satz mit zwei Aussagen wurden zwei.

## Was nicht dazugehört

- **Töne aus einer Partitur** blenden nicht mit `play`, denn `Audio` hat kein `Lerp`. Mit `score-at` und `audio` spielt man sie ohne Blende. Ein `Lerp` für `Audio` wäre eine eigene, kleine Frage; dann könnte auch `xfade` Musik blenden.
- **Ein neuer Fall im Enum, während eine Partitur in einer Zelle liegt.** Heute hält das Modell dort an (Kasten `shapes` in 69-swap), bei jeder Liste. Das ist eine eigene Frage.
- **In Keys umwandeln** braucht keinen neuen Namen: `fit-anim` (ANIM-16) nimmt die Werte, die `play` gibt.
- **Die Engine.** Sie kennt beides noch nicht und hält daran an, bis eigene Issues es bauen.

## Zusagen

- Gleiches Programm, gleiche Eingänge, gleiche Werte: `record`, `edit`, `play` und `score-at` sind rein. Den Zustand hält das `prev`, das im Programm steht.
- Ein `fn` in einer `Timeline` hat keinen Zustand; der Kopf bleibt das einzige, was sich eine Timeline merkt. Zurückspringen ist damit für jede Spur genau, die nichts Lebendiges liest.
- Reinheit: Was der `fn` liest, liest für den Prüfer die Form, die die Spur liest. An den Stellen, die umgebungsfrei sein müssen, bleibt es also ein Fehler.

## Nachtrag 1, 29.12.2026, 15:06 UTC

Der Pull Request wurde mit frischem Blick durchgesehen: 22 Einwände, sieben davon zwingend. An den zehn Antworten ändert keiner etwas. Wo dieser Nachtrag einem Satz oben widerspricht, gilt der Nachtrag.

**Sätze, die jetzt anders lauten:**

- **LINE-48.** „Ist der im Text späteste `Clip` einer solchen Spur, der an `k` gilt, in seiner Blende, ist `(track t.s k :else x)` `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v dem Wert seines `fn` und u dem Anteil aus [[LINE-34]], wo beide laufen dem Produkt der beiden.“ Vorher stand da nicht, dass ein `Clip`, der ganz darüber liegt, die Blende darunter verdeckt.
- **SCORE-14.** „Ist der späteste Clip `c` von `s`, der an `k` gilt, in einer Blende, ist `(play s k f :else x)` `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v = `(f c.what t)` und u dem Anteil seiner Blende, wo beide laufen dem Produkt der beiden.“ Aus demselben Grund.
- **SCORE-15.** „Beim Einblenden ist der Anteil (k − at) / fade-in, solange das kleiner als 1 ist, beim Ausblenden (until − k) / fade-out ebenso, je einmal gerundet; eine Blende von null oder weniger Sekunden und ein `fade-out` an einem offenen Clip sind keine.“ Neu ist nur „je einmal gerundet“.
- **SCORE-19.** „Sonst ist `k` der Stand von `(record s k x)`, außer wo [[SCORE-26]] gilt.“ Ohne den zweiten Teil widersprachen sich die beiden.
- **SCORE-24.** „Mit `:from t` beginnt auch dann ein neuer Clip, wenn der offene `x` hält und seine Zeit an `k` um mindestens eine Millisekunde von `t` abweicht.“ Vorher musste die Zeit genau stimmen. Die Zeit eines Zustands, der nach 0,1 s wechselt, weicht aber um weniger als eine Milliardstel Sekunde ab, und die Mitschrift bekam einen Clip, der einen Tick lang war. Das Programm unter „Ein ganzer Abend“ hätte das gezeigt.
- **LINE-55**, neu. „Die Aufrufstelle eines Aufrufs im `fn` eines `Clip` ist die der Form, die die Spur liest, dahinter `/clip:n` mit der Nummer n des `Clip` in seiner Spur, ab 0, und dahinter der Weg im `fn`; `track`, `texture` und `audio` über einer Spur sind dabei eine Art.“ LINE-54 sagte nur, dass jeder Leser für sich würfelt, und nicht, mit welcher Stelle. Im Modell verschob ein `random` in einem `Clip` darum die Würfe neben der Form.
- **E3.** „Mit einem Befehl übernimmt er eine Partitur in den Text, als Spur aus `Clip` mit einem `fn`, die an jeder Stelle dasselbe gibt wie das `play`, das sie spielt, soweit dessen Funktion nur liest, was auch eine `Timeline` sieht.“ „Griff“ heißt in diesem Dokument sonst ein `Edit`.

**Was man merkt und oben fehlte:**

- In einem `Loop` springt der Kopf in jeder Runde zurück. Nach der ersten Runde schreibt `record` darum nur noch am Ende des Kreises, und was dazwischen läuft, fehlt in der Mitschrift. Wer es haben will, gibt `record` eine Stelle, die nur vorwärts läuft. Es folgt aus Antwort 7 und SCORE-18.
- Läuft die Zeit hinter `:from` nicht im Schritt mit `k`, beginnt in jedem Tick ein Clip (SCORE-24).
- Zwei Raster, deren Größen im Text verschieden sind, sind an `play` und an einer Spur, die blendet, `E-GROESSE-01` (RASTER-22).

**Richtigstellungen:**

- Es sind 57 Sätze, 16 zum Clip und 41 zur Partitur.
- „Zwei bekommen eine Ausnahme“ unter „Kurz“ ist zu wenig. Es sind vier: LINE-30 (durch LINE-40), LINE-28 (durch LINE-43), INCR-15 (durch SCORE-39) und FINITE-11 (durch SCORE-41: In einer Partitur gehört ein Clip zu seiner Nummer, nicht zu seinem Platz).
- Eine erste Fassung dieses Dokuments mit 37 Sätzen war um 13:46:26 UTC fertig, nach Karte 9 und vor Karte 10. Ihr Satz P6 gab schon die Antwort, die Karte 10 dann bekam. Nach der Prüfung und nach Karte 10 wurde sie ganz durch diese Fassung ersetzt statt durch einen Nachtrag; das weicht von ADR-0043 Satz 5 ab. Johannes hatte die erste Fassung nicht vor sich. Sie steht im ersten Commit des Zweigs (4f60e38), und was sich geändert hat, steht unter „Was die Prüfung geändert hat“.
- Sechs Karten (1, 3, 4, 5, 6 und 7) kamen zugleich, Karte 2 nach der Antwort auf 1 und Karte 8 nach der auf 7. AGENTS.md Regel 14 will eine nach der anderen.
- Die Vorbereitung liegt als Claude Doc bei Johannes und nicht im Repository. Was jede Antwort an einem Programm ergibt, auch jede nicht gewählte, steht nur dort; ADR-0043 Satz 4 will es hier.
- Unter „Auftrag“ sind seine Worte gekürzt. Ganz stehen sie in ADR-0195.
