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
3. Sechs Punkte bekommen eine Karte: ob man am Anfang einmal Go drückt (K1), wer gewinnt, wenn du am Regler warst (K2), was ein Regler tut, der woanders steht als der Wert (K3), ob die Leinwand geleert wird, wenn du den Cue abbrichst (K4), was Escape tut (K5), und wie schnell ein Look nachkommt, den du live änderst (K6). Überall empfehle ich A.
4. Ohne Karte entscheidet dein Merge fünf Wurzeln und Konflikte, dreizehn kleine Fragen und sieben Folgerungen. 45 Sätze kommen neu dazu.
5. SZ-01 hält danach nirgends mehr: Es ist die erste Show mit Cues, die das Modell von Anfang bis Ende rechnet. In SZ-16 und SZ-17 fällt alles weg, was am Pult hing.

## Worum es geht

**Umfang.** Was `SZ-01`, `SZ-16` und `SZ-17` mit der Show tun, und die Sätze dazu, die B2 und W9 „nach NK“ gegeben haben: was mit einer laufenden Blende geschieht, deren Ziel sich ändert, was mit einer Liste, deren aktiver Cue gelöscht wird, und wie ein Enum-Control seine Gewichte liefert.

**Grenze.**

| Was | Wohin |
| --- | --- |
| Playbacks mit Prioritäten, `Release`, `Park`, `Blind`, `Store`, `:combine`, `:limit`, Gruppen, Modulatoren mit `:start` und `:stop`; Rechte und `:owner` | ein späteres Paket der Show. Kein Szenario benutzt sie; `09`, `30` und das Projekt tun es |
| `Back`, `Undo GO`, `Skip`, Vorlauf und Nachlauf, ein Cue, der den nächsten von selbst auslöst | ebenso. Zurück geht mit `(Go Main :cue 1)` |
| Eine Timeline oder ein Programm, das einen Cue auslöst: `(send (Go Main) -> show)` | ein späteres Paket, wenn Pull Request 547 (Timeline und Zustände) auf `main` ist. Auch der lässt offen, „wer gewinnt, wenn Timeline und Mensch denselben Regler bewegen (NK)“ |
| Knöpfe und Pads: `midi-note`, OSC und Touch in `Bind`; ein Lernmodus | kommt mit dem Pult, nach denselben Sätzen |
| Wie das Pult aussieht: `Panel`, `CueList`, die Vorschau des nächsten Cue | Oberfläche, nicht Sprache |
| Umnummerieren mit `:was` | mit dem Plan des Swaps (B2 Regeln 5 und 6) |
| Wann `:on-cue` eine Datei lädt ([[FILE-40]]) | bleibt, wie es ist: Ein Drehbuch schreibt, wann der Inhalt da ist |

**Stand.** Das Modell hält an `Presets`, `Cues` und `Bindings` im Kasten `library`. Ein Drehbuch schreibt heute selbst, was ein Cue täte, als Zeile für einen Fader oder einen Eingang ([[72-sources]]); Gewichte aus der Show hält es im Kasten `show-engine` offen ([[63-transitions]]).

**Womit ich gerechnet habe.** Mit einem kleinen Programm, das nur die Sätze unten kennt: `show` mit 120 Hz, dazu ein Leser wie `main` mit 60 Hz. An `:slew` gibt es dieselben Zahlen wie das Modell ([[SRC-14]]). Alle Zahlen sind auf drei Stellen gerundet. In den Beispielen heißt `;; @ k`: nach k/120 Sekunden; was dort geschieht, sieht `main` im ersten Tick danach, bei k = 2 in Tick 2, bei k = 4 in Tick 3 ([[ISLAND-03]]). `(Go Main)` in einer solchen Zeile ist ein Druck am Pult (T1).

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus (ADR-0079). Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es.

**Zusagen.** Ein Go, ein Regler und eine Taste sind Eingänge der Island `show` wie heute ein Fader; ein Tick bleibt wiederholbar ([[ZS-10]]). Was `show` weiß (aktiver Cue, laufende Blenden, was hinter `:then` wartet), ist nach B2 Zustand, „exakt“ und geht über einen Swap mit ([[ZS-26]], N36); eine Liste, die eine Fassung neu bringt, beginnt ohne aktiven Cue ([[ZS-27]]). Dass ein Enum-Control in der Blende in jedem Tick neue Gewichte liefert, muss das inkrementelle Rechnen sehen ([[ZS-30]]): Ein `xfade` darüber steht in dieser Zeit nicht.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Steht am Anfang schon Cue 1? | **K1** | `SZ-17`, `SZ-01`, `SZ-16` | A: Der erste Druck auf Leertaste lässt in SZ-17 den Wald wachsen. B: Er löst schon „Wind“ aus, und der Wald kommt nie; dafür spart man in SZ-01 und SZ-16 den Druck vor Beginn | keiner |
| F2 Du warst am Regler, dann kommt ein Cue | **K2** | `SZ-16` | A: Der Sturm nimmt Wobble mit auf 0,8. B: Wobble bleibt, wo deine Hand es ließ, bis du es freigibst | keiner |
| F3 Der Regler steht woanders als der Wert | **K3** | `SZ-16`, `SZ-17` | A: Der Wert geht zum Regler. B: Der Regler tut nichts, bis er am Wert vorbeikommt | keiner |
| F4 Cue 3 abgebrochen: Wird die Leinwand trotzdem geleert? | **K4** | `SZ-16` | A: Julias Bild bleibt. B: Es ist nach 20 Sekunden weg | B2 Regel 2 nennt „wartende Folge-Aktionen“ als Zustand und sagt nicht, wann sie entfallen |
| F5 Was tut Escape? | **K5** | `SZ-16`, `SZ-17` | A: schwarz, still, und nichts läuft weg. B: Das Bild bleibt, nur die Cue-Liste hält an. C: zurück zu Cue 1 | keiner |
| F6 Du änderst live den Look, der gerade steht | **K6** | `SZ-16` | A: Das Bild geht in einer halben Sekunde mit. B: Es springt. C: Es braucht so lange wie der Cue, hier acht Sekunden | B2 Regel 2: „Der Übergang morpht … es springt nichts“, ohne Dauer; B widerspricht ihm |
| W1 bis W5 | keine | | was entschiedener Text beantwortet oder wo er sich ändert | jeweils genannt |
| P1 bis P13, T1, Z1 bis Z7 | keine | | kleine Fragen und Folgerungen | |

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

