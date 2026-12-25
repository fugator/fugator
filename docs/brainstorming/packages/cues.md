# Cues, Presets und die Tasten am Pult: Fragen zum Entscheiden

Paket Cues, [Issue #738](https://github.com/fugator/fugator/issues/738). Stand vor der ersten Karte: 24.12.2026, geprüft am gemeinsamen Zweig von Pull Request 728 (2cdd25e1), der vor dem Bau auf `main` kommt. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket bringt die Show ins Modell, so weit deine Szenarien sie benutzen: `Presets`, `Cues` mit `:recall`, `:set`, `:fade`, `:do` und `:then`, `Bindings` mit `midi-cc` und `key` und die Aktionen `Go`, `Send` und `Panic`.

   ```fuga
   (Presets Looks
     (Preset calm  {wobble 0.0 hue 0.0})
     (Preset storm {wobble 0.8 hue 0.1}))
   (Cues Main
     (Cue 1 "Einlass" :recall calm)
     (Cue 2 "Sturm"   :recall storm :fade 8))
   (Bindings Desk
     (Bind (midi-cc 1)  wobble)
     (Bind (key :space) (Go Main)))
   ```

2. Alles ruht auf einem Bild: **Ein Cue ist eine Hand an den Fadern.** Jedes Control hat einen Fader, und es gilt, wer ihn zuletzt bewegt hat, ein Mensch oder ein Cue. Mit `:fade` bewegt der Cue ihn langsam.
3. Zehn Punkte bekommen eine Karte, jeder an einer deiner Shows: ob man am Anfang einmal Go drückt (K1), wer gewinnt, wenn du am Regler warst (K2), was ein Regler tut, der woanders steht als der Wert (K3), ob die Leinwand geleert wird, wenn du den Cue abbrichst (K4), was Escape tut (K5), wie schnell ein Look nachkommt, den du live änderst (K6), wann eine Szene wechselt, die niemand blendet (K7), was ein Go mitten in einer Blende tut (K8) und eines nach dem letzten Cue (K9), und was bleibt, wenn du den Cue löschst, der gerade steht (K10). Überall empfehle ich A.
4. Ohne Karte entscheidet dein Merge sechs Wurzeln und Konflikte, elf kleine Fragen und sieben Folgerungen. 61 kurze Sätze kommen neu dazu.
5. SZ-01 hält danach nur noch an drei Bildern, die keine Datei erklärt (`intro-bild`, `drop-bild`, `break-bild`). Der Bau schreibt sie dazu, und das Modell rechnet die Show von Anfang bis Ende. In SZ-16 und SZ-17 fällt alles weg, was am Pult hing.

## Worum es geht

**Umfang.** Was `SZ-01`, `SZ-16` und `SZ-17` mit der Show tun, und die Sätze dazu, die B2 und W9 „nach NK“ gegeben haben: was mit einer laufenden Blende geschieht, deren Ziel sich ändert (K6), was mit einer Liste, deren aktiver Cue gelöscht wird (K10), und wie ein Enum-Control seine Gewichte liefert (W2, K7).

**Grenze.**

| Was | Wohin |
| --- | --- |
| Playbacks mit Prioritäten, `Release`, `Park`, `Blind`, `Store`, `:combine`, `:limit`, Gruppen, Modulatoren mit `:start` und `:stop`; Rechte: wer ein Control mit `:owner` bewegen darf | ein späteres Paket der Show. Kein Szenario braucht sie; `09`, `30` und das Projekt tun es. `:owner` ändert weiter nichts am Rechnen ([[SRC-18]]) |
| `Back`, `Undo GO`, `Skip`, Vorlauf und Nachlauf, ein Cue, der den nächsten von selbst auslöst | ebenso. Zurück geht mit `(Go Main :cue 1)` |
| Eine Timeline oder ein Programm, das einen Cue auslöst: `(send (Go Main) -> show)` | ein späteres Paket, wenn Pull Request 547 (Timeline und Zustände) auf `main` ist. Auch der lässt offen, „wer gewinnt, wenn Timeline und Mensch denselben Regler bewegen (NK)“ |
| Knöpfe und Pads: `midi-note`, OSC und Touch in `Bind`; mehrere Aktionen an einer Taste; ein Lernmodus | kommt mit dem Pult, nach denselben Sätzen |
| Ein Gerät mit eigenem Protokoll, wie der Projektor in `13` (`(Send beamer (PowerOn))`) | die Art fehlt noch; `Send` an `OscOut` und `MidiOut` geht schon (P6) |
| Was `Output` und `:role :performer` sonst heißen | das Paket mit den Fenstern. Hier zählt nur, dass Panic Julias Display hell lässt (N49); bis dahin hält das Modell an `:role` |
| Wie das Pult aussieht: `Panel`, `CueList`, die Vorschau des nächsten Cue | Oberfläche, nicht Sprache |
| Umnummerieren mit `:was` | mit dem Plan des Swaps (B2 Regeln 5 und 6) |
| Wann `:on-cue` eine Datei lädt ([[FILE-40]]) | bleibt, wie es ist: Ein Drehbuch schreibt, wann der Inhalt da ist |

**Stand.** Das Modell hält an `Presets`, `Cues` und `Bindings` im Kasten `library`. Ein Drehbuch schreibt heute selbst, was ein Cue täte, als Zeile für einen Fader oder einen Eingang ([[72-sources]]); Gewichte aus der Show hält es im Kasten `show-engine` offen ([[63-transitions]]).

**Womit ich gerechnet habe.** Mit einem kleinen Programm, das nur die Sätze unten kennt: `show` mit 120 Hz, dazu ein Leser wie `main` mit 60 Hz. An `:slew` gibt es dieselben Zahlen wie das Modell ([[SRC-14]]). Alle Zahlen sind auf drei Stellen gerundet. In den Beispielen heißt `;; @ k`: nach k/120 Sekunden; was dort geschieht, sieht `main` im ersten Tick danach, bei k = 2 in Tick 2, bei k = 4 in Tick 3 ([[ISLAND-03]]). `(Go Main)` in einer solchen Zeile ist ein Druck am Pult (T1).

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus (ADR-0079). Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es.

**Zusagen.** Ein Go, ein Regler und eine Taste sind Eingänge der Island `show` wie heute ein Fader; ein Tick bleibt wiederholbar ([[ZS-10]]). Was `show` sich merkt (der aktive Cue jeder Liste, wo jeder Fader steht, jede laufende Blende mit Anfang und Ziel, was hinter `:then` wartet, ob Panic an ist), ist nach B2 Zustand, „exakt“ und geht über einen Swap mit ([[ZS-26]], N51); eine Liste, die eine Fassung neu bringt, beginnt ohne aktiven Cue ([[ZS-27]]). Dass ein Enum-Control in der Blende in jedem Tick neue Gewichte liefert, muss das inkrementelle Rechnen sehen ([[ZS-30]]): Ein `xfade` darüber steht in dieser Zeit nicht.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Steht am Anfang schon Cue 1? | **K1** | `SZ-17`, `SZ-01`, `SZ-16` | A: Der erste Druck auf Leertaste lässt in SZ-17 den Wald wachsen. B: Er löst schon „Wind“ aus, und der Wald kommt nie; dafür spart man in SZ-01 und SZ-16 den Druck vor Beginn | keiner |
| F2 Du warst am Regler, dann kommt ein Cue | **K2** | `SZ-16` | A: Der Sturm nimmt Wobble mit auf 0,8. B: Wobble bleibt, wo deine Hand es ließ, bis du es freigibst | B2 Regel 2 zählt „Live-Griffe“ und „Programmer pro Person“ zum Zustand und sagt nicht, wer gewinnt |
| F3 Der Regler steht woanders als der Wert | **K3** | `SZ-16` | A: Der Wert geht zum Regler. B: Der Regler tut nichts, bis er am Wert vorbeikommt | keiner |
| F4 Cue 3 abgebrochen: Wird die Leinwand trotzdem geleert? | **K4** | `SZ-16` | A: Julias Bild bleibt. B: Es ist nach 20 Sekunden weg | B2 Regel 2 nennt „wartende Folge-Aktionen“ als Zustand und sagt nicht, wann sie entfallen |
| F5 Was tut Escape? | **K5** | `SZ-16`, `SZ-17` | A: Die Wand ist schwarz, und nichts läuft weg. B: Das Bild bleibt, nur die Cue-Liste hält an. C: zurück zu Cue 1 | keiner |
| F6 Du änderst live den Look, der gerade steht | **K6** | `SZ-16` | A: Das Bild geht in einer halben Sekunde mit. B: Es springt. C: Es braucht so lange wie der Cue, hier acht Sekunden | B2 Regel 2: „**Der Übergang morpht** … es springt nichts“, ohne Dauer; B widerspricht ihm |
| F7 Wann wechselt eine Szene, die niemand nach Gewichten blendet? | **K7** | Projekt `show.fuga` | A: beim Go. B: in der Mitte der Blende, vier Sekunden später. C: am Ende | W9 Regel 2: „springt weiter nach `:snap`“, ohne zu sagen, wann das ist |
| F8 Go, während die Blende noch läuft | **K8** | `SZ-01` | A: Der nächste Cue beginnt sofort. B: Der Druck zählt nicht | keiner |
| F9 Go nach dem letzten Cue | **K9** | `SZ-17` | A: Es geschieht nichts. B: Der Wald wächst von vorn | keiner |
| F10 Du löschst den Cue, der gerade steht | **K10** | `SZ-16` | A: Das Bild bleibt. B: Es geht zurück zu Cue 1 | B2 gibt es „nach NK“ |
| W1 bis W6 | keine | | was entschiedener Text beantwortet oder wo er sich ändert | jeweils genannt |
| P1 bis P11, T1, Z1 bis Z7 | keine | | kleine Fragen und Folgerungen | |

## Fragen mit Karte

### F1 Steht am Anfang schon Cue 1? (K1)

**Warum es offen ist.** Die Szenarien sind sich nicht einig. In `SZ-17` ist die erste Leertaste Cue 1: „1 „Wald“ | Leertaste | Die Bäume und das Gras entstehen Strich für Strich“. In `SZ-16` steht um 0:00 schon „Cue 1 „Einlass““, und die erste Leertaste bei 1:00 ist Cue 2. `SZ-01` beginnt ebenso im Intro, und die erste Eingabe ist Cue 2.

**Antworten.**

- **A (Empfehlung) Am Anfang steht noch kein Cue.** Jedes Control steht auf seinem `:default`; das erste Go ist Cue 1.
- **B Cue 1 steht von Anfang an.** Seine Werte gelten sofort, seine Aktionen laufen nicht, denn die werden nach B2 „nur durch ein Bedien-Event scharf“. Das erste Go ist Cue 2.

**An den Programmen.**

```fuga
(Control wobble :default 0.0 :range [0 1])
(Cues Main
  (Cue 1 "Einlass" :set {wobble 0.25})
  (Cue 2 "Sturm"   :set {wobble 0.75}))
(control wobble)
;; @ 2 (Go Main)
```

| | `main` in den Ticks 0 bis 4 | `SZ-17` | `SZ-16`, `SZ-01` |
| --- | --- | --- | --- |
| A | 0.0 0.0 0.25 0.25 0.25 | Leertaste: Der Wald wächst | Vor Beginn einmal Leertaste. Vergisst man sie, sieht man nichts davon, denn Cue 1 setzt dort nur, was ohnehin gilt; der Druck bei 1:00 ist dann aber Cue 1 statt Sturm |
| B | 0.0 0.25 0.75 0.75 0.75 | Leertaste: Der Wind weht, aber es gibt keinen Wald. `Los "wald"` kommt nie, außer man setzt einen leeren Cue 0 davor | wie auf den Seiten der Szenarien, ohne Druck |

**Grund für A.** Unter B hat Cue 1 Aktionen, die nie laufen, und das merkt man erst vor Publikum. A ist auch, was man von QLab kennt: Der erste Cue steht bereit, und ein Druck startet ihn.

**Gegenposition.** Wer nur Werte in den Cues hat, drückt unter A einmal mehr, und wer es vergisst, ist die ganze Show einen Cue zurück.

**Sätze:** N14; unter B „Beim Start ist der erste Cue jeder Liste aktiv; seine Aktionen laufen nicht.“

### F2 Du warst am Regler, dann kommt ein Cue (K2)

**Warum es offen ist.** In `SZ-16` schiebst du bei 0:30 Regler 1 hoch, die Striche zittern. Bei 1:00 kommt Cue 2 „Sturm“ mit `wobble 0.8` in acht Sekunden. Die Seite erwartet „in 8 s zum Look `storm`: Wobble 0,8, Farbton 0,1“. Das Projekt schreibt dagegen `(Bind (midi-cc 1) wobble :as :live)`, und dort galt: Solange der Regler hält, wirkt kein Cue auf das Control.

**Antworten.**

- **A (Empfehlung) Es gilt, was zuletzt geschah.** Der Cue nimmt den Fader von dort mit, wo du ihn gelassen hast. Bewegst du ihn wieder, hast du ihn wieder, auch mitten in der Blende. Setzt der nächste Cue ein Control nicht, bleibt es, wo deine Hand es ließ. Springst du über einen Cue hinweg, der es setzt, gilt dessen Wert, als hättest du ihn gespielt (W1).
- **B Die Hand behält, was sie angefasst hat.** Ein Cue bewegt das Control erst wieder, wenn du es mit einer eigenen Taste freigibst.

**An `SZ-16`**, Regler 1 bei 0:30 auf 0,5:

| Zeit | A: Wobble, Farbton | B: Wobble, Farbton |
| --- | --- | --- |
| 1:00 Leertaste | 0.5, 0.0 | 0.5, 0.0 |
| 1:04 | 0.65, 0.05 | 0.5, 0.05 |
| 1:08 | 0.8, 0.1 | 0.5, 0.1 |

Kurz zum Nachrechnen:

```fuga
(Control wobble :default 0.0 :range [0 1])
(Cues Main
  (Cue 1 "Einlass" :set {wobble 0.0})
  (Cue 2 "Sturm"   :set {wobble 0.8} :fade 0.1))
(control wobble)
;; @ 0 (Go Main)
;; @ 1 wobble 0.5
;; @ 4 (Go Main)
```

A: `0.0 0.5 0.5 0.525 0.575 0.625 0.675 0.725 0.775 0.8 0.8`. B: ab Tick 1 immer 0.5.

**Grund für A.** Es ist, was die Seite von SZ-16 erwartet, und es braucht keine Taste zum Freigeben, die es in keinem Szenario gibt. Lichtpulte wie ETC Eos halten es ebenso: Was von Hand steht, bleibt, bis ein Cue diesen Kanal bewegt.

**Gegenposition.** Hältst du einen Regler gerade fest, während die Blende läuft, gilt unter A der Cue, bis sich der Regler wieder um einen Schritt bewegt. Wer live spielt und eine zweite Person die Cues fahren lässt, will manchmal, dass ihm nichts weggenommen wird. Dafür gibt es später Prioritäten (`:as :live`); A steht dem nicht im Weg.

**Sätze:** N21 bis N23; unter B „Ein Control, das eine Hand bewegt hat, bewegt kein Cue, bis `(Release c)` es freigibt.“

### F3 Der Regler steht woanders als der Wert (K3)

**Warum es offen ist.** Dein Regler am Pult hat keinen Motor. Nach Cue 2 steht Wobble auf 0,8, der Regler aber noch auf 0,5. Jetzt schiebst du ihn ein kleines Stück auf 0,55.

**Antworten.**

- **A (Empfehlung) Der Wert geht zum Regler.** Wobble geht auf 0,55. Mit `:slew 0.2` wie in `SZ-16` gleitet er in einer Zwanzigstelsekunde hin, ohne `:slew` springt er.
- **B Der Regler greift erst, wenn er am Wert vorbeikommt.** Bis dahin tut er nichts. Du musst über 0,8 hinaus und dann wieder herunter.

**An den Programmen**, der Regler bewegt sich bei k = 14, der Wert steht vorher auf 0.8:

| Tick | 6 | 7 | 8 | 9 | 10 | 11 |
| --- | --- | --- | --- | --- | --- | --- |
| A, ohne `:slew` | 0.8 | 0.8 | 0.55 | 0.55 | 0.55 | 0.55 |
| A, mit `:slew 0.2` | 0.8 | 0.8 | 0.717 | 0.633 | 0.55 | 0.55 |
| B | 0.8 | 0.8 | 0.8 | 0.8 | 0.8 | 0.8 |

**Grund für A.** Der Regler tut immer etwas, und du siehst sofort, was. `:slew` ist schon dafür da, „dass ein Control nicht springt“ ([[SRC-24]]).

**Gegenposition.** `spec-v0.2.md` sah B vor („Soft-Takeover“), und ein Sprung vor Publikum kann schlimmer sein als ein Regler, der einen Moment nichts tut. Wenn du das am `Bind` einstellen willst, kommt es später als Angabe dazu; ohne Angabe bliebe es bei A.

**Sätze:** N40. Unter B: „Ein Wert aus einem `Bind` bewegt den Fader erst, wenn er zwischen dem vorigen und dem neuen Stand des Reglers liegt oder dieser `Bind` ihn zuletzt bewegt hat.“

### F4 Cue 3 abgebrochen: Wird die Leinwand trotzdem geleert? (K4)

**Warum es offen ist.** In `SZ-16` lässt Cue 3 die Leinwand in 20 Sekunden verblassen und schickt dann `Clear`: `:recall vanish :fade 20 :then [(Send world cmd (Clear))]`. Die Leertaste kam zu früh, nach fünf Sekunden gehst du zurück zu Cue 2.

**Antworten.**

- **A (Empfehlung) Nein.** Was hinter `:then` steht, geschieht nur, wenn die Blende zu Ende läuft. Wird vorher ein anderer Cue der Liste aktiv, entfällt es.
- **B Ja.** Es geschieht, wenn die Zeit um ist, egal, was danach kam.

**An `SZ-16`:**

| Zeit | A | B |
| --- | --- | --- |
| 2:00 Leertaste aus Versehen | das Bild beginnt zu verblassen | ebenso |
| 2:05 `(Go Main :cue 2)` | es kommt in acht Sekunden zurück | ebenso |
| 2:20 | nichts | `Clear`: Alles, was Julia gemalt hat, ist weg |

Kurz zum Nachrechnen; `welt` zählt drei Striche, bis `Clear` kommt:

```fuga
(defenum CanvasCmd (Clear))
(Control dissolve :default 0.0 :range [0 1])
(defisland welt :tick 120
  :in  [(cmd (Events CanvasCmd))]
  :out [(striche Int :init 3)]
  (let [n (if (> (count cmd) 0) 0 (prev n 3))] (send n -> striche)))
(Cues Main
  (Cue 1 "Sturm"     :set {dissolve 0.0})
  (Cue 2 "Auflösen"  :set {dissolve 1.0} :fade 0.1 :then [(Send welt cmd (Clear))]))
(port welt striche)
;; @ 0 (Go Main)
;; @ 2 (Go Main)
;; @ 8 (Go Main :cue 1)
```

A: immer 3. B: 3 bis Tick 7, ab Tick 8 0; `Clear` geht bei k = 14 hinaus. Ohne die letzte Zeile ist es unter beiden so wie unter B.

**Grund für A.** `:then` heißt „danach“, und wenn das Davor nicht zu Ende kommt, gibt es kein Danach. Gelöschte Striche holt kein Cue zurück.

**Gegenposition.** Hängt an `:then` etwas, das auf jeden Fall geschehen muss („Projektor aus“), geht es unter A verloren, wenn jemand schnell weiterdrückt. Solche Dinge schreibt man hinter `:do`, das geschieht beim Go.

**Sätze:** N35 und N36; unter B entfällt N36.

### F5 Was tut Escape? (K5)

**Warum es offen ist.** `SZ-16` und `SZ-17` schreiben `(Bind (key :escape) (Panic))`, die Seite sagt nur „Escape ist Panik“. Der Entwurf v4 nannte zweierlei: „Panic ist ein Override auf Schwarz“ und eine Panic-Taste der Ausgangsstufe, „lokal und sofort“. Entschieden ist davon nichts.

**Antworten.**

- **A (Empfehlung) Schwarz und still, und nichts läuft weg.** Jeder Ausgang für Bild wird schwarz, außer Julias Display (`:role :performer`), aller Ton verstummt, jede Blende hält an, wo sie steht, und was hinter `:then` wartet, entfällt. Noch einmal Escape, und das Bild ist wieder da. Das Programm rechnet im Dunkeln weiter; das Licht aus DMX bleibt, damit auf der Bühne niemand im Finstern steht.
- **B Nur die Cue-Liste hält an.** Blenden bleiben stehen, `:then` entfällt, Bild und Ton laufen weiter.
- **C Zurück zu Cue 1**, sofort und ohne seine Aktionen.

**An den Programmen.**

| | A | B | C |
| --- | --- | --- | --- |
| `SZ-16`, 2:05, Cue 3 zu früh, Escape | die Wand schwarz; noch einmal Escape: das halb verblasste Bild, ein Viertel weg, nichts gelöscht | das halb verblasste Bild bleibt stehen, nichts gelöscht | der Look `calm`, alle Striche da |
| `SZ-17`, der Vogel fliegt aus dem Bild | schwarz, der Vogel fliegt im Dunkeln weiter | nichts, dort blendet kein Cue | nichts Sichtbares, die Cues dort setzen kein Control |
| Auf der Wand steht etwas, das niemand sehen soll | weg | bleibt | bleibt |

**Grund für A.** Es ist die einzige Antwort, die in jeder Show etwas tut, und sie macht nichts kaputt: Du kannst im Dunkeln den richtigen Cue holen, zu Ende blenden lassen und dann wieder aufmachen. In QLab ist Escape fest auf Panic gelegt, und auch dort verschwindet alles.

**Gegenposition.** Wer Escape aus Gewohnheit drückt, steht unter A im Schwarzen, und wer vor Schreck zweimal drückt, hat das Bild gleich wieder; in QLab ist der zweite Druck stattdessen ein harter Stopp. Unter B sieht das Publikum nichts von der Panik.

**Sätze:** N46 bis N50; unter B bleiben N46 und N47, ohne an und aus, unter C lautet N46 „`(Panic)` macht in jeder Liste den ersten Cue aktiv, ohne Blende und ohne seine Aktionen.“

### F6 Du änderst live den Look, der gerade steht (K6)

**Warum es offen ist.** Cue 2 steht, und du änderst im Text `(Preset storm {wobble 0.8 …})` auf `0.5`. B2 sagt, dass das sofort gilt: „Eine Änderung an den Daten ändert deshalb sofort das Ziel“, und dass es nicht springt: „**Der Übergang morpht** nach den Regeln der Spezifikation (`:update-fade`, Diskretes nach `:snap`); es springt nichts.“ Wie lange `:update-fade` ohne Angabe dauert, steht nirgends.

**Antworten.**

- **A (Empfehlung) In einer halben Sekunde.** Wer es anders will, schreibt `(Cues Main :update-fade 2.0 …)`. Das gilt auch mitten in einer Blende, und auch dann, wenn deine Hand das Control zuletzt hatte: Was zuletzt geschah, ist die Änderung.
- **B Sofort**, wie ein Literal im Programm (W9). Das ändert B2.
- **C So lange wie die Blende des Cues, der den Wert setzt**, hier acht Sekunden.

**An `SZ-16`**, du speicherst bei 1:30:

| Zeit | A | B | C |
| --- | --- | --- | --- |
| 1:30,00 | 0.8 | 0.5 | 0.8 |
| 1:30,25 | 0.65 | 0.5 | 0.791 |
| 1:30,50 | 0.5 | 0.5 | 0.781 |
| 1:38 | 0.5 | 0.5 | 0.5 |

Änderst du dasselbe bei 1:04, mitten in der Blende, steht Wobble unter A um 1:04,5 auf 0.5, und der Farbton blendet bis 1:08 weiter. Nimmst du unter A einen Wert in den Look dazu, geht das Control ebenso hin; nimmst du einen heraus, geht es auf den Wert eines früheren Cues oder seinen `:default`.

Unter B steht 0.5 so wie da, wenn das Control kein `:slew` hat; mit `:slew 0.2` wie in `SZ-16` gleitet es in 0,06 s.

**Grund für A.** Beim Tippen siehst du gleich, was du getan hast, und das Publikum sieht keinen Sprung. Unter C dauert jeder Versuch acht Sekunden.

**Gegenposition.** Eine halbe Sekunde ist eine Zahl, die ich gewählt habe; kein Text und keine Show nennt eine.

**Sätze:** N52 und N53.

### F7 Wann wechselt eine Szene, die niemand nach Gewichten blendet? (K7)

**Warum es offen ist.** Ein `xfade`, das `(control szene)` liest, blendet mit dem Cue; das hat W9 entschieden (W2). Wer die Szene sonst liest, bekommt einen einfachen Wert, und der „springt weiter nach `:snap`“. Wann das ist, wenn nichts dasteht, sagt kein entschiedener Text; v0.2 nahm die Mitte. Im Projekt sieht man es: Cue 2 hat `:fade 8`, und `show.fuga` blendet die Szene mit seiner eigenen Zeit, `(xfade (control szene) :time 3.0 …)`.

**Antworten.**

- **A (Empfehlung) Beim Go.** Der neue Wert gilt sofort.
- **B In der Mitte der Blende.**
- **C Am Ende der Blende.**

**Am Projekt**, Cue 2 „Sturm“ mit `:fade 8`:

| | A | B | C |
| --- | --- | --- | --- |
| Die Szene blendet von Malen nach Sturm | Sekunde 0 bis 3 | Sekunde 4 bis 7 | Sekunde 8 bis 11 |
| Wobble und Farbton | Sekunde 0 bis 8 | Sekunde 0 bis 8 | Sekunde 0 bis 8 |

Kurz zum Nachrechnen, mit der Szene aus SZ-01, `:fade 0.1` und dem Go bei k = 2: `(if (= (control szene) (Drop)) 1 0)` ist unter A ab Tick 2 1, unter B ab Tick 5, unter C ab Tick 8.

**Grund für A.** Du drückst, und es geschieht etwas. Ein Ton, der an der Szene hängt, kommt mit dem Bild, das hereinblendet, und nicht irgendwo dazwischen.

**Gegenposition.** Bei einer langen Blende klingt unter A schon die neue Szene, während man noch fast nur die alte sieht.

**Sätze:** N30. Unter B lautet sein Ende „… ab der Hälfte der Blende der neue Wert“, unter C „… ab ihrem Ende“. Eine Angabe `:snap` am Cue kommt erst, wenn eine Show sie braucht; das ist enger als W9 und B2, die sie nennen.

### F8 Go, während die Blende noch läuft (K8)

**Warum es offen ist.** In `SZ-01` blendet Cue 2 zwei Sekunden vom Intro in den Drop. Bei Schlag 7, nach einer halben Sekunde, kommt noch ein Druck auf die Leertaste, gewollt oder vor Aufregung.

**Antworten.**

- **A (Empfehlung) Der nächste Cue beginnt sofort**, von dort, wo alles gerade steht. Was er nicht bewegt, blendet in seiner alten Zeit zu Ende.
- **B Der Druck zählt nicht**, solange die Blende läuft.

**An `SZ-01`**, Cue 3 „Break“ mit `:fade 0.5`:

| Schlag | A: Intro, Drop, Break | B: Intro, Drop, Break |
| --- | --- | --- |
| 7, der zweite Druck | 0.75, 0.25, 0 | 0.75, 0.25, 0 |
| 7½ | 0.375, 0.125, 0.5 | 0.625, 0.375, 0 |
| 8 | 0, 0, 1 | 0.5, 0.5, 0 |
| 10 | 0, 0, 1 | 0, 1, 0 |

**Grund für A.** Wer live spielt, will nicht warten, bis eine Blende von 20 Sekunden zu Ende ist. Lichtpulte machen es so.

**Gegenposition.** Ein doppelter Druck überspringt unter A einen Cue. Dagegen hilft eine Sperre an der Taste, nicht an der Liste; sie kommt, wenn eine Show sie braucht.

**Sätze:** N32; unter B „Läuft eine Blende der Liste, tut `(Go l)` nichts.“

### F9 Go nach dem letzten Cue (K9)

**Warum es offen ist.** In `SZ-17` steht der letzte Cue, „Ruhe“: Alles hält an, was gemalt ist, bleibt. Jemand drückt noch einmal auf die Leertaste.

**Antworten.**

- **A (Empfehlung) Es geschieht nichts.**
- **B Es geht von vorn los**, mit Cue 1.

**An den Programmen.** In `SZ-17` bleibt unter A das Bild; unter B beginnt der Wald neu zu wachsen, mitten in den Applaus. In `SZ-16` bleibt nach Cue 3 alles verblasst; unter B kommt der Look `calm`, und Julia könnte weitermalen. Zum Nachrechnen, zwei Cues mit 0.25 und 0.5, Go bei k = 0, 2 und 4: A `0.0 0.25 0.5 0.5 0.5`, B `0.0 0.25 0.5 0.25 0.25`.

**Grund für A.** Eine Show hat ein Ende, und ein Druck zu viel soll es nicht verderben. Von vorn geht mit `(Go Show :cue 1)`.

**Gegenposition.** Eine Installation, die den ganzen Tag dieselben Bilder durchgeht, will B; heute schreibt sie eine eigene Taste dafür.

**Sätze:** N17; unter B „Ist der letzte Cue aktiv, macht `(Go l)` den ersten aktiv.“

### F10 Du löschst den Cue, der gerade steht (K10)

**Warum es offen ist.** In `SZ-16` steht Cue 2 „Sturm“, und du löschst seine Zeile im Text, weil du ihn nicht mehr brauchst. B2 schiebt es auf: „Was ein Playback tut, wenn sein aktiver Cue gelöscht wird“ steht dort unter „Nach NK“.

**Antworten.**

- **A (Empfehlung) Alles bleibt, wie es ist.** Eine laufende Blende geht zu Ende. Das nächste Go geht zu dem Cue, der auf den gelöschten folgte.
- **B Es gilt der Cue davor.** Das Bild geht in der Zeit von K6 zurück zu Cue 1, und das nächste Go geht zu Cue 3.

**An `SZ-16`**, gelöscht bei 1:30, Leertaste bei 2:00:

| Zeit | A: Wobble, Farbton | B: Wobble, Farbton |
| --- | --- | --- |
| 1:30 | 0.8, 0.1 | 0.8, 0.1 |
| 1:31 | 0.8, 0.1 | 0.0, 0.0 |
| 2:00 | Cue 3 beginnt | Cue 3 beginnt |

**Grund für A.** Aufräumen im Text ändert nichts auf der Wand.

**Gegenposition.** Unter A steht auf der Wand etwas, das nirgends mehr im Text steht, bis zum nächsten Go.

**Sätze:** N54 und N55; unter B „Fehlt der aktive Cue in der neuen Fassung, ist der letzte Cue vor ihm aktiv, der noch da ist.“

## Wurzeln und Konflikte ohne Karte

**W1 Ein Cue speichert nur, was sich ändert; der Rest läuft weiter.** Entschieden durch B2: „Der Beitrag eines Stacks ist der getrackte Stand am aktiven Cue, gerechnet aus den Deklarationen, wie sie jetzt sind“. Springst du im Projekt gleich zu Cue 4, gilt `sturm-kraft` aus Cue 2 trotzdem, als hättest du 1 bis 3 gespielt; springst du zurück zu Cue 1, ist es wieder weg. Ob ein Sprung zählt, wie Durchspielen, hatte N30.6 im Korpus gefragt und „braucht eine Einstellung pro Liste“ dazugeschrieben; ich lege keine Einstellung an, denn kein Programm benutzt sie. Sätze N19 bis N22.

**W2 Ein Enum-Control blendet mit.** Entschieden durch W9: „Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle, mit derselben Dauer wie die Zahlen daneben. Die Lesart als einfacher Wert springt weiter nach `:snap`.“ So blendet in SZ-01 Cue 2 mit `:fade 2.0` das Intro in zwei Sekunden, vier Schlägen, in den Drop. Offen waren die Schreibweise und wann der einfache Wert springt (K7). Empfehlung zur Schreibweise: Es bleibt bei `(control szene)`. Als erstes Argument eines `xfade` ohne `:time` gibt es die Gewichte, überall sonst den einfachen Wert. Verworfen: ein eigenes Wort für die Gewichte; alle Programme schreiben schon `(xfade (control szene) …)`. Wer die Gewichte unter einem Namen verliert, bekommt einen Hinweis (P7). Sätze N27 bis N31.

**W3 `:start` und `:stop` kommen nicht.** B2 Regel 4 nennt `:start` und `:stop`, und nach N11 in `nd-abschluss.md` heißt `:start` „an einem Cue schon "starte diese Abläufe"“. Seit [[ADR-0134]] hat ein Ablauf aber keinen Namen in der Show (R5), und „Wie ein Cue einen Ablauf startet, entscheidet das Paket der Cues“. Empfehlung: mit `Send`. So machen es alle 15 Cues von SZ-17: `(Send buehne cmd (Los "wald"))`, und in `buehne` beginnt ein Ablauf oder eine Animation. `:start [puls]` für einen Modulator bringt das Paket, das Modulatoren bringt. Bis dahin hält das Modell daran im Kasten `library`.

**W4 Ein Cue löst seine Aktionen nur aus, wenn er selbst aktiv wird.** B2 Regel 4: „Aktionen werden nur durch ein Bedien-Event scharf“. Springst du über Cue 2 und 3 hinweg, laufen deren `:do` und `:then` nicht (N29.4 und N29.6 im Korpus: ein übersprungener Cue soll den Projektor nicht einschalten). Kommt am aktiven Cue live eine Aktion dazu, wirkt sie nach B2 erst beim nächsten Go auf ihn. Sätze N37 und N56.

**W5 Zwei Sätze des Modells bekommen Gesellschaft.** [[SRC-16]] sagt: „Bis etwas den Fader eines Controls bewegt, steht er auf dem `:default`, und von diesem Wert geht `show` aus.“ Das Etwas kann jetzt auch ein Cue sein; der Satz bleibt. `:range` und `:slew` gelten hinter allem, wie für die Hand ([[SRC-11]], [[SRC-15]]).

**W6 Ein Eintrag, der nicht stimmt, hält die anderen nicht auf.** Entschieden durch G5 in `ne-abschluss.md`: „In den Daten einer Deklaration (Presets, Cues, Bindings; W8 Regel 3) ist die Baustelle der einzelne Eintrag: Ein Preset, das ein gelöschtes Control nennt, gilt für die übrigen weiter.“ Und für zwei Bindungen im Konflikt: „ist die Baustelle die neue; die laufende bleibt“. Dabei bleibt es. Der Prüfer meldet den Eintrag als Fehler, wie die Sätze N5 bis N11 und N43 bis N45 sagen; das Modell rechnet ein Programm mit einem Fehler nicht weiter, die Engine nimmt den Rest.

## Kleine Fragen

**P1 Was gleitet und was springt.** Empfehlung: Es gleitet, was die Bibliothek mischen kann (`Lerp`: `Float`, Farben, Vektoren, Records mit `Lerp`), gleichmäßig wie `:slew` und `:time`. Ein Enum liefert Gewichte. Alles andere, etwa `Int`, `Bool` und `String`, springt beim Go. Eine weichere Kurve kommt später als Angabe `:ease` dazu. Sätze N24 bis N28.

**P2 Preset und `:set` zugleich.** Der Korpus fragt: „Zwei Wege fuer dasselbe“ (P.17). Empfehlung: Beide bleiben, wie im Projekt; `:recall` ruft einen Look, `:set` setzt einzelne Werte darüber. Satz N19.

**P3 Namen.** Empfehlung: Ein Preset heißt nur hinter `:recall` so; ein Operator oder ein Enum-Fall mit demselben Namen stört nicht (P.18). Zwei Presets eines Programms mit demselben Namen und zwei Cues einer Liste mit derselben Nummer sind `E-CUE-01`. Was in einer Aktion steht, wird aufgelöst wie im Code: Wer `(Send world …)` schreibt, braucht `(use …)` (P.19, [[70-modules]]). Sätze N5 bis N9.

**P4 Zwei Cue-Listen am selben Control.** Es gilt der Satz aus K2: was zuletzt geschah. Geht eine Liste so weit zurück, dass kein Cue bis dahin das Control setzt, geht es auf den Wert, den es an der anderen hat, sonst auf seinen `:default`; hat es keinen, bleibt es stehen. Satz N22.

**P5 Werte prüfen.** Empfehlung: Ein Wert hat den Typ des Controls (`E-TYP-09`), liegt in seinem `:range` (`E-QUELLE-01`) und wird außerhalb eines Ticks gerechnet, wie der `:default` ([[PORT-37]]): `{wobble (* 0.5 1.6)}` geht, `{wobble (control hue)}` ist `E-FREI-01`. `:fade` zählt in Sekunden, wie `:slew`. Sätze N10 bis N13.

**P6 `:do` und `:then`, und wohin `Send` geht.** B2 nennt beide. Empfehlung: `:do` geschieht beim Go, `:then` am Ende der Blende. Ohne `:fade` ist das derselbe Tick. Fasst du in der Blende einen Regler an, kommt `:then` trotzdem zur selben Zeit; es zählt die Uhr des Cues, nicht der einzelne Fader. Hinter beiden steht nur `Send`, ein Cue löst also keinen anderen aus. `Send` geht an den Eingang einer Island, `(Send world cmd (Clear))`, oder an ein Gerät, das Nachrichten nimmt, `(Send pult (Licht 0.5))` mit einem `OscOut`. `main` kann man nichts schicken, denn es hat keine Eingänge; ein Programm ohne eigene Island merkt einen Cue an seinen Controls. Sätze N33 bis N38.

**P7 Zwei Hinweise.** Empfehlung: `W-HINWEIS-35`, wenn ein Cue mit `:fade` ein Enum setzt, das ein `xfade … :time` mit eigener Zeit blendet; W9 hat ihn bestellt („Lint "Cue mit `:fade` setzt ein Enum, das mit eigener Zeit geblendet wird"“). `W-HINWEIS-36`, wenn ein solches Enum erst einen Namen bekommt, `(let [s (control szene)] (xfade s …))`: Dann springt das Bild, und niemand sieht am Text, warum. Sätze N60 und N61.

**P8 Regler, Tasten und Trigger.** Empfehlung: `(midi-cc 1)` ist der Regler 1 an jedem MIDI-Gerät und Kanal, unten die untere, oben die obere Grenze von `:range`. `(key :space)` ist die Leertaste, `(key :escape)` Escape, sonst der Name der Taste, wie ihn auch `Keyboard` nennt ([[DEVICE-29]]), klein geschrieben: `(key :a)`, `(key :arrowright)`. Eine Taste löst einmal je Druck aus, nicht noch einmal, solange sie gehalten wird. Hinter einer Taste darf auch ein Trigger stehen, `(Bind (key :f) farben-neu)`: SZ-01 nennt ihn „Taste am Pult“, und `testbild` in SZ-08 ist auch einer. Sätze N39 bis N42.

**P9 Was nicht in einen `Bind` passt.** Ein Regler braucht ein Control vom Typ `Float` mit `:range`, eine Taste eine Aktion oder einen Trigger; sonst `E-CUE-03`. Dieselbe Taste oder derselbe Regler zweimal in einem Programm ist `E-CUE-01`, denn nach B2 Regel 3 ist die Quelle der Name einer Bindung. Sätze N43 bis N45.

**P10 Mehreres im selben Augenblick.** Empfehlung: Was in einem Tick von `show` ankommt, gilt der Reihe nach; danach sendet `show` erst die Controls, dann die Aktionen. Zweimal `(Go Main)` in einem Tick sind zwei Cues, und die `:do` beider gehen hinaus. Kommt ein Go in dem Tick, in dem `:then` dran wäre, entfällt `:then`. Sätze N36, N58 und N59.

**P11 Du änderst `:then`, während es wartet.** Cue 3 läuft, und du streichst sein `Clear` im Text. Empfehlung: Dann kommt es nicht mehr; so rettest du das Bild auch mit der Tastatur. Verworfen: Es kommt trotzdem, weil es beim Go scharf wurde; auf der Wand geschähe dann etwas, das nirgends mehr steht. B2 sagt nur, dass keine Änderung am Text eine Aktion auslöst. Satz N56.

### Frage an die Werkzeuge

**T1 Wie ein Drehbuch die Hand am Pult schreibt.** Bisher gibt es Zeilen für Geräte, Eingänge, Fader und Trigger ([[ADR-0091]]). Empfehlung: Eine Zeile kann auch eine Aktion sein, `;; @ k (Go Main)`, `;; @ k (Go Main :cue 1)`, `;; @ k (Panic)`, oder eine Quelle aus einer Deklaration `Bindings`, `;; @ k Desk (key :space)` und `;; @ k Desk (midi-cc 1) 0.5`. Der Wert eines Reglers ist wie bei `MidiIn` schon durch 127 geteilt ([[DEVICE-25]]). Der Selbsttest baut eine Zeile mit einer Quelle, die `Desk` nicht hat; `check` muss sie melden.

## Folgerungen zum Bestätigen

- **Z1** Ein Leser merkt von einer Blende nur, dass sich der Wert des Controls ändert. `(changed? (control hue))` ist in jedem Tick der Blende wahr.
- **Z2** Ein Zweig des `xfade` rechnet, solange sein Fall ein Gewicht hat ([[FADE-13]]). In SZ-01 beginnt der Drop mit dem ersten Bild nach dem Go und läuft im Break noch einen Schlag, bis Cue 3 fertig geblendet hat. Kommt der Drop zurück, bevor er ganz weg war, beginnt er nicht von vorn; `(entered?)` ist dann nicht wahr.
- **Z3** Ein `xfade` mit `:time` nimmt den einfachen Wert und blendet mit seiner eigenen Zeit; `07` behält so seinen Stand.
- **Z4** `Go`, `Send` und `Panic` sind nur in Deklarationen der Show Aktionen. Ein eigener Enum-Fall `(Go)`, wie in SZ-07, stört nicht.
- **Z5** Ein Go steht mit seinem Ziel im Journal (N16 in `nd-abschluss.md`), damit es beim Nachspielen denselben Cue trifft. Das Modell hat kein Journal; die Engine hält sich daran.
- **Z6** `show` sendet Zahlen als `Float`, also mit 32 Bit; die Summe der Gewichte kann im letzten Bit von 1 abweichen, und `xfade` teilt ohnehin durch sie ([[FADE-17]]).
- **Z7** Ein Swap, der nur Presets oder Cues ändert, ändert keine Zelle des Programms (W8, [[SWAP-02]]).

## Neuer Wortlaut

Der Bau legt die Sätze als Regeln `CUE-n` im neuen Kapitel `99-cues` ab, einen Satz je Regel; N46 bis N50 zeigt eine Funktion des Modells in einer Sitzung, wie bei den Ausgängen der Geräte. Wo eine Karte eine andere Antwort bekommt, gilt der Satz unter ihr.

### Presets und Cues schreiben

- **N1** „`(Presets name (Preset p {c v …}) …)` erklärt Presets; ein Preset `p` hat für jedes genannte Control `c` den Wert `v`.“
- **N2** „`(Cues l (Cue k "titel" angaben…) …)` erklärt die Cue-Liste `l`; ein Cue heißt nach seinem ersten Argument `k`, einer Zahl oder einem Namen.“
- **N3** „Der Titel eines Cues darf fehlen und ändert nichts an dem, was ein Programm rechnet.“
- **N4 (B2)** „Die Reihenfolge der Cues ist die im Text.“
- **N5 (P3)** „Haben zwei Cues einer Liste dasselbe erste Argument, meldet der Prüfer am zweiten `E-CUE-01`.“
- **N6 (P3)** „Haben zwei Presets eines Programms denselben Namen, meldet der Prüfer am zweiten `E-CUE-01`.“
- **N7 (P3)** „Nennt `:recall` kein Preset, meldet der Prüfer `E-CUE-02`.“
- **N8 (P3)** „Nennt `Go` keine Cue-Liste oder `:cue` keinen ihrer Cues, meldet der Prüfer `E-CUE-02`.“
- **N9 (P3)** „Steht in den geschweiften Klammern eines Presets oder hinter `:set` ein Name, der kein Control ist, meldet der Prüfer `E-PORT-03`.“
- **N10 (P5)** „Hat ein Wert dort nicht den Typ des Controls, meldet der Prüfer `E-TYP-09`.“
- **N11 (P5)** „Liegt ein Wert dort außerhalb des `:range` seines Controls, meldet der Prüfer `E-QUELLE-01`.“
- **N12 (P5)** „Die Werte in Presets und Cues, `:fade`, `:update-fade` und was eine Aktion schickt, wertet der Host außerhalb eines Ticks aus.“
- **N13 (P5)** „`:fade` und `:update-fade` sind Sekunden vom Typ `Float`.“

### Go

- **N14 (F1)** „Vor dem ersten `Go` einer Liste ist keiner ihrer Cues aktiv.“
- **N15** „`(Go l)` macht den Cue aktiv, der in der Liste `l` auf den aktiven folgt, und den ersten, wenn keiner aktiv ist.“
- **N16** „`(Go l :cue k)` macht den Cue `k` aktiv, auch wenn er es schon ist.“
- **N17 (F9)** „Ist der letzte Cue aktiv, tut `(Go l)` nichts.“
- **N18** „Ein `Go` wirkt in dem Tick von `show`, in dem es ankommt.“
- **N19 (P2)** „Ein Cue setzt, was das Preset hinter `:recall` hat, und darüber, was hinter `:set` steht.“
- **N20 (W1)** „Der Stand einer Liste an einem Cue hat für jedes Control, das er oder ein Cue vor ihm setzt, den Wert des letzten davon.“
- **N21 (W1)** „Ein `Go` bewegt jedes Control, das der neue Cue selbst setzt oder dessen Wert im Stand jetzt von einem anderen Cue kommt als vorher.“
- **N22 (P4)** „Fehlt im Stand am neuen Cue ein Control, das im Stand davor war, bewegt das `Go` es auf den Wert, den es im Stand einer anderen Liste hat, bei mehreren der, die zuletzt ein `Go` bekam, sonst auf seinen `:default`, und ohne einen bleibt es stehen.“
- **N23 (F2)** „Ein Cue bewegt den Fader eines Controls wie eine Hand; es gilt, was ihn zuletzt bewegt hat.“

### Blenden

- **N24 (P1)** „Mit `:fade t` steht ein Fader, den ein `Go` von `a` nach `b` bewegt, s Sekunden danach auf `(lerp a b (/ s t))` und ab `t` Sekunden auf `b`.“
- **N25 (P1)** „Ohne `:fade`, mit `t` höchstens 0 und wo der Fader noch keinen Wert hat, steht er im Tick des `Go` auf `b`.“
- **N26 (P1)** „Hat der Typ eines Controls kein `Lerp` und ist er kein Enum, gilt dasselbe.“
- **N27 (W2)** „Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle, mit derselben Dauer wie die Zahlen daneben.“
- **N28 (W2)** „In der Blende geht das Gewicht des neuen Falls von seinem Wert beim `Go` gleichmäßig auf 1 und jedes andere auf 0.“
- **N29 (W2)** „Die Gewichte liest, wer `(control c)` oder `(port show c)` geradewegs als erstes Argument eines `xfade` ohne `:time` schreibt.“
- **N30 (F7)** „Überall sonst ist ein Enum-Control in der Blende ab dem `Go` der neue Wert.“
- **N31 (W2)** „Setzt ein Cue denselben Fall mit einem anderen Payload, gilt der neue Payload ab dem `Go`.“
- **N32 (F8)** „Bewegt etwas ein Control in seiner Blende, endet sie, und das Neue beginnt, wo der Fader steht; jedes andere Control blendet zu Ende.“

### Aktionen

- **N33 (P6)** „Hinter `:do` und `:then` steht ein Vektor von Aktionen: `(Send i p v)` schickt `v` von `show` an den Eingang `p` der Island `i`, `(Send g v)` an das Gerät `g`.“
- **N34 (P6)** „Die Aktionen hinter `:do` geschehen im Tick des `Go`.“
- **N35 (F4)** „Die Aktionen hinter `:then` geschehen, sobald seit dem `Go` die Zeit hinter `:fade` um ist, und ohne `:fade` im Tick des `Go`.“
- **N36 (F4)** „Kommt vorher oder im selben Tick ein `Go` an dieselbe Liste, das einen Cue aktiv macht, entfallen sie.“
- **N37 (W4)** „Ein `Go` löst nur die Aktionen des Cues aus, den es aktiv macht.“
- **N38 (P6)** „Nennt `Send` keinen Eingang einer Island, einen mit `:from` oder ein Gerät, das keine Nachrichten nimmt, meldet der Prüfer `E-PORT-04`.“

### Am Pult

- **N39 (P8)** „`(Bind (midi-cc n) c)` hört auf den Regler `n` jedes MIDI-Geräts auf jedem Kanal.“
- **N40 (F3, P8)** „Kommt von ihm ein Wert `w` zwischen 0 und 1, steht der Fader von `c` auf `(lerp lo hi w)`, mit den Grenzen `lo` und `hi` seines `:range`.“
- **N41 (P8)** „`(Bind (key :t) a)` löst die Aktion oder den Trigger `a` bei jedem Druck auf die Taste einmal aus, deren Name `KeyboardEvent.key` in Kleinbuchstaben `t` ist.“
- **N42 (P8)** „`(key :space)` ist die Leertaste.“
- **N43 (P9)** „Nennen zwei `Bind` eines Programms dieselbe Quelle, meldet der Prüfer am zweiten `E-CUE-01`.“
- **N44 (P9)** „Steht hinter `(midi-cc n)` etwas anderes als ein Control vom Typ `Float` mit `:range`, meldet der Prüfer `E-CUE-03`.“
- **N45 (P9)** „Steht hinter `(key :t)` weder eine Aktion noch ein Trigger, meldet der Prüfer `E-CUE-03`.“

### Panic

- **N46 (F5)** „Ist Panic aus, schaltet `(Panic)` es an, und jeder Fader bleibt stehen, wo er steht.“
- **N47 (F5)** „Was hinter `:then` wartet, wenn Panic angeht, entfällt.“
- **N48 (F5)** „Ist Panic an, schaltet `(Panic)` es aus und ändert sonst nichts.“
- **N49 (F5)** „Solange Panic an ist, zeigt jeder Ausgang für Bild ohne `:role :performer` Schwarz und jeder für Ton Stille.“
- **N50 (F5)** „Das Programm rechnet dabei weiter, Cues, Regler und Tasten wirken, und Licht und Nachrichten gehen hinaus.“

### Swap

- **N51 (B2)** „Was ein Swap am Stand einer Liste nicht ändert, läuft über ihn weiter: ihr aktiver Cue, jeder Fader, den ein Cue oder eine Hand bewegt hat, jede Blende und Panic.“
- **N52 (F6)** „Ändert ein Swap den Stand einer Liste an ihrem aktiven Cue, bewegt er jedes Control, dessen Wert darin neu ist, sich geändert hat oder fehlt, wie ein `Go`, in der Zeit hinter `:update-fade` an `Cues`.“
- **N53 (F6)** „Ohne `:update-fade` sind es 0.5 Sekunden.“
- **N54 (F10)** „Fehlt der aktive Cue in der neuen Fassung, bewegt das keinen Fader.“
- **N55 (F10)** „`(Go l)` macht dann den ersten Cue aktiv, der in der alten Fassung auf ihn folgte und noch da ist.“
- **N56 (P11, W4)** „Nach einem Swap geschieht eine wartende Aktion nur, wenn sie hinter `:then` ihres Cues noch dasteht, und eine, die dazukommt, erst beim nächsten `Go` auf ihn.“
- **N57** „Eine Liste, die ein Swap neu bringt, hat keinen aktiven Cue.“

### Reihenfolge und Hinweise

- **N58 (P10)** „Was in einem Tick von `show` ankommt, gilt in der Folge, in der es ankam.“
- **N59 (P10)** „Danach sendet `show` die Controls und dann die Aktionen in der Folge, in der sie ausgelöst sind.“
- **N60 (P7)** „Setzt ein Cue mit `:fade` ein Enum-Control, das ein `xfade` mit `:time` blendet, gibt der Prüfer am Cue den Hinweis `W-HINWEIS-35`.“
- **N61 (P7)** „Ist das erste Argument eines `xfade` ohne `:time` ein Name, den ein `let` an ein Enum-Control bindet, das ein Cue mit `:fade` setzt, gibt der Prüfer am `xfade` den Hinweis `W-HINWEIS-36`.“

## Beispiele

Die zu N14, N17, N23, N30, N32, N35, N36, N40 und N53 bis N55 stehen oben bei F1 bis F10. `w` und `h` sind Controls mit `:default 0.0` und `:range [0 1]`, `M` und `L` Cue-Listen, `welt` die Island aus F4.

| Satz | Programm und Zeilen | Ergebnis |
| --- | --- | --- |
| N1, N19 | Preset `sturm {w 0.8 h 0.1}`; Cue 1 `:recall sturm :set {h 0.4}`; `@ 0 (Go M)` | `w` 0.8, `h` 0.4 |
| N2, N4, N15 | Cue `12.5` mit 0.25, danach im Text Cue `3` mit 0.5; zweimal `(Go M)` | erst 0.25, dann 0.5 |
| N3 | `(Cue 1 :set {w 0.5})` und `(Cue 1 "Einlass" :set {w 0.5})` | dieselben Werte |
| N5, N6 | `(Cue 1 …) (Cue 1 …)` in einer Liste; zweimal `(Preset sturm …)` | je `E-CUE-01` am zweiten |
| N7, N8 | `(Cue 1 :recall strum)`; `(Bind (key :a) (Go M :cue 9))` ohne Cue 9 | je `E-CUE-02` |
| N9 | `{wobbel 0.8}`, das Control heißt `wobble` | `E-PORT-03` |
| N10, N11 | `{w true}`; `{w 1.5}` | `E-TYP-09`; `E-QUELLE-01` |
| N12 | `{w (* 0.5 1.6)}`; `{w (control h)}` | 0.8; `E-FREI-01` |
| N13 | `:fade 8`; `:fade "lang"` | acht Sekunden; `E-TYP-09` |
| N16 | Cue 2 steht mit `w` 0.8, von Hand auf 0.3, `(Go M :cue 2)` | `w` wieder 0.8, und sein `:do` geht noch einmal hinaus |
| N18 | `@ 2 (Go M)`, ein Leser mit 120 Hz | liest den neuen Wert in Tick 3, wie bei einem Fader |
| N20, N21 | `projekt/ablauf`: Cue 1 `ruhe`, Cue 2 `sturm` mit `sturm-kraft 0.8`, Cue 3 nur die Szene, Cue 4 `ende`; `@ 0 (Go Main :cue 4)` | wobble 0.3, hue 0.0, dissolve 1.0, `sturm-kraft` 0.8; dasselbe wie nach vier Go |
| N21 | dort Cue 1, von Hand hue 0.4, dann `(Go Main :cue 3)` | hue 0.1, denn der Sprung geht über Cue 2 |
| N21, N23 | Cue 1 setzt `w`, Cue 2 nur `h`; nach Cue 1 von Hand `w` 0.6, dann `(Go M)` | `w` bleibt 0.6 |
| N22 | `projekt/ablauf`, nach Cue 2 zurück mit `(Go Main :cue 1)` | `sturm-kraft` 0.5, sein `:default` |
| N23 | `M` setzt `w` in Cue 1 auf 0.25, `L` in Cue 1 auf 1.0, `M` in Cue 2 auf 0.5; Go `M`, Go `L`, Go `M` bei k = 0, 2, 4 | 0.0 0.25 1.0 0.5 |
| N22 | `L` Cue 1 setzt `w` 1.0; `M` Cue 1 setzt es nicht, Cue 2 auf 0.5; Go `L`, dann `M` Cue 2, dann `M` Cue 1 | 1.0, 0.5, 1.0 |
| N24 | Cue 1 mit 0.0, Cue 2 mit 0.8 und `:fade 0.1`; `(Go M)` bei k = 0 und 2 | 0.0 0.0 0.067 0.2 0.333 0.467 0.6 0.733 0.8 0.8 |
| N25 | ein Control ohne `:default`, gelesen mit `:init 0.0`, Cue 1 setzt es auf 1.0 mit `:fade 2.0` | 1.0 ab dem Go |
| N26 | `(Control n :default 1)`, Cue 2 mit `{n 5}` und `:fade 2.0` | 5 ab dem Go |
| N27 bis N29 | SZ-01 mit `:fade 0.1` statt 2.0, `(Go Abend)` bei k = 0 und 2 | Drop hat in den Ticks 1 bis 8 das Gewicht 0, 0.083, 0.25, 0.417, 0.583, 0.75, 0.917, 1; Intro den Rest auf 1 |
| N28, N32 | dazu Cue 3 „Break“ mit `:fade 0.05`, `(Go Abend)` bei k = 8 | in den Ticks 5 bis 8: Intro 0.417 0.25 0.083 0, Drop ebenso, Break 0.167 0.5 0.833 1 |
| N31 | Szene `(Titel "Akt 1")`, Cue 2 setzt `(Titel "Akt 2")` mit `:fade 2.0` | „Akt 2“ steht sofort da |
| N32 | Cue 1 `w` und `h` auf 1.0 in 0.2 s, Cue 2 nur `h` auf 0.0 in 0.05 s, bei k = 0 und 12 | `w` läuft weiter: ab Tick 6 0.458 0.542 0.625 … 1.0 in Tick 13; `h` kehrt um: 0.458 0.417 0.25 0.083 0.0 |
| N32 | die Blende aus N24 mit dem Go bei k = 4, bei k = 8 die Hand auf 0.5 | 0.0 0.0 0.0 0.067 0.2 0.5 0.5 … |
| N33, N34 | Cue 1 `:fade 0.1 :do [(Send welt cmd (Clear))]`, `(Go M)` bei k = 2 | `Clear` geht bei k = 2 hinaus; `welt` liest es in Tick 3 |
| N33 | `(OscOut saal :address "10.0.0.5" :port 9000)`, Cue 9 `:do [(Send saal (Aus))]` | bei jedem Go auf Cue 9 geht einmal `/aus` hinaus |
| N36 | F4, das `(Go Main :cue 1)` erst bei k = 14, wenn `Clear` dran ist | `Clear` geht nicht hinaus |
| N37 | Sprung von Cue 1 zu Cue 3, Cue 2 hat `:do` | nichts geht hinaus |
| N38 | `(Send welt cdm (Clear))`; ein Eingang mit `:from huion`; ein `OscIn` | je `E-PORT-04` |
| N39, N40 | `(Control schwung :default 0.0 :range [-0.3 0.3])` wie in SZ-17; `@ 1 Pult (midi-cc 1) 0.75` | 0.15 |
| N41, N42 | `@ 2 Desk (key :space)` in SZ-16; `(Bind (key :f) farben-neu)` und `@ 2 Desk (key :f)` | wie `@ 2 (Go Main)`; wie `@ 2 farben-neu` |
| N43 | zweimal `(Bind (key :space) …)` | `E-CUE-01` am zweiten |
| N44, N45 | `(Bind (midi-cc 1) t)` mit `(Control t :default 1.0)` ohne `:range`; `(Bind (key :a) wobble)` | je `E-CUE-03` |
| N46, N47 | `(Panic)` bei k = 8 in F4 | dissolve bleibt auf 0.5, `Clear` kommt nicht |
| N48 | SZ-16: 2:05 Escape, 2:06 `(Go Main :cue 2)`, 2:10 Escape | das Bild ist um 2:10 wieder da und blendet bis 2:14 weiter zurück |
| N49, N50 | dort zwischen 2:05 und 2:10 | die Wand ist schwarz, Julias Display nicht; ein Strich, den sie dazwischen malt, ist danach auf der Wand |
| N51 | derselbe Text noch einmal gespeichert, mitten in der Blende aus N24 | dieselben Zahlen |
| N51 | `wobble` steht von Hand auf 0.6, der Swap ändert `hue` in `storm` | `wobble` bleibt 0.6 |
| N52 | Cue 2 steht, der Swap nimmt `h 0.5` in sein Preset dazu; ein zweiter nimmt es wieder heraus | `h` ist nach einer halben Sekunde 0.5; nach dem zweiten wieder 0.0 |
| N52 | dieselbe Änderung wie in F6 mit `:update-fade 2.0` | nach 1 s 0.65, nach 2 s 0.5 |
| N56 | Cue 3 läuft, der Swap streicht sein `:then`; oder er schreibt ein neues dazu | `Clear` kommt nicht; das neue erst beim nächsten Go auf Cue 3 |
| N57 | der Swap bringt `(Cues Zugabe …)` | das erste Go darauf ist ihr erster Cue |
| N58, N59 | zweimal `@ 2 (Go M)`, Cue 1 mit 0.25, Cue 2 mit 0.5, beide mit `:do` | 0.0 0.0 0.5; beide Aktionen gehen hinaus, die von Cue 1 zuerst |
| N60 | das Projekt: `(xfade (control szene) :time 3.0 …)`, und Cue 2 setzt `szene` mit `:fade 8` | `W-HINWEIS-35` am Cue |
| N61 | `(let [s (control szene)] (xfade s …))` in SZ-01 | `W-HINWEIS-36` am `xfade` |

**SZ-01 im Ganzen**, bei 120 BPM, `(Go Abend)` vor dem ersten Schlag und dann bei Schlag 6, 14 und 18:

| Schlag | Intro | Drop | Break | der Drop |
| --- | --- | --- | --- | --- |
| 6 | 1 | 0 | 0 | beginnt mit dem nächsten Bild |
| 7, 8, 9 | 0.75, 0.5, 0.25 | 0.25, 0.5, 0.75 | 0 | läuft |
| 10 | 0 | 1 | 0 | läuft |
| 14 bis 15 | 0 | von 1 auf 0 | von 0 auf 1 | läuft noch, bis er weg ist |
| 15 bis 18 | 0 | 0 | 1 | steht still |
| 18 | 0 | von 0 auf 1, in einem Schlag | von 1 auf 0 | beginnt von vorn |

**SZ-16 im Ganzen**, unter A überall, Leertaste bei 0:00, 1:00 und 2:00, Regler 1 bei 0:30 auf 0.5:

| Zeit | wobble | hue | dissolve |
| --- | --- | --- | --- |
| 0:29 | 0.0 | 0.0 | 0.0 |
| 0:31 | 0.5 | 0.0 | 0.0 |
| 1:04 | 0.65 | 0.05 | 0.0 |
| 1:08 | 0.8 | 0.1 | 0.0 |
| 2:10 | 0.55 | 0.05 | 0.5 |
| 2:20 | 0.3 | 0.0 | 1.0, und `Clear` geht an `world` |
| 2:30 | 0.3 | 0.0 | 1.0 |

## Was der Bau an entschiedenen Regeln ändert

- [[72-sources]] sagt im Text: „Cues, Presets und Bindings rechnet das Modell nicht; ein Drehbuch schreibt, was ein Cue tut“. Das fällt weg; keine Regel dort ändert ihren Satz. Der Kasten `library` an `Cues`, `Presets` und `Bindings` geht.
- [[63-transitions]] hält Gewichte aus der Show im Kasten `show-engine` offen; dieser Teil geht, und was `Send` an einen Eingang mit `:from` schickt, ist jetzt ein Fehler (N38). Es bleiben die Wirkungen in zwei Zweigen, die zugleich laufen ([[FADE-39]]), das Gewicht im Zweig lesbar, die Schwelle für kleine Gewichte und die Spur einer Timeline.
- [[SRC-08]] und [[FILE-40]] nennen in ihrem Text, dass ein Cue im Modell nichts tut; der Text wird angepasst, die Sätze bleiben.
- `docs/conventions.md` nennt die neuen Zeilen des Drehbuchs (T1).
- Die Seiten von SZ-01 und SZ-16 bekommen unter K1 A die erste Leertaste in ihre Tabelle.
- Im Korpus bekommt `SZ-01-cues-und-takt-modul` die drei Bilder `intro-bild`, `drop-bild` und `break-bild`, jedes ein paar Zeilen lang; sonst ändert sich kein Programm.

## Belege

- Die Zahlen kommen aus dem Programm, das unter „Womit ich gerechnet habe“ steht; die Island `welt` aus F4 mit der Zeile `;; @ 14 welt cmd (Clear)` ist im Modell auf 2cdd25e1 gerechnet.
- Heute hält `SZ-01` an `Cues` (Zeile 14 des Moduls) und im Wurzelmodul an den drei Bildern, die keine Datei erklärt. `SZ-16` hält nach dem Paket noch an `Venue`, `pen-overlay` und den Typen des Stifts, `SZ-17` ebenso.
- Vorbilder: QLab (Abspielkopf vor dem ersten Cue, Escape als Panic) und ETC Eos (Tracking; was von Hand steht, bleibt, bis ein Cue den Kanal bewegt) nach `research/research-showcontrol.md`, A10 und A14; das Umgreifen am Regler nach `spec-v0.2.md`, Tabelle der Engines („Soft-Takeover“).

## Nachtrag, 25.12.2026, 03:23 UTC

Aus der Durchsicht des Baus mit frischem Kontext (PR 743). Alle zehn Karten waren da beantwortet; an den Antworten ändert sich nichts.

1. **N21 bekommt einen neuen Wortlaut.** Löscht ein Swap den aktiven Cue 2 und ändert er zugleich `w` in Cue 1 von 0,25 auf 0,75, bewegt sich nichts (K10, A). Nach dem alten Satz käme der neue Wert auch beim nächsten Go nicht an, denn er kommt vom selben Cue wie vorher; W1 sagt aber, dass der Stand am neuen Cue gilt. Mit dem neuen Satz holt das nächste Go ihn nach. In jedem anderen Fall gibt er dasselbe:

- **N21 (W1, P4)** „Ein `Go` bewegt jedes Control, das der neue Cue selbst setzt oder dessen Wert im Stand jetzt ein anderer ist oder von einem anderen Cue kommt als vorher.“

2. **Umnummerieren** steht oben beim Plan des Swaps. Bis `:was` kommt, ist ein Cue mit einer neuen Nummer für den Swap ein gelöschter und ein neuer, auch der aktive: Das Bild bleibt, sein wartendes `:then` entfällt, und `(Go Main)` geht zum ersten, der auf ihn folgte. B2 Regel 5 verlangt für diesen Fall `:was` oder eine Bestätigung; das bringt der Plan.
3. **Die Folge der Aktionen in N59** gilt so: erst die aller Drucke eines Ticks, dann die hinter `:then`, die in diesem Tick dran sind. `(Go L)` und `(Go M)` im selben Tick, beide ohne `:fade`, schicken das `:do` von `L`, das `:do` von `M`, dann das `:then` von `L`.
4. **Ein Neustart des Hosts** ist nicht Teil des Pakets: Was dann mit dem aktiven Cue, den Fadern und Panic geschieht, sagt kein Satz.