**Sätze:** N9; unter B „Beim Start ist der erste Cue jeder Liste aktiv; seine Aktionen laufen nicht.“

### F2 Du warst am Regler, dann kommt ein Cue (K2)

**Warum es offen ist.** In `SZ-16` schiebst du bei 0:30 Regler 1 hoch, die Striche zittern. Bei 1:00 kommt Cue 2 „Sturm“ mit `wobble 0.8` in acht Sekunden. Die Seite erwartet „in 8 s zum Look `storm`: Wobble 0,8, Farbton 0,1“. Das Projekt schreibt dagegen `(Bind (midi-cc 1) wobble :as :live)`, und dort galt: Solange der Regler hält, wirkt kein Cue auf das Control.

**Antworten.**

- **A (Empfehlung) Es gilt, was zuletzt geschah.** Der Cue nimmt den Fader von dort mit, wo du ihn gelassen hast. Bewegst du ihn wieder, hast du ihn wieder, auch mitten in der Blende. Setzt der neue Cue ein Control nicht, bleibt es, wo deine Hand es ließ.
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

**Sätze:** N16 und N17; unter B „Ein Control, das eine Hand bewegt hat, bewegt kein Cue, bis `(Release c)` es freigibt.“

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

In `SZ-17` hängt an `(midi-cc 1)` die Neigung des Waldes, ohne `:slew`. Unter A ruckt der Wald beim ersten Anfassen, wenn der Regler nicht steht, wo der Wert ist; `:slew` nimmt den Ruck weg.

**Grund für A.** Der Regler tut immer etwas, und du siehst sofort, was. `:slew` ist schon dafür da, „dass ein Control nicht springt“ ([[SRC-24]]).

**Gegenposition.** `spec-v0.2.md` sah B vor („Soft-Takeover“), und ein Sprung vor Publikum kann schlimmer sein als ein Regler, der einen Moment nichts tut. Wenn du das am `Bind` einstellen willst, kommt es später als Angabe dazu; ohne Angabe bliebe es bei A.

**Sätze:** N31. Unter B: „Ein Wert aus einem `Bind` bewegt den Fader erst, wenn er zwischen dem vorigen und dem neuen Stand des Reglers liegt oder dieser `Bind` ihn zuletzt bewegt hat.“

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

**Sätze:** N27 und N28; unter B entfällt N28.

### F5 Was tut Escape? (K5)

**Warum es offen ist.** `SZ-16` und `SZ-17` schreiben `(Bind (key :escape) (Panic))`, die Seite sagt nur „Escape ist Panik“. Der Entwurf v4 nannte zweierlei: „Panic ist ein Override auf Schwarz“ und eine Panic-Taste der Ausgangsstufe, „lokal und sofort“. Entschieden ist davon nichts.

**Antworten.**

- **A (Empfehlung) Schwarz und still, und nichts läuft weg.** Alle Bilder werden schwarz, aller Ton verstummt, jede Blende hält an, wo sie steht, und was hinter `:then` wartet, entfällt. Noch einmal Escape, und das Bild ist wieder da. Das Programm rechnet im Dunkeln weiter; Licht aus DMX bleibt, damit auf der Bühne niemand im Finstern steht.
- **B Nur die Cue-Liste hält an.** Blenden bleiben stehen, `:then` entfällt, Bild und Ton laufen weiter.
- **C Zurück zu Cue 1**, sofort und ohne seine Aktionen.

**An den Programmen.**

| | A | B | C |
| --- | --- | --- | --- |
| `SZ-16`, 2:05, Cue 3 zu früh, Escape | schwarz; noch einmal Escape: das halb verblasste Bild, ein Viertel weg, nichts gelöscht | das halb verblasste Bild bleibt stehen, nichts gelöscht | der Look `calm`, alle Striche da |
| `SZ-17`, der Vogel fliegt aus dem Bild | schwarz, der Vogel fliegt im Dunkeln weiter | nichts, dort blendet kein Cue | nichts Sichtbares, die Cues dort setzen kein Control |
| Auf der Wand steht etwas, das niemand sehen soll | weg | bleibt | bleibt |

**Grund für A.** Es ist die einzige Antwort, die in jeder Show etwas tut, und sie macht nichts kaputt: Du kannst im Dunkeln den richtigen Cue holen und dann wieder aufmachen. In QLab ist Escape fest auf Panic gelegt, und auch dort verschwindet alles.

**Gegenposition.** Wer Escape aus Gewohnheit drückt, steht unter A im Schwarzen. Unter B sieht das Publikum nichts von der Panik.

**Sätze:** N33 bis N35; unter B entfallen N34 und N35, unter C lautet N33 „`(Panic)` macht in jeder Liste den ersten Cue aktiv, ohne Blende und ohne seine Aktionen.“

### F6 Du änderst live den Look, der gerade steht (K6)

**Warum es offen ist.** Cue 2 steht, und du änderst im Text `(Preset storm {wobble 0.8 …})` auf `0.5`. B2 sagt, dass das sofort gilt: „Eine Änderung an den Daten ändert deshalb sofort das Ziel“, und dass es nicht springt: „**Der Übergang morpht** nach den Regeln der Spezifikation (`:update-fade`, Diskretes nach `:snap`); es springt nichts.“ Wie lange `:update-fade` ohne Angabe dauert, steht nirgends.

**Antworten.**

- **A (Empfehlung) In einer halben Sekunde.** Wer es anders will, schreibt `(Cues Main :update-fade 2.0 …)`.
- **B Sofort**, wie ein Literal im Programm (W9). Das ändert B2.
- **C So lange wie die Blende des Cues, der den Wert setzt**, hier acht Sekunden.

**An `SZ-16`**, du speicherst bei 1:30:

| Zeit | A | B | C |
| --- | --- | --- | --- |
| 1:30,00 | 0.8 | 0.5 | 0.8 |
| 1:30,25 | 0.65 | 0.5 | 0.791 |
| 1:30,50 | 0.5 | 0.5 | 0.781 |
| 1:38 | 0.5 | 0.5 | 0.5 |

Unter B steht 0.5 so wie da, wenn das Control kein `:slew` hat; mit `:slew 0.2` wie in `SZ-16` gleitet es in 0,06 s.

**Grund für A.** Beim Tippen siehst du gleich, was du getan hast, und das Publikum sieht keinen Sprung. Unter C dauert jeder Versuch acht Sekunden.

**Gegenposition.** Eine halbe Sekunde ist eine Zahl, die ich gewählt habe; kein Text und keine Show nennt eine.

**Sätze:** N38 und N39.

## Wurzeln und Konflikte ohne Karte

**W1 Ein Cue speichert nur, was sich ändert; der Rest läuft weiter.** Entschieden durch B2: „Der Beitrag eines Stacks ist der getrackte Stand am aktiven Cue, gerechnet aus den Deklarationen, wie sie jetzt sind“. Springst du im Projekt gleich zu Cue 4, gilt `sturm-kraft` aus Cue 2 trotzdem, als hättest du 1 bis 3 gespielt; springst du zurück zu Cue 1, ist es wieder weg. Ob ein Sprung zählt, wie Durchspielen, hatte N30.6 im Korpus gefragt und „braucht eine Einstellung pro Liste“ dazugeschrieben; ich lege keine Einstellung an, denn kein Programm benutzt sie. Sätze N13 bis N16.

**W2 Ein Enum-Control blendet mit.** Entschieden durch W9: „Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle, mit derselben Dauer wie die Zahlen daneben. Die Lesart als einfacher Wert springt weiter nach `:snap`.“ So blendet in SZ-01 Cue 2 mit `:fade 2.0` das Intro in zwei Sekunden, vier Schlägen, in den Drop. Offen waren die Schreibweise und wann der einfache Wert springt. Empfehlung: Es bleibt bei `(control szene)`. Als erstes Argument eines `xfade` gibt es die Gewichte, überall sonst den neuen Wert, und der gilt ab dem Go. So beginnt ein Ton, der am Wert hängt, mit dem Bild, das hereinblendet, und nicht erst in der Mitte, wie v0.2 es wollte. Wer die Gewichte unter einem Namen verliert, bekommt einen Hinweis (P9). Die Angabe `:snap` selbst kommt nicht, solange kein Programm sie braucht; das ist enger als W9 und B2, die sie nennen. Eine Karte bekommt der Punkt nicht, weil kein Szenario ein Enum-Control anders liest als im `xfade`. Sätze N20 bis N23.

**W3 `:start` und `:stop` kommen nicht.** B2 Regel 4 und N11 in `nd-abschluss.md` nennen `:start` an einem Cue; es „heißt schon ‚starte diese Abläufe‘“. Seit [[ADR-0134]] hat ein Ablauf aber keinen Namen in der Show (R5), und „Wie ein Cue einen Ablauf startet, entscheidet das Paket der Cues“. Empfehlung: mit `Send`. So machen es alle 15 Cues von SZ-17: `(Send buehne cmd (Los "wald"))`, und in `buehne` beginnt ein Ablauf oder eine Animation. `:start [puls]` für einen Modulator bringt das Paket, das Modulatoren bringt. Bis dahin hält das Modell daran im Kasten `library`.

**W4 Ein Cue löst seine Aktionen nur aus, wenn er selbst aktiv wird.** B2 Regel 4: „Aktionen werden nur durch ein Bedien-Event scharf“. Springst du über Cue 2 und 3 hinweg, laufen deren `:do` und `:then` nicht (N29.4 und N29.6 im Korpus: ein übersprungener Cue soll den Projektor nicht einschalten). Ändert ein Swap die Aktionen des aktiven Cues, wirken sie beim nächsten Go auf ihn; was schon wartet, wartet mit dem alten Text weiter. Sätze N29 und N37.

**W5 Zwei Sätze des Modells bekommen Gesellschaft.** [[SRC-16]] sagt: „Bis etwas den Fader eines Controls bewegt, steht er auf dem `:default`, und von diesem Wert geht `show` aus.“ Das Etwas kann jetzt auch ein Cue sein; der Satz bleibt. `:range` und `:slew` gelten hinter allem, wie für die Hand ([[SRC-11]], [[SRC-15]]).

## Kleine Fragen

**P1 Go nach dem letzten Cue.** Empfehlung: Es tut nichts. Verworfen: wieder von vorn; ein Druck zu viel am Ende der Show soll nicht das Intro zeigen. Satz N11.

**P2 Go, während die Blende noch läuft.** Empfehlung: Der neue Cue beginnt sofort, von dort, wo die Fader gerade stehen. Was er nicht bewegt, blendet in seiner alten Zeit zu Ende. Zweimal Leertaste sind also zwei Cues weiter; eine Sperre gegen den doppelten Druck gehört an die Taste und kommt, wenn eine Show sie braucht. Satz N24.

**P3 Was gleitet und was springt.** Empfehlung: Es gleitet, was die Bibliothek mischen kann (`Lerp`: `Float`, Farben, Vektoren), gleichmäßig wie `:slew` und `:time`. Ein Enum liefert Gewichte. Alles andere, etwa `Int`, `Bool` und `String`, springt beim Go. Eine weichere Kurve kommt später als Angabe `:ease` dazu. Sätze N18 bis N20.

**P4 Preset und `:set` zugleich.** Der Korpus fragt: „Zwei Wege für dasselbe“ (P.17). Empfehlung: Beide bleiben, wie im Projekt; `:recall` ruft einen Look, `:set` setzt einzelne Werte darüber. Satz N13.

**P5 Namen.** Empfehlung: Ein Preset heißt nur hinter `:recall` so; ein Operator oder ein Enum-Fall mit demselben Namen stört nicht (P.18). Zwei Presets eines Programms mit demselben Namen und zwei Cues einer Liste mit derselben Nummer sind `E-CUE-01`. Was in einer Aktion steht, wird aufgelöst wie im Code: Wer `(Send world …)` schreibt, braucht `(use …)` (P.19, [[70-modules]]). Sätze N4 bis N6.

**P6 Zwei Cue-Listen am selben Control.** Es gilt der Satz aus K2: was zuletzt geschah. Geht eine Liste so weit zurück, dass kein Cue bis dahin das Control setzt, geht es auf den Wert, den es an der anderen hat, sonst auf seinen `:default`; hat es keinen, bleibt es stehen. Satz N16.

**P7 Werte prüfen.** Empfehlung: Ein Wert hat den Typ des Controls (`E-TYP-09`), liegt in seinem `:range` (`E-QUELLE-01`) und wird außerhalb eines Ticks gerechnet, wie der `:default` ([[PORT-37]]): `{wobble (* 0.5 1.6)}` geht, `{wobble (control hue)}` ist `E-FREI-01`. Sätze N7 und N8.

**P8 `:do` und `:then`.** B2 nennt beide. Empfehlung: `:do` geschieht beim Go, `:then` am Ende der Blende. Ohne `:fade` ist das derselbe Tick. Fasst du in der Blende einen Regler an, kommt `:then` trotzdem zur selben Zeit; es zählt die Uhr des Cues, nicht der einzelne Fader. Hinter beiden steht nur `Send`, ein Cue löst also keinen anderen aus. `main` kann man nichts schicken, denn es hat keine Eingänge; ein Programm ohne eigene Island merkt einen Cue an seinen Controls. Sätze N25 bis N27.

**P9 Zwei Hinweise.** Empfehlung: `W-HINWEIS-35`, wenn ein Cue mit `:fade` ein Enum setzt, das ein `xfade … :time` mit eigener Zeit blendet; W9 hat ihn bestellt („Lint ‚Cue mit `:fade` setzt ein Enum, das mit eigener Zeit geblendet wird‘“). `W-HINWEIS-36`, wenn ein solches Enum erst einen Namen bekommt, `(let [s (control szene)] (xfade s …))`: Dann springt das Bild, und niemand sieht am Text, warum. Sätze N42 und N43.

**P10 Regler und Tasten.** Empfehlung: `(midi-cc 1)` ist der Regler 1 an jedem MIDI-Gerät und Kanal, unten die untere, oben die obere Grenze von `:range`. `(key :space)` ist die Leertaste, `(key :escape)` Escape, sonst der Name der Taste, wie ihn auch `Keyboard` nennt ([[DEVICE-29]]), klein geschrieben: `(key :a)`, `(key :arrowright)`. Eine Taste löst einmal je Druck aus, nicht noch einmal, solange sie gehalten wird. Sätze N30 bis N32.

**P11 Was nicht in einen `Bind` passt.** Ein Regler braucht ein Control vom Typ `Float` mit `:range`, eine Taste eine Aktion; sonst `E-CUE-03`. Satz N44.

**P12 Der aktive Cue fehlt nach einem Swap.** B2 hat das offen gelassen. Empfehlung: Alles bleibt stehen, wo es steht, und das nächste Go geht zu dem Cue, der in der alten Fassung nach ihm kam und noch da ist; gibt es keinen, tut es nichts. Satz N40.

**P13 Mehreres im selben Augenblick.** Empfehlung: Was in einem Tick von `show` ankommt, gilt der Reihe nach; danach sendet `show` erst die Controls, dann die Aktionen. Zweimal `(Go Main)` in einem Tick sind zwei Cues, und die Aktionen beider gehen hinaus. Satz N41.

### Frage an die Werkzeuge

**T1 Wie ein Drehbuch die Hand am Pult schreibt.** Bisher gibt es Zeilen für Geräte, Eingänge, Fader und Trigger ([[ADR-0091]]). Empfehlung: Eine Zeile kann auch eine Aktion sein, `;; @ k (Go Main)`, `;; @ k (Go Main :cue 1)`, `;; @ k (Panic)`, oder eine Quelle aus einer Deklaration `Bindings`, `;; @ k Desk (key :space)` und `;; @ k Desk (midi-cc 1) 0.5`. Der Wert eines Reglers ist wie bei `MidiIn` schon durch 127 geteilt ([[DEVICE-25]]). Der Selbsttest baut eine Zeile mit einer Quelle, die `Desk` nicht hat; `check` muss sie melden.

## Folgerungen zum Bestätigen

- **Z1** Ein Leser merkt von einer Blende nur, dass sich der Wert des Controls ändert. `(changed? (control hue))` ist in jedem Tick der Blende wahr.
- **Z2** Ein Zweig des `xfade` rechnet, solange sein Fall ein Gewicht hat ([[FADE-13]]). In SZ-01 beginnt der Drop mit dem ersten Bild nach dem Go und läuft im Break noch einen halben Schlag, bis Cue 3 fertig geblendet hat. Kommt der Drop zurück, bevor er ganz weg war, beginnt er nicht von vorn; `(entered?)` ist dann nicht wahr.
- **Z3** Ein `xfade` mit `:time` nimmt den einfachen Wert und blendet mit seiner eigenen Zeit; `07` behält so seinen Stand.
- **Z4** `Go`, `Send` und `Panic` sind nur in Deklarationen der Show Aktionen. Ein eigener Enum-Fall `(Go)`, wie in SZ-07, stört nicht.
- **Z5** Ein Go steht mit seinem Ziel im Journal (N16 in `nd-abschluss.md`), damit es beim Nachspielen denselben Cue trifft. Das Modell hat kein Journal; die Engine hält sich daran.
- **Z6** `show` sendet Zahlen als `Float`, also mit 32 Bit; die Summe der Gewichte kann im letzten Bit von 1 abweichen, und `xfade` teilt ohnehin durch sie ([[FADE-17]]).
- **Z7** Ein Swap, der nur Presets oder Cues ändert, ändert keine Zelle des Programms (W8, [[SWAP-02]]).

## Neuer Wortlaut

Der Bau legt die Sätze als Regeln `CUE-n` im neuen Kapitel `99-cues` ab, einen Satz je Regel; N33 bis N35 zeigt eine Funktion des Modells in einer Sitzung, wie bei den Ausgängen der Geräte. Wo eine Karte eine andere Antwort bekommt, gilt der Satz unter ihr.

### Presets und Cues schreiben

- **N1** „`(Presets name (Preset p {c v …}) …)` erklärt Presets; ein Preset `p` hat für jedes genannte Control `c` den Wert `v`.“
- **N2** „`(Cues l (Cue k "titel" angaben…) …)` erklärt die Cue-Liste `l`; ein Cue heißt nach seinem ersten Argument `k`, einer Zahl oder einem Namen, und der Titel darf fehlen und ändert nichts am Rechnen.“
- **N3 (B2)** „Die Reihenfolge der Cues ist die im Text.“
- **N4 (P5)** „Zwei Cues einer Liste mit demselben ersten Argument und zwei Presets eines Programms mit demselben Namen meldet der Prüfer mit `E-CUE-01`.“
- **N5 (P5)** „Nennt `:recall` kein Preset, `Go` keine Cue-Liste oder `:cue` keinen Cue dieser Liste, meldet der Prüfer `E-CUE-02`.“
- **N6 (P5)** „Steht in den geschweiften Klammern eines Presets oder hinter `:set` ein Name, der kein Control ist, meldet der Prüfer `E-PORT-03`.“
- **N7 (P7)** „Ein Wert für ein Control hat dessen Typ; liegt er außerhalb seines `:range`, meldet der Prüfer `E-QUELLE-01`.“
- **N8 (P7)** „Die Werte in Presets und Cues, `:fade`, `:update-fade` und was eine Aktion schickt, wertet der Host außerhalb eines Ticks aus.“

### Go

- **N9 (F1)** „Vor dem ersten `Go` einer Liste ist kein Cue aktiv, und kein Cue bewegt einen Fader.“
- **N10** „`(Go l)` macht den Cue aktiv, der in der Liste `l` auf den aktiven folgt, und den ersten, wenn keiner aktiv ist; `(Go l :cue k)` den Cue `k`.“
- **N11 (P1)** „Ist der letzte Cue aktiv, tut `(Go l)` nichts.“
- **N12** „Ein `Go` wirkt in dem Tick von `show`, in dem es ankommt.“
- **N13 (P4)** „Ein Cue setzt, was das Preset hinter `:recall` hat, und darüber, was hinter `:set` steht.“
- **N14 (W1)** „Der Stand einer Liste an einem Cue hat für jedes Control, das er oder ein Cue vor ihm setzt, den Wert des letzten davon.“
- **N15 (W1)** „Ein `Go` bewegt jedes Control, das der neue Cue selbst setzt oder dessen Wert im Stand jetzt von einem anderen Cue kommt als vorher.“
- **N16 (P6)** „Fehlt im Stand am neuen Cue ein Control, das im Stand davor war, bewegt das `Go` es auf den Wert, den es im Stand einer anderen Liste hat, bei mehreren der, die zuletzt ein `Go` bekam, und sonst auf seinen `:default`.“
- **N17 (F2)** „Ein Cue bewegt den Fader eines Controls wie eine Hand; es gilt, was ihn zuletzt bewegt hat.“

### Blenden

- **N18 (P3)** „Mit `:fade t` steht der Fader s Sekunden nach dem `Go` auf `(lerp a b (/ s t))`, mit dem Wert `a` beim `Go` und dem neuen Wert `b`, und ab `t` Sekunden auf `b`; ohne `:fade` und mit `t` höchstens 0 sofort.“
- **N19 (P3)** „Hat der Typ eines Controls kein `Lerp` und ist er kein Enum, steht der Fader sofort auf dem neuen Wert.“
- **N20 (W2)** „Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle, mit derselben Dauer wie die Zahlen daneben.“
- **N21 (W2)** „In der Blende geht das Gewicht des neuen Falls von seinem Wert beim `Go` gleichmäßig auf 1 und jedes andere auf 0.“
- **N22 (W2)** „Die Gewichte liest, wer `(control c)` oder `(port show c)` geradewegs als erstes Argument eines `xfade` ohne `:time` schreibt; überall sonst ist das Control in der Blende schon der neue Wert.“
- **N23 (W2)** „Setzt ein Cue denselben Fall mit einem anderen Payload, gilt der neue Payload ab dem `Go`, und die Gewichte bleiben.“
- **N24 (P2)** „Bewegt etwas ein Control in seiner Blende, endet sie, und das Neue beginnt, wo der Fader steht.“

### Aktionen

- **N25 (P8)** „Hinter `:do` und `:then` steht ein Vektor von Aktionen `(Send i p v)`; jede schickt `v` von `show` an den Eingang `p` der Island `i`.“
- **N26 (P8)** „Die Aktionen hinter `:do` geschehen im Tick des `Go`.“
- **N27 (F4)** „Die Aktionen hinter `:then` geschehen, sobald seit dem `Go` die Zeit hinter `:fade` um ist, und ohne `:fade` im Tick des `Go`.“
- **N28 (F4)** „Wird davor ein Cue derselben Liste aktiv, entfallen sie.“
- **N29 (W4)** „Ein `Go` löst nur die Aktionen des Cues aus, den es aktiv macht.“

### Am Pult

- **N30 (P10)** „`(Bind (midi-cc n) c)` hört auf den Regler `n` jedes MIDI-Geräts auf jedem Kanal.“
- **N31 (F3, P10)** „Kommt von ihm ein Wert `w` zwischen 0 und 1, steht der Fader von `c` auf `(lerp lo hi w)`, mit den Grenzen `lo` und `hi` seines `:range`.“
- **N32 (P10)** „`(Bind (key :t) a)` löst die Aktion `a` bei jedem Druck auf die Taste einmal aus, deren Name `KeyboardEvent.key` in Kleinbuchstaben `t` ist; `:space` ist die Leertaste.“
- **N33 (F5)** „`(Panic)` lässt jeden Fader stehen, wo er steht, und was hinter `:then` noch wartet, entfällt.“
- **N34 (F5)** „Nach `(Panic)` zeigt jeder Ausgang für Bild Schwarz und jeder für Ton Stille, bis `(Panic)` noch einmal kommt.“
- **N35 (F5)** „Das Programm rechnet dabei weiter, und Cues, Regler und Tasten wirken.“

### Swap

- **N36 (B2)** „Ein Swap lässt den aktiven Cue jeder Liste, jeden Fader und jede laufende Blende, wie sie sind.“
- **N37 (W4)** „Was hinter `:then` schon wartet, geschieht nach einem Swap, wie es beim `Go` im Text stand; neue Aktionen am aktiven Cue wirken erst beim nächsten `Go` auf ihn.“
- **N38 (F6)** „Ändert ein Swap am aktiven Cue den Wert eines Controls im Stand seiner Liste und hat sie es zuletzt bewegt, geht der Fader in der Zeit hinter `:update-fade` auf den neuen, auch aus einer laufenden Blende.“
- **N39 (F6)** „Ohne `:update-fade` an `Cues` sind es 0.5 Sekunden.“
- **N40 (P12)** „Fehlt der aktive Cue in der neuen Fassung, bleibt jeder Fader stehen, und `(Go l)` macht den ersten Cue aktiv, der in der alten Fassung auf ihn folgte und noch da ist.“

### Reihenfolge und Befunde

- **N41 (P13)** „Was in einem Tick von `show` ankommt, gilt in der Folge, in der es ankam; danach sendet `show` die Controls und dann die Aktionen, beide in der Folge, in der sie entstanden.“
- **N42 (P9)** „Setzt ein Cue mit `:fade` ein Enum-Control, das ein `xfade` mit `:time` blendet, gibt der Prüfer am Cue den Hinweis `W-HINWEIS-35`.“
- **N43 (P9)** „Ist das erste Argument eines `xfade` ein Name für ein Enum-Control, das ein Cue mit `:fade` setzt, gibt der Prüfer am `xfade` den Hinweis `W-HINWEIS-36`.“
- **N44 (P11)** „Steht hinter `(midi-cc n)` etwas anderes als ein Control vom Typ `Float` mit `:range` oder hinter `(key :t)` keine Aktion, meldet der Prüfer `E-CUE-03`.“
- **N45 (P8)** „Nennt `Send` keinen Eingang einer Island oder einen mit `:from`, meldet der Prüfer `E-PORT-04`.“

## Beispiele

Die zu N9, N17, N24, N27, N28 und N31 stehen oben bei F1 bis F4. `w` ist überall ein Control mit `:default 0.0` und `:range [0 1]`, `M` eine Liste.

| Satz | Programm und Zeilen | Ergebnis |
| --- | --- | --- |
| N1, N13 | Preset `sturm {w 0.8 h 0.1}`; Cue 1 `:recall sturm :set {h 0.4}`; `@ 0 (Go M)` | `w` 0.8, `h` 0.4 |
| N2, N3, N10 | Cue `12.5` mit 0.25, danach im Text Cue `3` mit 0.5; zweimal `(Go M)` | erst 0.25, dann 0.5 |
| N4 | `(Cue 1 …) (Cue 1 …)` in einer Liste | `E-CUE-01` am zweiten |
| N5 | `(Cue 1 :recall strum)`; `(Bind (key :a) (Go M :cue 9))` ohne Cue 9 | je `E-CUE-02` |
| N6 | `{wobbel 0.8}`, das Control heißt `wobble` | `E-PORT-03` |
| N7 | `{w 1.5}`; `{w true}` | `E-QUELLE-01`; `E-TYP-09` |
| N8 | `{w (* 0.5 1.6)}`; `{w (control h)}` | 0.8; `E-FREI-01` |
| N11 | zwei Cues, 0.25 und 0.5; `(Go M)` bei k = 0, 2 und 4 | 0.0 0.25 0.5 0.5 0.5 |
| N12 | `@ 2 (Go M)`, ein Leser mit 120 Hz | liest den neuen Wert in Tick 3, wie bei einem Fader |
| N14, N15 | `projekt/ablauf`: Cue 1 `ruhe`, Cue 2 `sturm` mit `sturm-kraft 0.8`, Cue 3 nur die Szene, Cue 4 `ende`; `@ 0 (Go M :cue 4)` | wobble 0.3, hue 0.0, dissolve 1.0, `sturm-kraft` 0.8; dasselbe wie nach vier Go |
| N15 | dort Cue 1, von Hand hue 0.4, dann `(Go M :cue 3)` | hue 0.1, denn es kommt jetzt aus Cue 2 |
| N15, N17 | Cue 1 setzt `w`, Cue 2 nur `h`; nach Cue 1 von Hand `w` 0.6, dann `(Go M)` | `w` bleibt 0.6 |
| N16 | `projekt/ablauf`, nach Cue 2 zurück mit `(Go M :cue 1)` | `sturm-kraft` 0.0, sein `:default` |
| N16 | `M` setzt `w` in Cue 1 auf 0.25, `L` in Cue 1 auf 1.0, `M` in Cue 2 auf 0.5; Go `M`, Go `L`, Go `M` bei k = 0, 2, 4 | 0.0 0.25 1.0 0.5 |
| N16 | `L` Cue 1 setzt `w` 1.0; `M` Cue 1 setzt es nicht, Cue 2 auf 0.5; Go `L`, dann `M` Cue 2, dann `M` Cue 1 | 1.0, 0.5, 1.0 |
| N18 | Cue 1 mit 0.0, Cue 2 mit 0.8 und `:fade 0.1`; `(Go M)` bei k = 0 und 2 | 0.0 0.0 0.067 0.2 0.333 0.467 0.6 0.733 0.8 0.8 |
| N19 | ein Control `(Control n :default 1)`, Cue 2 mit `n 5 :fade 2.0` | 5 ab dem Go |
| N20, N21 | SZ-01 mit `:fade 0.1` statt 2.0, `(Go Abend)` bei k = 0 und 2 | Drop hat in den Ticks 1 bis 8 das Gewicht 0, 0.083, 0.25, 0.417, 0.583, 0.75, 0.917, 1; Intro den Rest auf 1 |
| N21, N24 | dazu Cue 3 „Break“ mit `:fade 0.05`, `(Go Abend)` bei k = 8 | in den Ticks 5 bis 8: Intro 0.417 0.25 0.083 0, Drop ebenso, Break 0.167 0.5 0.833 1 |
| N22 | `(if (= (control szene) (Drop)) 1 0)` neben N20 | 0 0 1 1 …, von Tick 2 an |
| N23 | Szene `(Titel "Akt 1")`, Cue 2 setzt `(Titel "Akt 2") :fade 2.0` | „Akt 2“ steht sofort da |
| N24 (P2) | Cue 1 `a` und `b` auf 1.0 in 0.2 s, Cue 2 nur `b` auf 0.0 in 0.05 s, bei k = 12 | `a` läuft weiter: 0.458 0.542 0.625 … 1.0 in Tick 13; `b` kehrt um: 0.458 0.417 0.25 0.083 0.0 |
| N24 | die Hand bei k = 8 in der Blende aus N18, die ihr Go hier bei k = 4 bekam, auf 0.5 | 0.0 0.0 0.0 0.067 0.2 0.5 0.5 … |
| N25, N26 | Cue 1 `:fade 0.1 :do [(Send welt cmd (Clear))]` in F4, `(Go M)` bei k = 2 | `Clear` geht bei k = 2 hinaus; `welt` liest es in Tick 3 |
| N29 | Sprung von Cue 1 zu Cue 3, Cue 2 hat `:do` | nichts geht hinaus |
| N45 | `(Send welt cdm (Clear))`; ein Eingang `(pen … :from huion)` | je `E-PORT-04` |
| N30, N31 | SZ-17, `schwung` mit `:range [-0.3 0.3]`; `@ 1 Pult (midi-cc 1) 0.75` | 0.15 |
| N32 | `@ 2 Desk (key :space)` in `SZ-16` | wie `@ 2 (Go Main)` |
| N33 | `(Panic)` bei k = 8 in F4 | dissolve bleibt auf 0.5, `Clear` kommt nicht |
| N34, N35 | SZ-16 bei 2:05 Escape, bei 2:10 noch einmal | Wand und Display schwarz von 2:05 bis 2:10; ein Strich, den Julia dazwischen malt, ist danach da |
| N36 | derselbe Text noch einmal gespeichert, mitten in der Blende aus N18 | dieselben Zahlen |
| N37 | Cue 3 läuft, der Swap streicht sein `:then` | `Clear` kommt trotzdem; beim nächsten Go auf Cue 3 nicht mehr |
| N38, N39 | F6 unter A | 0.8, nach 0,25 s 0.65, nach 0,5 s 0.5 |
| N38 | dasselbe, aber `wobble` hat zuletzt die Hand bewegt | es bleibt, wo die Hand es ließ |
| N40 | aktiv ist Cue 2 von 1, 2, 3; der Swap löscht 2 | nichts bewegt sich; Go macht 3 aktiv |
| N41 | zweimal `@ 2 (Go M)` bei 0.25 und 0.5 | 0.0 0.0 0.5; die Aktionen beider Cues gehen hinaus, die von Cue 1 zuerst |
| N42 | das Projekt: `(xfade (control szene) :time 3.0 …)`, und Cue 2 setzt `szene` mit `:fade 8` | `W-HINWEIS-35` am Cue |
| N43 | `(let [s (control szene)] (xfade s …))` in SZ-01 | `W-HINWEIS-36` am `xfade` |
| N44 | `(Bind (midi-cc 1) bpm)` ohne `:range`; `(Bind (key :a) wobble)` | je `E-CUE-03` |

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
- [[63-transitions]] hält Gewichte aus der Show im Kasten `show-engine` offen; dieser Teil geht. Es bleiben die Wirkungen in zwei Zweigen, die zugleich laufen ([[FADE-39]]), und die Spur einer Timeline.
- [[SRC-08]] und [[FILE-40]] nennen in ihrem Text, dass ein Cue im Modell nichts tut; der Text wird angepasst, die Sätze bleiben.
- `docs/conventions.md` nennt die neuen Zeilen des Drehbuchs (T1).
- Die Seiten von SZ-01 und SZ-16 bekommen unter K1 A die erste Leertaste in ihre Tabelle.
- Im Korpus ändert sich kein Programm.

## Belege

- Die Zahlen kommen aus dem Programm, das unter „Womit ich gerechnet habe“ steht; die Island `welt` aus F4 mit der Zeile `;; @ 14 welt cmd (Clear)` ist im Modell auf 2cdd25e1 gerechnet.
- Heute hält `SZ-01` nur an `Cues` (Zeile 14 des Moduls). `SZ-16` hält nach dem Paket noch an `Venue`, `pen-overlay` und den Typen des Stifts, `SZ-17` ebenso.
- Vorbilder: QLab (Abspielkopf vor dem ersten Cue, Escape als Panic) und ETC Eos (Tracking; was von Hand steht, bleibt, bis ein Cue den Kanal bewegt) nach `research/research-showcontrol.md`, A10 und A14; das Umgreifen am Regler nach `spec-v0.2.md`, Tabelle der Engines („Soft-Takeover“).
