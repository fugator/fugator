# Bibliothek Teil 1: Fragen zum Entscheiden

Paket Bibliothek Teil 1, [Issue #259](https://github.com/fugator/fugator/issues/259). Stand vor der ersten Karte: 17.12.2026, geprüft an `main` bei c3e60c2. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Jedes Programm in `korpus/neu/` und jedes Programm eines Szenarios hält heute zuerst an der Bibliothek an: am Kasten `library` in [[20-expressions]], am Kasten `library-modules` in [[70-modules]] und am Kasten `time-values` in [[60-islands]]. Das Modell kennt acht Operatoren (`+`, `-`, `*`, `/`, `mod`, `<`, `=`, `not`), jeden mit einer festen Zahl von Argumenten, und als Werte `Int`, `Float`, `Bool` und `Unit`; Vektoren kennt es nur als Lage, an der `texel` und `sample` lesen ([[67-rasters]]). Dieses Paket bringt den ersten Teil der Bibliothek (Gruppe NM in `kern.md` 10.3): das, was die Welt von SZ-16 braucht, und die Grundrechenarten darum herum, ohne die transzendenten Funktionen. Johannes hat das Dokument am 17.12.2026 gewollt (11:15:53 UTC, „ja“ zum Vorschlag, das Paket als Dokument vorzubereiten; die Karten erst, wenn er bereit ist, kein Code des Modells vorher).

Zum Paket gehören, jeweils mit dem Abschnitt, der es behandelt:

- die Module der Bibliothek, damit `(use core input stage show)` nicht mehr anhält (W1);
- die Rechenzeichen mit mehr als zwei Zahlen (W3) und `-` mit einer (Karte 5), wie ADR-0017 sie an NM gibt, dazu Negieren und Betrag am Rand (P2);
- `>`, `<=`, `>=`, was `and` und `or` ergeben (W3), `min`, `max`, `abs`, `clamp`, `sqrt`, `mix` und das Umwandeln zwischen `Int` und `Float` (P3 bis P10), dazu `floor`, `ceil`, `round` und `fract` (Karte 2);
- die Vektoren `Vec2`, `Vec3`, `IVec2` und `IVec3` und die Farbe `Color` als Typen der Bibliothek, mit Rechnen je Komponente, `=`, `Lerp`, `dot`, `length`, `distance` und `normalize` (W2, P11 bis P13), mit der Frage, ob eine Farbe beim Rechnen ihr `a` mitnimmt (Karte 6);
- `Option` mit `Some` und `None` und `or-else` (P14);
- die Operatoren auf Listen, die das Paket Sammlungen an NM gegeben hat und die `korpus/neu/` schreibt: `remove-where`, `update-where`, `flatten`, `take`, `take-last`, `drop-last`, `find`, `find-last` (P15), dazu `first` und `last` (Karte 3);
- die Zeit als Wert: `now`, `tick-dt`, `seconds`, die Typen `ShowTime` und `Duration` und eine Form, die periodisch auf der ganzzahligen Zeit rechnet (Karte 1, P18 bis P23);
- `StrokeId` als Typ, dessen Werte von außen kommen (P17);
- `is`, das prüft, welcher Fall in einem Wert steht (Karte 4);
- der Code von `merge` ([[EACH-33]], entschieden, ohne Code; Z6).

**Stand.** Gemessen an den 30 Dateien in `korpus/neu/` (`python model/spec.py` über den Treiber des Korpus, Skript unter „Belege“): Sie halten 818-mal an, davon 625-mal am Kasten `library`, 96-mal an `library-modules` und 8-mal an `time-values`. Von diesen 729 Halten liegen 364 im Umfang dieses Pakets, 365 an Namen der Bibliothek außerhalb (vor allem `Control` mit seinen Angaben, `(Texture Color)`, `fill`, `Trigger`, `fired?`, `smooth`, `exp`, `over`). Teil 1 allein macht deshalb kein Programm bestimmt, auch SZ-16 nicht: Die Bestandsaufnahme vom 16.12.2026 rechnet die erste Datei erst mit Teil 1 und dem Paket „Quellen und Drehbuch“ zusammen (`korpus-bestand-2026-12-16.md`, „B1+QD 1“). Was Teil 1 an SZ-16 ändert, steht unter „Der Maßstab“.

**Der Maßstab.** SZ-16 (01-julia, Stufe J1) hält heute an 34 Stellen an. Unter den Empfehlungen dieses Pakets fallen davon 16 weg: die vier `use` (W1), die Typen `Vec2` (zweimal), `StrokeId` (zweimal), `Color` und `ShowTime` (P11, P13, P17, Karte 1), der Name `now` und der Kasten `time-values` an ihm (P18), `merge` (Z6), `remove-where` (P15), `seconds` (Karte 1) und `rgb` in Zeile 30 (P13). Es bleiben 18: `Venue`, `Pen`, die Angaben der vier `Control` (in Zeile 30 hält das Modell also weiter an, nur nicht mehr an `rgb`), `PenEvent` und der Fall `Committed`, die Quellen `pen` und `cmd` (Paket „Quellen und Drehbuch“), `(Curve PenSample)` (Paket Zeichnen, siehe „Die Grenze“), `paper-grain`, `over`, die beiden `output` (Geräte und Zeichnen), `Presets`, `Cues`, `Bindings` (Show) und hinter den Operatoren, an denen der Prüfer heute nicht weiterliest, `draw-strokes`, `smoothstep`, `noise2`, `shift-hue` und `fade` (Teil 2 und Zeichnen). Die Insel `world` von SZ-16 (Zeilen 33 bis 51) braucht danach noch die Quellen und den Typ `Curve`.

**So liest du es.** Sechs Punkte bekommen eine Karte, weil ein Programm aus `korpus/neu/` oder einem Szenario unter der einen Antwort einen Fehler bekommt und unter der anderen keinen oder anders aussieht (ADR-0079 Satz 1): wie ein Programm Zeit schreibt (Karte 1), ob `floor` und `round` eine ganze Zahl geben (Karte 2), was `first` und `last` an einer leeren Liste geben (Karte 3), ob `is` eine Umschreibung ist (Karte 4), ob `(- x)` negiert (Karte 5) und ob eine Farbe beim Rechnen ihr `a` mitnimmt (Karte 6). Die Wurzeln und Konflikte W1 bis W4 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P2 bis P23 und die Folgerungen Z1 bis Z9 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln mit ihren Sätzen (ADR-0047 Satz 4). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N72; die Beispiele stehen bei den Punkten. Die Werte habe ich von Hand aus den Sätzen gerechnet, Zahlen in binary32 mit einem kleinen Rechner nachgeprüft (unter „Belege“); Code trägt keine Datei. Ein Vektor steht als `(1.5, 2.0)`, eine Farbe als `(r, g, b, a)` mit den gespeicherten, also vormultiplizierten Werten, eine Dauer in Einheiten zu 1/254.016.000.000 Sekunde ([[ISLAND-23]]).

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Jeder Satz dieses Pakets legt deshalb fest, wie gerechnet wird: in welcher Reihenfolge ein Aufruf mit mehr als zwei Zahlen rechnet (W3), dass `sqrt` korrekt gerundet ist (IEEE 754 verlangt das für die Wurzel), in welcher Reihenfolge `dot` und `length` addieren, ohne verschmolzenes Multiplizieren (P12), und dass eine Zeit nur einmal gerundet wird, wenn sie zur Zahl wird (P22). Keiner der Operatoren hat Zustand oder eine Wirkung; sie sind rein, und die Gesetze [[ZS-20]] bis [[ZS-24]] gelten für sie wie für `+`. `now` und `tick-dt` sind im Tick feste Werte (`kern.md` 1.3) und ändern daran nichts. Die Gesetze prüft das Modell an kleinen Programmen aus `Int`, `Float` und `Bool`; Zeiten, Vektoren und Farben kommen dort nicht vor, und dieses Paket ändert das nicht. [[ZS-19]] berührt das Paket nicht. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Die Grenze zwischen Teil 1 und Teil 2

Der Plan vom 15.12.2026 teilt die Bibliothek in zwei Pakete (`plan-durchsicht-2026-12-15.md` 2.2 Nr. 1): „Teil 1 bringt, was `world` braucht: `merge`, `remove-where`, `rgb`, die Typen `Vec2`, `Color`, `StrokeId`, `ShowTime`, `Curve` als Datentyp (gezeichnet wird er erst im Paket Zeichnen), `now` und `seconds`; dazu die Grundoperatoren des übrigen Korpus, `>`, `<=`, `and`, `or`, `min`, `max`, `abs`, `floor`, `sqrt`, `lerp`, `clamp`, `str`, und als Bequemlichkeit einen Operator von `Int` nach `Float` (33-schritte geht ohne ihn, aber umständlich). Teil 2 bringt `smoothstep`, `noise2`, `shift-hue`, `fade`, `sin` und die anderen transzendenten Funktionen.“ Ich schlage diese Grenze mit vier Verschiebungen vor:

| Was | Wohin | Warum |
| --- | --- | --- |
| `str` | Teil 2, mit `format`, `upper`, `trim` und dem Rest von Text | `str` macht aus einer Zahl Text; wie eine `Float` als Text aussieht, ist dieselbe Frage wie bei `format` und braucht Regeln für das Runden beim Schreiben. Kein Programm in `korpus/neu/` braucht `str` für `world`. |
| `first`, `last`, `take`, `take-last`, `drop-last`, `find`, `find-last`, `update-where`, `flatten` | Teil 1 | Sie stehen in `korpus/neu/` (15, 18, 31, 33, 36, SZ-03, SZ-12) neben `remove-where`; das Paket Sammlungen hat sie zusammen an NM gegeben (`packages/sammlungen.md`, „Nicht in diesem Paket“). |
| `is` und `Option` | Teil 1 | Sie stehen in sieben Dateien von `korpus/neu/`; `Some` und `None` sind eingebaut (`kern.md` 2 Nr. 4), haben im Modell aber noch keinen Typ. |
| `Curve` | Paket Zeichnen | SZ-16 schreibt `(Curve PenSample)` (Zeile 13), 15-strich-leben `Curve` ohne den Typ der Punkte (Zeilen 17 und 99). Welche Schreibweise gilt, ist beim Schreiben zu spüren: Unter der einen bekommt die andere Datei einen Fehler. Dahinter steht, was eine Kurve trägt (Druck, Neigung) und was das Zeichnen von ihr liest; das sagt das Paket Zeichnen. Damit braucht J1 den Typ `Curve` aus jenem Paket, anders als der Plan es vorsah. Willst du die Frage hier, bekommt sie eine Karte (ADR-0079 Satz 5). |

Nicht in Teil 1, mit dem Ort, an den es geht (der Abschnitt „Nicht in diesem Paket“ nennt alles einzeln): die transzendenten Funktionen, `pow`, `smoothstep`, `step`, Rauschen, `random`, `hash`, `new-id`, die Farbumwandlungen und `unit-circle` (Teil 2); Text (Teil 2); Maps, Paare, `sort-by`, `group-by` (Teil 2); `Result`, `try` und die Operatoren, die scheitern dürfen, wie `at!` und `last!` (Paket Fehler); `at` mit seiner Randregel (Teil 2, mit `at!`); Operatoren mit Zustand wie `smooth`, `rising`, `age` (Teil 2); Quellen, `Control`, `Trigger`, `fired?`, `PenEvent` (Paket „Quellen und Drehbuch“); Geräte, Ausgänge, `fill`, `over`, `draw-…`, `Texture`, `Curve` (Geräte und Zeichnen); `Cues`, `Presets`, `Bindings`, `beats` (Show).

Mit dem Thread des Pakets „Quellen und Drehbuch“ ist abgesprochen: `PenEvent` und seine Fälle gehören dorthin, `StrokeId` und `Option` hierher; die Ids beider Pakete stoßen nicht zusammen. `Curve` war hier abgesprochen und geht nach der Durchsicht an das Paket Zeichnen (Tabelle oben); das weiß jener Thread.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt nur, wenn seine Antwort beim Schreiben oder auf der Bühne zu spüren ist (ADR-0079 Satz 1). Gespürt heißt hier: an einem Programm aus `korpus/neu/` oder eines Szenarios. Der alte Korpus ist Archiv; das hast du am 15.12. gesetzt (`plan-durchsicht-2026-12-15.md` 1.4: „Die alten Programme bleiben als Archiv liegen.“). Was er unter einer Antwort bekommt, steht unter „Der Korpus unter den Empfehlungen“ und macht keine Karte. Die sechs Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Wie schreibt ein Programm eine Zeit? | SZ-11 schreibt in einer Datei `(seconds tick-dt)` (Zeile 76, eine Zahl aus einer Dauer) und `(< k (seconds 20.0))` (Zeile 28, eine Dauer aus einer Zahl); SZ-16 `(seconds now)` und `(seconds s.born)` | A: alle 42 Stellen in 23 Dateien wie geschrieben. B: 22 Stellen in 18 Dateien werden Fehler (`(seconds tick-dt)`, `(seconds now)`). C: 20 Stellen in 6 Dateien werden Fehler (`(seconds 20.0)`). D: die 7 Dateien, die `ShowTime` oder `Duration` schreiben, bekommen Fehler, darunter SZ-07, SZ-11 und SZ-16. Unter jeder Antwort schreibt 15-strich-leben `Time` (Zeilen 13 und 15) und bekommt dort einen Fehler; der Zeitpunkt heißt unter A bis C `ShowTime` | ISLAND-27 („`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island.“); ADR-0017 unter „Folgen“, „Zeit“ |
| 2 | Geben `floor` und `round` eine ganze Zahl? | SZ-12 Zeile 46 `(min 4 (floor (/ p.alter wuchs)))` als Zahl der Generationen (`Int`) und Zeile 69 `:saat (round (* 100.0 ort.x))` an einem Feld `Int`; SZ-01 Zeile 8 `(floor-int phase)` | A: SZ-01 wie geschrieben, SZ-12 bekommt zweimal `E-TYP-09`. B: SZ-12 an diesen Stellen ohne Fehler, in SZ-01 gibt es `floor-int` nicht | [[NUM-05]], [[NUM-06]] (Werte mischen sich nie); ADR-0017 unter „Folgen“ liest `37` so: „wie `37` es mit `(round …)` schon in die andere Richtung schreibt“ |
| 3 | Was geben `first` und `last` an einer leeren Liste? | SZ-12 Zeile 42 `(last g.stapel :else k)`; 33-schritte Zeile 40 `(match (first touches) ((Some t) …) ((None) fest))` | A: 33 wie geschrieben, SZ-12 bekommt `E-AUFRUF-01`. B: SZ-12 wie geschrieben, 33 bekommt `E-AUFRUF-01` und `E-MUSTER-02` | `ne-abschluss.md` 6.2, Tabelle in Teil A (entschieden): „Zugriff in eine Liste, Suche, `get` \| nein: `Option`, der Compiler verlangt die Behandlung“; [[COLL-48]] |
| 4 | Ist `is` eine Umschreibung? | 15-strich-leben Zeile 92 `(is ph Dry)`; SZ-07 Zeile 67 `(is b Show)`, wobei `Show` eine Nutzlast hat; SZ-11 Zeile 54 `(is alt None)` | A: alle 13 Stellen in 4 Dateien wie geschrieben. B: jede wird ein Fehler (`E-AUFRUF-02` an einem Fall ohne Klammern, [[ENUM-02]]) | `korpus/befunde.md`, offen aus Gruppe 1: „`entered?`, `is`, `hold-when` als Bibliothek oder Umschreibung (S3, S7, H6)“; [[ENUM-02]]; [[MATCH-05]] |
| 5 | Negiert `-` mit einem Argument? | 17-rauch Zeile 76 `(exp (* (- (control zerfall)) dt))`; 31-daten Zeile 49 `(- (second p))` | A: wie geschrieben. B: beide `E-AUFRUF-01`; sie schreiben `(neg …)` | `kern.md` K1 Regel 4: „Es gibt keine Überladung nach der Anzahl der Argumente.“, wie `kern.md` 10.4 sie an `(range 0 6)` und `(range 6 12)` liest |
| 6 | Nimmt eine Farbe beim Rechnen ihr `a` mit? | 24-delegates Zeilen 46, 47 und 53: eine Spur, die mit `(* x (control trail))` verblasst, liegt mit `(over grid fb)` über einem Raster aus Rauschen | A: Nach einer Sekunde ist die Spur, wo der Punkt nicht ist, fast durchsichtig, und das Raster scheint durch. B: Die Spur bleibt deckend schwarz; das Raster ist nie zu sehen | [[RASTER-53]]; [[FADE-18]] |

Ohne Karte bleiben die Wurzeln und Konflikte (eigener Abschnitt), die kleinen Fragen und die Folgerungen. Bei jedem dieser Punkte gibt kein Programm aus `korpus/neu/` und keines eines Szenarios unter einer anderen Antwort einen anderen Wert oder einen anderen Fehler; wo eine andere Antwort nur im letzten Bit einer Zahl oder an einer Grenze wie −2147483648 etwas ändert, zählt das nicht (ADR-0079 Satz 2).

| Punkt | Empfehlung, kurz | warum ohne Karte |
| --- | --- | --- |
| W1 | Die Bibliothek hat die 16 Module, die der Korpus benutzt; die Namen dieses Pakets liegen in `core`, die der Zeit in `time`, `StrokeId` in `input` | Wurzel. Kein Programm nennt einen Namen mit Vorsatz eines Moduls der Bibliothek; welches Modul einen Namen hält, ändert daher kein Urteil. |
| W2 | Rechnungen über mehrere Typen der Bibliothek stehen als Tabelle der Bibliothek, wie [[COLL-01]] für die Arten von Sammlungen; `=` geht auch über Vektoren, Farben, Zeiten und `StrokeId` | Konflikt mit `kern.md` K1 Regel 4 und mit der Liste in [[IFACE-01]]. Die Gegenantwort, Interfaces mit mehreren Typparametern, kann heute niemand schreiben ([[NR-41]] ist offen); unter ihr hielte jedes Programm mit einem Vektor an, statt einen Fehler zu bekommen. |
| W3 | `+`, `-`, `*`, `/`, `and` und `or` nehmen zwei oder mehr Argumente (`-` mit einem ist Karte 5); gerechnet wird von links | Wurzel. Eine andere Reihenfolge ändert bei `Float` nur, wie gerundet wird, und bei `Int` nur, ob am Rand eine Warnung kommt; kein Programm von der Bühne hat eine Stelle, an der man das sieht. |
| W4 | Wo kein Satz dieses Pakets einen Namen nennt, hält das Modell weiter am Kasten `library` an | Konflikt in der Zeit: [[MOD-05]] sagt, jedes Modul sieht „jeden Namen der Bibliothek“; solange die Liste nicht vollständig ist, bleibt ein unbekannter Name nicht bestimmt statt `E-NAME-01`. |
| P2 bis P23 | siehe „Kleine Fragen“ (P1 ist Karte 5 geworden) | Für jede steht dort, welches Programm sie berührt und warum keines anders wird. |
| Z1 bis Z9 | siehe „Folgerungen“ | Sie folgen aus entschiedenem Text oder aus den Empfehlungen. |

## Was schon gilt

Wörtlich, mit Ort. Darauf stehen die Empfehlungen.

- Operatoren rechnen alle Argumente (`kern.md` 1.1): „Was bestimmt, ob ein Teil des Programms läuft, ist immer eine Form und nie ein Operator, weil die Argumente eines Operators immer berechnet werden: `if`, `match`, `for-each`, `reset-when`, `every-when` (E7, E14).“ Für `and` und `or` heißt das: Sie rechnen jedes Argument, auch wenn das erste schon entscheidet.
- Wie viele Argumente (`kern.md` K1 Regel 3 und 4): „Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.“ und „Ergänzung: Es gibt keine Überladung nach der Anzahl der Argumente. Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces. (Ohne diese Regel wäre Regel 2 nicht eindeutig.)“ Der Beleg darunter: „Von 447 Köpfen haben 19 eine wechselnde Zahl positioneller Argumente; das sind Rechenzeichen und Konstruktoren (Regel 3), Namen in Signaturen, und die Stellen in 10.4.“ Eine dieser Stellen (`kern.md` 10.4): „`(range 0 6)`, `(range 6 12)` in `09` und `projekt/licht`: zwei Bedeutungen nach Anzahl (K1 Regel 4).“
- `min` und `max` (`kern.md` 10.1, Zeile F1): „`min-of`, `max-of`; `min` und `max` sind zweistellig“.
- Was NM über NaN sagt (`kern.md` 10.3, NM): „Formen mit Ersatzwert für die üblichen Ursachen von NaN (Division, `normalize`, `sqrt`, `log`, `pow`, `acos`, Teilen durch `tick-dt`); was `min`, `max`, `clamp` und Sortieren mit NaN ergeben; …“
- Zahlen ([[ADR-0017]], entschieden, Sätze als [[NUM-01]] bis [[NUM-12]]). [[NUM-03]]: „Verlässt das genaue Ergebnis einer Grundrechenart mit `Int` den Bereich von −2147483648 bis 2147483647, ist ihr Wert die Zahl in diesem Bereich, die sich davon um ein Vielfaches von 2³² unterscheidet; die Rechnung scheitert nicht.“ [[NUM-04]]: „… ergibt das eine Warnung zur Laufzeit, außer bei einem Operator, der ausdrücklich umlaufen soll.“ [[NUM-05]]: „Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.“ [[NUM-07]]: „Ist bei einer Grundrechenart oder einem Vergleich mit zwei Zahlen eine der beiden ein `Float`, aber kein Zahlliteral ohne Punkt, wird auch für die andere ein `Float` erwartet.“ [[NUM-08]]: „Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.“ [[NUM-11]]: „Auf der CPU rechnen die Grundrechenarten mit `Float` nach IEEE 754 in binary32, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.“ [[NUM-17]] und [[NUM-18]] ([[ADR-0022]]): „`=` mit zwei `Float` ist wahr, wenn beide nach IEEE 754 gleich sind, und sonst falsch.“, „`<` mit zwei `Float` ist wahr, wenn der erste nach IEEE 754 kleiner ist als der zweite, und sonst falsch.“
- Was ADR-0017 der Bibliothek lässt (Text der Entscheidung): „Der Bibliothek (an NM) bleiben: in welcher Reihenfolge ein Aufruf mit mehr als zwei Zahlen rechnet; was Negieren und Betrag bei −2147483648 ergeben, deren genaues Ergebnis 2147483648 ist (sie sind keine Grundrechenarten); wie die Operatoren heißen, die umlaufen sollen. Bis dahin gilt "auf das Bit" für jede einzelne Grundrechenart mit zwei Zahlen.“ Unter „Folgen“: „Die Bibliothek (an NM): Umwandeln; die Reihenfolge eines Aufrufs mit mehr als zwei Zahlen (der Korpus hat 24 solche Aufrufe von `+`, `-`, `*` und `/`); Negieren und Betrag bei −2147483648; die Operatoren, die umlaufen sollen.“ und „Zeit: Wer aus der Show-Zeit Sekunden als `Float` macht, verliert mit der Dauer Stellen. Nach einem Tag liegen benachbarte Werte 7,8 ms auseinander, nach einer Woche 62,5 ms. … Die Bibliothek braucht deshalb Formen, die periodisch auf der ganzzahligen Zeit rechnen (an NM und NI).“ Nicht entschieden, aber dort zitiert (v0.2, Abschnitt Zeit): „Absolute Zeit ist `ShowTime` mit 128 Bit, Dauern und relative Zeiten haben 64 Bit.“ und „Dauern schreibt der Korpus mit Funktionen wie `seconds` und `beats`.“
- Umwandeln (`ne-abschluss.md` 6.2, entschieden am 02.12.2026): „Die Tabelle in Teil A gilt. Ihre fünf neuen Zeilen (Ganzzahl-Division, Umwandeln, `at` mit Randregel, Größe einer Quelle, NaN an einer Quelle) sind in der Richtung entschieden; Namen und Einzelheiten gehen an NM, NJ und NG.“ Die Zeile: „Fließkomma in Ganzzahl (NaN, außerhalb des Bereichs) \| Vorschlag: nein, begrenzt auf den Bereich, NaN wird 0, Warnung zur Laufzeit \| neu; an NM“.
- Zugriff in eine Liste (dieselbe Tabelle): „Zugriff in eine Liste, Suche, `get` \| nein: `Option`, der Compiler verlangt die Behandlung \| entschieden (NE1 Punkt 1, N19.6, N31.8)“; und in `ne-abschluss.md` 3, NE3 Nr. 1: „Operatoren, die scheitern können, tragen ein Ausrufezeichen (`at!`, `last!` im Korpus)“, bestätigt in 5.2b unter „Die übrigen Folgen für Schritt 1“ Nr. 2: „Operatoren, die laut Beschreibung scheitern können, tragen `!`“.
- `Some` und `None` (`kern.md` 2 Nr. 4): „`(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben. `Ok`, `Err`, `Some`, `None` ebenso (W10).“ [[70-modules]] zählt sie zu den eingebauten Namen. [[ENUM-02]]: „Ein Fall ohne Payload steht in Klammern, beim Bauen wie im Muster: `(Clear)`, `((Clear) …)`.“ [[MATCH-04]]: „Ein Fall im Muster gehört zum Typ des Werts, und sein Payload ist vollständig; sonst ist es ein Fehler.“ [[MATCH-05]]: „Heißt ein einzelnes Wort im Muster wie ein Fall des Typs, etwa `Malen` statt `(Malen)`, ist das ein Fehler: Als Name bände es jeden Wert, und der Zweig finge alles.“ [[IFACE-02]]: „Ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat.“
- Farbe ([[RASTER-53]], entschieden, Satz aus E12): „`Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.“
- Vektoren ([[ADR-0036]], P1): „Die eingebauten Rechnungen mit Vektoren, etwa `(* v 2.0)` (W4), betrifft das nicht; sie gehören zur Bibliothek (NM).“ W4 (`korpus/befunde.md`, entschieden): „Was bleibt: Zeichnen vieler Dinge (`draw … :instances`, `draw-points`), Rechnen auf Rastern, Rechnen mit Vektoren und Farben, Aggregate, `fold`, `filter`, Pools.“ [[67-rasters]] kennt `vec2`, `vec3` und `ivec3` nur als Lage und hält sonst am Kasten `library` an: „Vektoren sind Typen der Bibliothek, wie `Color`.“
- Operatoren über mehrere Arten ([[COLL-01]]): „Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek und nehmen die Arten, die kern 5 und E11 ihnen nennen.“ Unter der Regel: „Ein Name hat eine Signatur (K1 Regel 4); dass ein Name über mehrere Arten geht, ist hier die Ausnahme, die P11 nennt.“
- Aggregate ([[COLL-48]]): „`:else` ist Pflicht bei `mean`, `min-of`, `max-of`.“ [[COLL-62]]: „Treffen im Baum von `min-of` oder `max-of` zwei gleiche Elemente aufeinander, kommt das frühere heraus.“
- `merge` ([[EACH-33]]): „`merge` führt Events jeder Herkunft in der Tick-Ordnung zusammen; stehen zwei an derselben Position, kommt zuerst das aus dem früheren Argument.“
- `Lerp` ([[FADE-18]], [[FADE-19]]): „`(lerp a b w)` auf `Float` ist `(1 − w) · a + w · b`, gerechnet als `(+ (* (- 1.0 w) a) (* w b))`.“ und „Die Bibliothek hat das Interface `Lerp` aus kern 2 Nr. 6 mit einer Instanz für `Float`.“
- Gleichheit ([[IFACE-01]]): „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“
- Typen ([[TYPE-01]]): „Typen werden innerhalb eines Ausdrucks gemeinsam bestimmt: in einer Rechnung, in den Argumenten eines Aufrufs, auch eines generischen, und in den Zweigen von `if` und `match`.“
- Module ([[MOD-05]]): „Jedes Modul sieht ohne `use` die Kernformen, die Köpfe der Umschreibungen, jeden eingebauten Namen und jeden Namen der Bibliothek.“ [[MOD-06]]: „Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen dazu.“ [[MOD-46]]: „Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`.“ [[MOD-23]]: „Nennt kein `use` dieses Moduls `:as x`, oder trägt das Modul mit `:as x` keinen öffentlichen Namen `name`, meldet der Prüfer `E-NAME-07`.“
- Zeit im Tick (`kern.md` 1.3): „Im Tick feste Werte: `now`, `tick-dt`, `tick-rate`, Controls (E2, E13, E14).“ [[ISLAND-27]]: „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island.“ [[ISLAND-29]]: „Im ersten Tick einer Island ist `tick-dt` ihre erste Periode: die Zeit bis zu ihrem zweiten Tick, im Bildtakt die Periode der Anzeige.“ [[ISLAND-30]]: „`tick-rate` ist der Kehrwert von `tick-dt` in Sekunden.“ [[ISLAND-23]]: „Eine Island im Bildtakt rechnet ohne Bildschirm mit festem Takt 60 auf dem Raster: Tick k bei ⌊k·254.016.000.000/60⌋.“ `ne-abschluss.md` 6.6, „Vorschlag (zweite Fassung)“ Nr. 1 (entschieden am 02.12.2026): „Zeit ändert nie, was ein Tick rechnet. … Ins Programm kommt Zeit nur als Wert, wie jede Messung von außen (`now`, `tick-dt`, der Messwert eines `Budget`). Kein Ausdruck scheitert an der Uhr.“
- Geometrie (`kern.md` 6.4 Nr. 1): „Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe und in Delegates nie lesbar (E12, F17).“
- Offen (`korpus/befunde.md`, Ende von Gruppe 1): „Offen aus Gruppe 1 für später: … `entered?`, `is`, `hold-when` als Bibliothek oder Umschreibung (S3, S7, H6).“ `entered?` ist seitdem eine Form ([[46-entered]]), und `hold-when` steht unter den Umschreibungen (`kern.md` 1.2: „`(hold-when c k)` mit Startwert \| `(let [v (if c k (prev v start))] v)` \| E7, E14, H6“). Offen ist davon nur `is` (Karte 4).
- Eingebaut (`kern.md` 1.3): „Schleifen und Sammlungen: `fold`, `iterate`, `iterate-until`, `iterate-all`, `filter`, `merge`, `append`, `range`, `bounded`, `neighbours`, `pool`, `with` (E2, E10, E11, K13).“

## Die Fragen mit Karte

### Karte 1: Wie schreibt ein Programm eine Zeit?

**Worum es geht.** Die Show-Zeit ist ganzzahlig: 254.016.000.000 Einheiten je Sekunde ([[ISLAND-23]]). `tick-dt` ist nach [[ISLAND-27]] eine Spanne dieser Zeit, `now` die Zeit des Ticks. Ein Programm rechnet aber in Sekunden als `Float`: Es bewegt etwas um `(* v dt)` weiter oder vergleicht das Alter eines Strichs mit 0.4. Die Szenarien schreiben dafür `seconds`, und zwar in beide Richtungen. Aus einer Zeit eine Zahl: `(seconds tick-dt)` an 12 Stellen, `(seconds now)` an 7, dazu `(seconds s.born)` (SZ-16), `(seconds (age sensor))` und `(seconds (time-of Stueck))` (SZ-05); die beiden aus SZ-05 bleiben unter A nur gültig, wenn `age` und `time-of` eine Zeit geben, was Teil 2 und das Paket Show sagen. Aus einer Zahl eine Dauer: `(seconds 0.0)`, `(seconds 20.0)` und `(seconds 240.0)` als Positionen einer Timeline (SZ-11, SZ-07, 16-abend), `(seconds (control dry-time))` als Frist (15). SZ-11 tut beides in einer Datei: Zeile 76 `dt (seconds tick-dt)`, Zeile 28 `(< k (seconds 20.0))` mit `k` vom Typ `Duration`. Die Typen schreiben SZ-07, SZ-11 und 16-abend als `Duration` (`(defrecord Lauf (akt Akt) (t Duration))`), SZ-16 als `ShowTime` (`(born ShowTime)`, gefüllt mit `:born now`).

**Der Name des Zeitpunkts.** SZ-16 und `abend-welt` schreiben `ShowTime`, wie v0.2; 15-strich-leben schreibt `(since Time)` (Zeilen 13 und 15). Unter A, B und C heißt der Zeitpunkt `ShowTime`, und 15 bekommt an beiden Stellen einen Fehler (ein unbekannter Typ, [[TYPE-09]]); der Bau schreibt dort `ShowTime`. Unter D gibt es keinen Typ für Zeit, und 15 bekommt den Fehler ebenso. Hieße der Zeitpunkt `Time`, bekämen stattdessen SZ-16 (Zeile 13) und `abend-welt` den Fehler. Der Name gehört zu dieser Karte; willst du `Time`, sag es bei der Antwort.

**Das Programm von der Bühne.** SZ-11, Timeline mit Spuren, Zeilen 27 bis 39 und 76:

```fuga
(defop teil-bei [(k Duration)] -> Teil
  (if (< k (seconds 20.0)) (Vorlauf)
    (if (< k (seconds 240.0)) (Haupt) …)))
(defop position [(laeuft Bool) (plan (Option Sprung))] -> Duration
  (let [p (prev n (seconds 0.0))
        n (let [w (if laeuft (+ p tick-dt) p)] …)]
    n))
…
      dt      (seconds tick-dt)
```

und SZ-16, Zeilen 55 und 58: `t (seconds now)` und `(- t (seconds s.born))`, das Alter eines Strichs in Sekunden.

**Die Antworten.**

- **A: `seconds` übersetzt in beide Richtungen (Empfehlung).** Aus einer Zahl macht `seconds` eine `Duration`, aus einer `Duration` oder `ShowTime` eine `Float` in Sekunden. Welche Richtung gilt, sagt der Typ des Arguments. Alle 42 Stellen in 23 Dateien bleiben, wie sie sind.
- **B: `seconds` macht nur Dauern; zurück geht es mit `in-seconds`.** `(seconds 20.0)` ist eine `Duration`, `(in-seconds tick-dt)` eine `Float`. 22 Stellen in 18 Dateien werden Fehler, weil an `seconds` eine Zeit steht, wo eine Zahl erwartet wird (`E-TYP-09`): jedes `(seconds tick-dt)`, `(seconds now)` und `(seconds s.born)`.
- **C: `seconds` liest nur Zeiten; Dauern macht `duration`.** `(seconds tick-dt)` bleibt, `(duration 20.0)` ist die Dauer. 20 Stellen in 6 Dateien werden Fehler (`E-TYP-09`): jedes `(seconds 0.0)`, `(seconds 20.0)` und `(seconds (control …))`, in 15, 16-abend, SZ-03, SZ-06, SZ-07 und SZ-11.
- **D: Keine Typen für Zeit.** `now` und `tick-dt` sind `Float` in Sekunden, `seconds` gibt seine Zahl zurück. Die Stellen mit `seconds` bleiben gültig; die 7 Dateien, die `ShowTime` oder `Duration` schreiben, bekommen einen Fehler (ein unbekannter Typ, [[TYPE-09]]). Und `now` verliert mit der Dauer der Show Stellen, wie ADR-0017 es beschreibt.

**Beispiele unter jeder Antwort.** Die Island hat `:tick 120`, also liegen zwei Ticks 2.116.800.000 Einheiten auseinander ([[ISLAND-27]]). „1 Tag“ heißt: `now` steht auf 86.400 Sekunden und 1/60 Sekunde.

| Programm | A (Empfehlung) | B | C | D |
| --- | --- | --- | --- | --- |
| `(seconds tick-dt)` | 0.008333334 (1/120, einmal gerundet) | `E-TYP-09` | 0.008333334 | 0.008333334 |
| `(in-seconds tick-dt)` | gibt es nicht | 0.008333334 | gibt es nicht | gibt es nicht |
| `(seconds 20.0)` | die Dauer 5.080.320.000.000 | ebenso | `E-TYP-09` | 20.0 |
| `(< tick-dt (seconds 0.1))` | wahr | wahr | `E-TYP-09` | wahr |
| `(seconds now)` nach 1 Tag | 86400.016 (genau 86400.015625: die nächste `Float`, die Zeit selbst ist genau) | `E-TYP-09` | 86400.016 | 86400.016, und schon `now` ist so gerundet |
| `(seconds (- now (prev now now)))` nach 1 Tag, mit `:tick 120` | 0.008333334 | `E-TYP-09` | 0.008333334 | 0.0078125 oder 0.015625: Die Differenz zweier gerundeter Zeiten springt |
| `(defrecord Lauf (t Duration))` | gültig | gültig | gültig | Fehler nach [[TYPE-09]] |
| `(defrecord Stueck (since Time))` | Fehler nach [[TYPE-09]] | ebenso | ebenso | ebenso |

Die letzten beiden Zeilen zeigen, was D auf der Bühne heißt: Nach einem Tag springt eine Bewegung, die mit `(- now t0)` rechnet, in Stufen von 7,8 ms, nach einer Woche von 62,5 ms (ADR-0017). Unter A, B und C ist `(- now t0)` genau, und gerundet wird erst, wenn die Spanne zur Zahl wird.

**Warum A.** Die Szenarien sind von der Bühne geschrieben und schreiben `seconds` in beide Richtungen, auch in einer Datei. Welche Richtung gemeint ist, sieht man am Argument: `(seconds 20.0)` liest sich als „20 Sekunden“, `(seconds tick-dt)` als „`tick-dt` in Sekunden“, und eine Zahl in Sekunden zurück in Sekunden zu wandeln, ergibt keinen Sinn. A braucht dafür eine Tabelle der Bibliothek über mehrere Typen (W2): Ein Name hat eine Signatur, aber zwei Typen von Argumenten mit zwei Typen von Ergebnis. Gegen A spricht, dass man beim Lesen einer Stelle wie `(seconds x)` den Typ von `x` kennen muss. B und C sind strenger und brechen je eine Hälfte der Stellen; D bricht die Typen, die drei Szenarien hinschreiben, und bringt das Problem zurück, wegen dessen die Zeit ganzzahlig ist.

**Sätze unter A:** N58 bis N71 (unter „Wortlaut“). Unter B und C ändern sich N66 und N67 so, wie die Antwort es sagt; unter D fallen N58 bis N71 weg, und `now` und `tick-dt` sind `Float`.

### Karte 2: Geben `floor` und `round` eine ganze Zahl?

**Worum es geht.** Wer eine `Float` abrundet, will manchmal weiter mit einer `Float` rechnen (ein Muster aus Zellen, `(- x (floor x))`), manchmal mit einer ganzen Zahl zählen (die wievielte Generation, der wievielte Schlag). Seit [[NUM-05]] und [[NUM-06]] mischen sich `Int` und `Float` nie; welche der beiden `floor` gibt, ist also beim Schreiben zu spüren. Die Programme von der Bühne sind sich nicht einig.

**Die Programme von der Bühne.** SZ-12, Garten, Zeilen 46, 47, 50 und 69:

```fuga
(defop gestalt [(p Pflanze) (wuchs Float)] -> (List Strich) :pure
  (let [n     (min 4 (floor (/ p.alter wuchs)))
        wort  (wachse [(Vor)] n p.saat)              ; wachse nimmt (n Int)
        …
        ende  (fold start wort (fn [g z] (gehe g z (* 0.16 (pow 0.45 n)) 0.42)))]
…
(Pflanze :ort ort :saat (round (* 100.0 ort.x)) :alter 0.0)   ; (saat Int)
```

und SZ-01, Cues und Takt, Zeilen 7 bis 10:

```fuga
      phase  (* (seconds now) (/ (control bpm) 60.0))
      index  (floor-int phase)
      …
      eins   (and schlag (= (mod index 4) 0))
```

**Die Antworten.**

- **A: Wie auf der GPU: `floor`, `ceil`, `round` und `fract` bleiben bei `Float`; eine ganze Zahl geben `floor-int`, `ceil-int`, `round-int` und `int` (Empfehlung).** Über Vektoren rechnen `floor`, `ceil`, `round` und `fract` je Komponente. SZ-01 bleibt, wie es ist. SZ-12 bekommt zweimal `E-TYP-09`: in Zeile 47, weil `n` eine `Float` ist und `wachse` einen `Int` nimmt, und in Zeile 69, weil `round` eine `Float` an das Feld `saat` gibt. SZ-12 schreibt dann `(min 4 (floor-int …))`, `(round-int …)` und, sobald `pow` da ist (Teil 2), `(pow 0.45 (float n))`.
- **B: `floor`, `ceil` und `round` geben `Int`; `fract` bleibt `Float`.** Außerhalb des Bereichs von `Int` begrenzen sie und warnen, wie jedes Umwandeln (`ne-abschluss.md` 6.2). SZ-12 bekommt in den Zeilen 47 und 69 keinen Fehler; dafür in Zeile 50, sobald `pow` da ist und eine `Float` will. In SZ-01 gibt es `floor-int` nicht; es schreibt `(floor phase)`. Ein Muster aus Zellen schreibt `(- x (float (floor x)))` oder `fract`, und `floor` über einen `Vec2` gibt einen `IVec2`.

**Beispiele unter jeder Antwort.**

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(floor 2.7)` | 2.0 | 2 |
| `(floor -2.5)` | -3.0 | -3 |
| `(round 2.5)` | 2.0 (bei Gleichstand gerade) | 2 |
| `(round 3.5)` | 4.0 | 4 |
| `(let [x 2.25] (- x (floor x)))` | 0.25 | `E-TYP-09` |
| `(fract -1.25)` | 0.75 | 0.75 |
| `(floor (vec2 1.5 -0.5))` | (1.0, -1.0) | (1, -1) als `IVec2` |
| `(floor 30000000000.0)` | 30000001024.0 (die nächste `Float` zu 3·10¹⁰) | 2147483647, mit Warnung |
| `(floor-int 2.7)` | 2 | gibt es nicht |
| `(let [n (min 4 (floor (/ 20.0 8.0)))] (+ n 1))` | 3.0 | 3 |
| SZ-12, Zeilen 46 und 47 | `E-TYP-09` in Zeile 47 | kein Fehler |
| SZ-01, Zeile 8 | `index` ist 0, 1, 2 … | `floor-int` gibt es nicht |

**Warum A.** Auf der GPU, wo die meisten dieser Aufrufe laufen, geben `floor`, `ceil`, `round` und `fract` in WGSL denselben Typ zurück, den sie bekommen, auch über Vektoren; ein Muster wie `(- x (floor x))` oder `(floor (* p.uv 8.0))` bleibt so ohne Umweg. Wer zählen will, sagt es mit `-int`, und weil Umwandeln nach `ne-abschluss.md` 6.2 begrenzt und warnt, steht das dann sichtbar im Text. SZ-01 schreibt es schon so. Für B spricht, dass SZ-12 und das alte `37-last` (`:max-steps (round (mix 32.0 96.0 q))`) `round` als ganze Zahl schreiben, und ADR-0017 liest `37` unter „Folgen“ ebenso: „wie `37` es mit `(round …)` schon in die andere Richtung schreibt“. Das ist eine Folge, die ADR-0017 nennt, kein Satz der Entscheidung; unter A schreibt `37` dort `round-int`.

**Sätze unter A:** N21 und N24; N22, N23 und N25 bis N27 gelten unter beiden Antworten. Unter B wird N21 zu „`floor`, `ceil` und `round` geben … als `Int`“, und N24 fällt weg.

### Karte 3: Was geben `first` und `last` an einer leeren Liste?

**Worum es geht.** Eine leere Liste hat kein erstes Element. Entweder sagt der Typ das (`(Option T)`, wie bei der Suche), oder der Aufruf bringt einen Ersatz mit (`:else`, wie bei `min-of`). Entschieden ist für den „Zugriff in eine Liste“ schon `Option` (Tabelle in `ne-abschluss.md` 6.2, oben); B wäre deshalb zugleich ein Konflikt mit diesem Satz, A eine Folgerung aus ihm. Die Karte gibt es, weil ein Szenario es anders schreibt.

**Die Programme von der Bühne.** SZ-12, Garten, Zeile 42: die Schildkröte holt ihre Lage vom Stapel zurück, und ist der Stapel leer, bleibt sie, wo sie ist:

```fuga
      ((Zu)     (with g :k (last g.stapel :else k) :stapel (drop-last g.stapel))))))
```

und 33-schritte, Zeilen 40 bis 42: ein Finger zieht das Ende des Seils, sonst bleibt es fest:

```fuga
        pos   (match (first touches)
                ((Some t) (set-at fest 39 t.pos))
                ((None)   fest))]
```

**Die Antworten.**

- **A: `(Option T)`, wie Zugriff und Suche (Empfehlung).** `first` und `last` geben `(Some x)` oder `(None)`. 33 bleibt, wie es ist. SZ-12 bekommt in Zeile 42 `E-AUFRUF-01`, weil `:else` kein Parameter von `last` ist ([[DEFOP-34]]); es schreibt `(or-else (last g.stapel) k)`.
- **B: das Element, mit `:else` als Pflicht, wie `min-of`.** SZ-12 bleibt, wie es ist. 33 bekommt in Zeile 40 `E-AUFRUF-01`, weil `:else` fehlt, und der Fall `Some` passt nicht zum Typ des Elements (`E-MUSTER-02`, [[MATCH-04]]); es schreibt `(first touches :else …)` und braucht für „kein Finger“ einen eigenen Wert. Das ändert den entschiedenen Satz „Zugriff in eine Liste … nein: `Option`“ für `first` und `last`.

**Beispiele unter jeder Antwort.**

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(first [1 2 3])` | `(Some 1)` | `E-AUFRUF-01` (`:else` fehlt) |
| `(first [1 2 3] :else 0)` | `E-AUFRUF-01` | 1 |
| `(last (list Int))` | `(None)` | `E-AUFRUF-01` |
| `(or-else (last (list Int)) 7)` | 7 | `E-AUFRUF-01` (`:else` fehlt) |
| `(last (list Int) :else 7)` | `E-AUFRUF-01` | 7 |
| `(match (first [4 5]) ((Some x) x) ((None) 0))` | 4 | `E-AUFRUF-01`, `E-MUSTER-02` |
| SZ-12, Zeile 42 | `E-AUFRUF-01` | kein Fehler |
| 33-schritte, Zeile 40 | kein Fehler | `E-AUFRUF-01`, `E-MUSTER-02` |

Im Modell hält 33 heute schon vorher an der Quelle `touches` an (Kasten `sources`); die Codes in der Tabelle folgen aus den Sätzen, sobald `touches` einen Typ hat.

31-daten schreibt in Zeile 50 `(first p)` und in Zeile 49 `(second p)` über Paaren aus `sort-by`. Sobald `p` einen Typ hat, ist `(first p)` unter beiden Antworten `E-TYP-09`, weil `first` hier eine Liste nimmt; ob es auch ein Paar nimmt, sagt Teil 2 mit den Paaren. Die Stelle trennt die Antworten also nicht.

**Warum A.** Der entschiedene Satz sagt es für jeden Zugriff, und `find`, `find-last` und `get` geben ebenfalls `Option`. Eine Familie, eine Art, mit dem Fehlen umzugehen: `match` oder `or-else`. `last!` im alten Korpus ist der Name für „scheitert, wenn leer“ (`ne-abschluss.md` 3, NE3 Nr. 1, bestätigt in 5.2b); `:else` an `last` wäre ein dritter Weg. Für B spricht, dass `:else` kürzer ist und dieselbe Schreibweise wie bei den Aggregaten hat ([[COLL-48]]).

**Sätze unter A:** N46. Unter B: „`first` und `last` geben das erste und das letzte Element; ist die Liste leer, den Wert von `:else`, und `:else` ist Pflicht.“

### Karte 4: Ist `is` eine Umschreibung?

**Worum es geht.** Vier Dateien in `korpus/neu/` prüfen, welcher Fall in einem Wert steht, ohne ein ganzes `match` zu schreiben: `(is ph Dry)`. Der Fall steht dort ohne Klammern, auch wenn er eine Nutzlast hat (`(is b Show)`, `Show` trägt einen `Lauf`). Als Operator der Bibliothek ginge das nicht: Ein Operator bekommt Werte, und ein Fall ohne Klammern an der Stelle eines Werts ist `E-AUFRUF-02` ([[ENUM-02]]). `befunde.md` lässt offen, ob `is` „Bibliothek oder Umschreibung“ ist.

**Die Programme von der Bühne.** 15-strich-leben, Zeile 92, ein Strich wird trocken:

```fuga
        (when (and (is ph Dry) (not (is (prev ph (Wet)) Dry)))
```

SZ-07, Ein Abend, Zeilen 67 und 70, `Show` mit Nutzlast:

```fuga
      laeuft (is b Show)
      frisch (and laeuft (is (prev b (Aus)) Standby))
```

und SZ-11, Zeile 54: `(if (is alt None) false …)` mit `alt` vom Typ `(Option Sprung)`.

**Die Antworten.**

- **A: `is` ist eine Umschreibung auf `match` (Empfehlung).** `(is x Fall)` ist `(match x ((Fall …) true) (_ false))`, mit so vielen `_` im Muster, wie der Fall Nutzlast hat. Der Fall steht als Name, ohne Klammern; ein Fall eines anderen Typs ist ein Fehler wie im `match` (`E-MUSTER-02`), anders geschrieben ist `is` `E-FORM-03`, wie die anderen Umschreibungen. Alle 13 Stellen in 4 Dateien bleiben, wie sie sind.
- **B: `is` ist ein Operator der Bibliothek über zwei Werte desselben Enums: wahr, wenn beide denselben Fall haben.** Die Nutzlast zählt nicht. Jede der 13 Stellen wird `E-AUFRUF-02`; 15 schreibt `(is ph (Dry))`, und SZ-07 muss für `(is b Show)` einen ganzen `Lauf` bauen, `(is b (Show (Lauf …)))`, oder `match` schreiben.

**Beispiele unter jeder Antwort.** Vorweg `(defenum Phase (Wet) (Dry))` und `(defenum Betrieb (Aus) (Show (n Int)))`.

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(is (Dry) Dry)` | wahr | `E-AUFRUF-02` |
| `(is (Wet) Dry)` | falsch | `E-AUFRUF-02` |
| `(is (Dry) (Dry))` | `E-FORM-03` | wahr |
| `(is (Show 3) Show)` | wahr | `E-AUFRUF-02` |
| `(is (Show 3) (Show 0))` | `E-FORM-03` | wahr |
| `(is (Aus) Dry)` | `E-MUSTER-02` | `E-AUFRUF-02` |
| `(is (None) None)` | wahr | `E-AUFRUF-02` |
| 15, Zeile 92; SZ-07, Zeile 67; SZ-11, Zeile 54 | kein Fehler | `E-AUFRUF-02` |

**Warum A.** Nur als Umschreibung kann `is` einen Fall nennen, statt einen zu bauen, und nur so geht es auch für Fälle mit Nutzlast, ohne eine erfundene Nutzlast hinzuschreiben. Die Umschreibung ändert nichts an `match`; [[ENUM-02]] spricht vom Bauen und vom Muster, und an der Stelle des Falls in `is` wird keiner gebaut. Anders als im Muster steht der Fall in `is` als einzelnes Wort, was [[MATCH-05]] im Muster zum Fehler macht; der Grund von MATCH-05, ein Name bände jeden Wert, gilt in `is` nicht, denn dort bindet nichts. Für B spricht, dass es keine neue Umschreibung bräuchte und der Fall überall gleich geschrieben würde.

**Sätze unter A:** N56 und N57. Unter B: „`(is a b)` ist wahr, wenn `a` und `b` denselben Fall desselben Enums tragen.“

### Karte 5: Negiert `-` mit einem Argument?

**Worum es geht.** In Lisp-Sprachen ist `(- x)` die Negation. ADR-0017 setzt voraus, dass es eine Negation gibt („was Negieren und Betrag bei −2147483648 ergeben“), sagt aber nicht, wie sie heißt. `kern.md` K1 Regel 4 sagt: „Es gibt keine Überladung nach der Anzahl der Argumente.“ Und `kern.md` 10.4 liest die Regel so, dass `(range 0 6)` und `(range 6 12)` „zwei Bedeutungen nach Anzahl“ sind. `(- 5)` und `(- 10 5)` sind ebenso zwei Bedeutungen nach Anzahl: Rechnete `-` mit einem Argument wie mit mehreren von links (W3), wäre `(- x)` einfach `x`. A ist deshalb eine Ausnahme von Regel 4, wie 10.4 sie liest; B hält die Regel und gibt der Negation einen eigenen Namen. Darum ist das kein kleiner Punkt, sondern ein Konflikt, der beim Schreiben zu spüren ist.

**Das Programm von der Bühne.** 17-rauch, Zeile 76: Der Rauch verliert mit der Zeit an Dichte.

```fuga
                   d2   (* (splat d1 (bounded es 8)) (exp (* (- (control zerfall)) dt)))]
```

Dazu 31-daten, Zeile 49, absteigend sortiert: `(sort-by summen (fn [p] (- (second p))))`, und das Beispiel von [[IFACE-03]], `(- (seconds tick-dt))`.

**Die Antworten.**

- **A: `(- x)` negiert (Empfehlung).** `-` nimmt ein Argument oder mehr. 17, 31 und das Beispiel von IFACE-03 bleiben, wie sie sind.
- **B: `-` nimmt zwei oder mehr; die Negation heißt `neg`.** `(- x)` ist `E-AUFRUF-01` ([[DEFOP-34]]). 17 schreibt `(neg (control zerfall))`, 31 `(neg (second p))`, IFACE-03 `(neg (seconds tick-dt))`. Im Modell zeigt sich das an 17 erst, wenn `exp` da ist (Teil 2); heute liest der Prüfer dort nicht weiter.

**Beispiele unter jeder Antwort.**

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(- 5)` | -5 | `E-AUFRUF-01` |
| `(- 0.0)` | -0.0 | `E-AUFRUF-01` |
| `(neg 5)` | hält am Kasten `library` an (W4) | -5 |
| `(- 10 1 2)` | 7 | 7 |
| `(- (vec2 1.0 -2.0))` | (-1.0, 2.0) | `E-AUFRUF-01` |
| `(- -2147483648)` | −2147483648, mit Warnung (P2) | `E-AUFRUF-01`; `(neg -2147483648)` gibt −2147483648 mit Warnung |
| `(- tick-dt)` im ersten Tick, `:tick 120` | die Dauer −2.116.800.000 (N62) | `E-AUFRUF-01` |
| 17-rauch, Zeile 76 | kein Fehler | `E-AUFRUF-01` |

**Warum A.** Wer Lisp schreibt, schreibt `(- x)`, und zwei Programme aus `korpus/neu/` und ein Beispiel der Spezifikation tun es schon. Die Ausnahme ist klein und auf einen Namen begrenzt: `-` hat mit einem Argument eine Bedeutung, die die Rechnung von links nicht ergäbe. Für B spricht, dass Regel 4 dann ohne Ausnahme gilt und `-` so behandelt wird, wie 10.4 `range` behandelt.

**Sätze unter A:** N7 und N8. Unter B: „`-` nimmt zwei oder mehr Argumente.“ und „`(neg x)` ist die Negation von `x`.“

### Karte 6: Nimmt eine Farbe beim Rechnen ihr `a` mit?

**Worum es geht.** `Color` ist vormultipliziert ([[RASTER-53]]): `(rgba 1.0 0.0 0.0 0.5)` speichert (0.5, 0.0, 0.0, 0.5). Was ist `(* 0.5 (rgb 1.0 0.0 0.0))`? Rechnet `*` über alle vier Kanäle, ist es (0.5, 0.0, 0.0, 0.5), dasselbe Rot halb durchsichtig. Rechnet es nur über `r`, `g` und `b`, ist es (0.5, 0.0, 0.0, 1.0), ein dunkleres Rot, deckend. Auf Schwarz sieht beides gleich aus, denn vormultipliziert ist (0.5, 0, 0, 0.5) über Schwarz dasselbe wie (0.5, 0, 0, 1); so geben SZ-02 und SZ-10 `(fill (rel 1.0) (* hell (rgb 1.0 0.6 0.2)))` direkt aus. Über etwas anderem sieht man den Unterschied.

**Das Programm von der Bühne.** 24-delegates, Zeilen 46, 47 und 53: Ein Punkt zieht eine Spur, die jeden Tick auf 95 % verblasst, und die Spur liegt über einem Raster aus Rauschen.

```fuga
      src   (draw-circle (vec2 (ease t shape) 0.5) 0.02)
      fb    (feedback (fill (rel 1.0) (rgb 0 0 0))
              (fn [x] (+ (* x (control trail)) src)))
      …
  (output main (* (over grid fb) vign)))
```

`over` legt sein zweites Argument über das erste; so liest es [[EFFECT-06]] (vorgeschlagen): „Mit `an` wahr liegt `funken` über dem Hintergrund“. `fb` beginnt deckend schwarz. Wo der Punkt nicht ist, nehme ich `src` als durchsichtig an; was `draw-circle` dort gibt, sagt das Paket Zeichnen.

**Die Antworten.**

- **A: Über alle vier Kanäle, wie ein Vektor aus vier `Float` (Empfehlung).** Wo der Punkt nicht ist, wird `a` von `fb` jeden Tick mit 0.95 malgenommen; nach 60 Ticks ist es etwa 0.046. Die Spur ist dort fast durchsichtig, und `grid` scheint durch: Man sieht das Rauschen und darüber die Spur des Punkts.
- **B: Nur über `r`, `g` und `b`; `a` ist das der ersten Farbe unter den Argumenten.** `a` von `fb` bleibt 1. Die Spur bleibt deckend, und `grid` ist nie zu sehen: schwarzer Grund mit der Spur des Punkts.

**Beispiele unter jeder Antwort.**

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(* 0.5 (rgb 1.0 0.0 0.0))` | (0.5, 0.0, 0.0, 0.5) | (0.5, 0.0, 0.0, 1.0) |
| `(+ (rgb 0.2 0.2 0.2) (rgb 0.1 0.0 0.0))` | (0.3, 0.2, 0.2, 2.0) | (0.3, 0.2, 0.2, 1.0) |
| `(lerp (rgb 1 0 0) (rgb 0 0 1) 0.5)` | (0.5, 0.0, 0.5, 1.0) | (0.5, 0.0, 0.5, 1.0) |
| `(lerp (rgb 1 0 0) (rgb 0 0 0) 0.5)` | (0.5, 0.0, 0.0, 1.0) | (0.5, 0.0, 0.0, 1.0) |
| `(lerp (rgba 1.0 0.0 0.0 0.0) (rgb 1.0 0.0 0.0) 0.5)` | (0.5, 0.0, 0.0, 0.5): halb eingeblendet | (0.5, 0.0, 0.0, 0.0): Licht ohne Deckkraft |
| 24-delegates nach 60 Ticks, weit vom Punkt | `fb` etwa (0, 0, 0, 0.046); `grid` scheint zu 95 % durch | `fb` (0, 0, 0, 1); `grid` unsichtbar |

Die zweite Zeile zeigt die Kehrseite von A: Zwei deckende Farben addiert haben `a` = 2. Das ist kein Fehler; was ein Raster mit `a` über 1 tut, sagt sein Format ([[67-rasters]]).

**Warum A.** Bei vormultiplizierten Farben ist das die Rechnung, die beim Mischen stimmt: `(+ (* (- 1.0 a) unten) oben)` ist „oben über unten“, und `lerp` blendet nur so auch die Deckkraft über, wie die fünfte Zeile zeigt ([[FADE-18]]). 24-delegates legt die Spur über ein Raster, damit man das Raster sieht; unter B bliebe es verdeckt. Wer dunkler will, ohne durchsichtiger zu werden, mischt mit Schwarz: `(lerp farbe (rgb 0 0 0) 0.5)`. Für B spricht, dass sich `(* 0.5 farbe)` wie „halb so hell“ liest und zwei deckende Farben addiert deckend bleiben.

**Sätze unter A:** N43. Unter B: „Die Operatoren aus N33 rechnen bei `Color` über `r`, `g` und `b`, und `a` des Ergebnisses ist das `a` der ersten Farbe unter den Argumenten.“ `=` vergleicht unter beiden Antworten alle vier Kanäle.

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder eine Ausnahme von ihm macht. Ihr Merge entscheidet sie.

### W1 Die Module der Bibliothek (Wurzel)

**Frage.** Welche Module hat die Bibliothek, und welches hält welchen Namen? Davon hängt ab, ob `(use core)` anhält, `E-MODUL-01` ist oder nichts tut, und was `(use time :as t)` bringt.

**Empfehlung.** Die Bibliothek hat die 16 Module, die der Korpus in `use` nennt, mit der Zahl der Dateien unter den 112 in `korpus/`: `core` (110), `input` (45), `show` (29), `stage` (24), `audio` (5), `time` (4), `text`, `sel`, `scene`, `media` (je 2), `view`, `net`, `files`, `ui`, `cluster`, `test` (je 1). Von den Namen, die dieses Paket der Bibliothek gibt, liegen `seconds`, `cycle`, `ShowTime` und `Duration` in `time`, `StrokeId` in `input` und alle anderen in `core`. Eingebaut und in keinem Modul sind `now` und `tick-dt` (`kern.md` 1.3), `merge` (ebenda), `Some`, `None` und damit `Option` (`kern.md` 2 Nr. 4) und, unter Karte 4 A, `is` als Kopf einer Umschreibung. Was die übrigen Module halten, sagen die Pakete, die ihre Namen bringen.

**Warum.** Kein Programm des Korpus nennt einen Namen mit Vorsatz aus einem Modul der Bibliothek, und nach [[MOD-05]] und [[MOD-06]] sieht jedes Modul jeden Namen der Bibliothek ohne `use`. Die Liste entscheidet also nur, welches `use` ein Fehler ist. Alle 16 Namen zu nehmen, die der Korpus schreibt, lässt jedes `use` gültig; eine kürzere Liste machte `use` in Programmen zum Fehler, deren Namen ein späteres Paket bringen wird.

| Programm | ergibt |
| --- | --- |
| `(use core input) (+ 1 2)` | 3 |
| `(use farben) (+ 1 2)` | `E-MODUL-01` in Zeile 1 ([[MOD-46]]) |
| `(use core :as c) (c/max 1 2)` | 2 ([[MOD-19]]) |
| `(use time :as t) (t/max 1 2)` | `E-NAME-07` in Zeile 1: `max` liegt in `core` ([[MOD-23]]) |
| `(use time :as t) (t/seconds 1)` | die Dauer 254.016.000.000 |

**Sätze:** N1, N2. **Folgerung:** Z1.

### W2 Rechnungen über mehrere Typen der Bibliothek (Konflikt)

**Frage.** `(* v 2.0)` mit einem Vektor, `(* 0.5 (rgb 1 0 0))` mit einer Farbe, `(- now t0)` mit zwei Zeiten: Dieselben Rechenzeichen gehen über Typen, die die Bibliothek bringt, und das Ergebnis hat je nach Typ der Argumente einen anderen Typ. `kern.md` K1 Regel 4 sagt: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ Ein Interface mit einem Typparameter kann `Vec2 * Float → Vec2` nicht sagen, und ob ein eigenes Interface mehrere haben darf, ist offen ([[NR-41]]).

**Empfehlung.** Wie [[COLL-01]] es für die Arten von Sammlungen tut: Die Bibliothek nennt in einer Tabelle, welche Typen ihre Rechenzeichen nehmen und was herauskommt. Das sind die Sätze N31, N33 bis N39, N43, N62, N63, N66 und N67. Dazu kommt `=`: [[IFACE-01]] zählt auf, was von selbst vergleicht („Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“); die Empfehlung gibt `=` auch Vektoren, Farben, Zeiten und `StrokeId` (N35, N43, N63, N72) und ergänzt die Liste dort so um Typen der Bibliothek. Die Tabelle gehört der Bibliothek; ein Programm kann sie nicht erweitern, und für eigene Typen bleibt es bei Interfaces mit einem Typparameter, bis [[NR-41]] beantwortet ist. Das ist eine Ausnahme von K1 Regel 4, wie [[COLL-01]] eine ist; [[ADR-0036]] P1 gibt diese Rechnungen ausdrücklich der Bibliothek.

**Warum ohne Karte.** Die Gegenantwort, die Rechnungen über Interfaces mit mehreren Typparametern, kann heute niemand schreiben; das Modell hielte an jedem Vektor an, statt einen Wert oder einen Fehler zu geben. Kein Programm bekommt unter ihr einen Fehler, den es unter der Empfehlung nicht bekommt.

| Programm | ergibt |
| --- | --- |
| `(+ (vec2 1.0 2.0) (vec2 0.5 0.5))` | (1.5, 2.5) |
| `(* 2.0 (vec2 1.0 2.0))` | (2.0, 4.0) |
| `(* (vec2 1.0 2.0) 2)` | (2.0, 4.0): Die `2` ist eine `Float`, weil neben einem `Vec2` eine `Float` erwartet wird (N34, [[NUM-08]]) |
| `(+ 1.0 (vec2 0.5 0.5))` | (1.5, 1.5) |
| `(/ (vec2 1.0 2.0) (vec2 2.0 4.0))` | (0.5, 0.5) |
| `(+ (vec2 1.0 2.0) (vec3 1.0 2.0 3.0))` | `E-TYP-09` |
| `(* (ivec2 1 2) 0.5)` | `E-TYP-09`: neben einem `IVec2` wird ein `Int` erwartet ([[NUM-06]]) |
| `(* (ivec2 1 2) 3)` | (3, 6) |
| `(< (vec2 1.0 2.0) (vec2 3.0 4.0))` | `E-TYP-09`: Vektoren haben keine Ordnung |
| `(defop f [(a t) (b t)] -> t (+ a b)) (f (vec2 1.0 2.0) (vec2 1.0 1.0))` | hält an wie heute: Ob `+` über einen Typparameter geht, sagt [[NR-41]] |

**Sätze:** N31, N33 bis N39, N43, N62, N63, N66, N67, N72; die Tabelle als Ganzes ist kein eigener Satz.

### W3 Rechenzeichen mit mehr als zwei Argumenten (Wurzel)

**Frage.** ADR-0017 lässt der Bibliothek, „in welcher Reihenfolge ein Aufruf mit mehr als zwei Zahlen rechnet“. K1 Regel 3 nennt `+` und `and` als Operatoren mit beliebig vielen Argumenten am Ende, und der Beleg darunter zählt die Rechenzeichen dazu. Der Korpus schreibt `(* s.trans a (rgb 1.0 0.9 0.8))` (17-rauch), `(+ a b c d e f)` (in `korpus/neu/` einmal mit sechs, einmal mit vier, einmal mit drei Zahlen) und `(- (control zerfall))` (17) und `(- (second p))` (31) mit einem.

**Empfehlung.** `+`, `*`, `/`, `and` und `or` nehmen zwei oder mehr Argumente (N3), `-` ebenso; ob `-` auch eines nimmt, ist Karte 5. Mit mehr als zwei rechnen sie von links (N4). `(and a b)` ist wahr, wenn beide wahr sind, `(or a b)`, wenn eines wahr ist (N5, N6); wie bei jedem Operator rechnen `and` und `or` jedes Argument (`kern.md` 1.1). `mod`, `<`, `=`, `>`, `<=`, `>=` nehmen genau zwei, `not` genau eines.

**Warum ohne Karte.** Von links ist die Leserichtung und die übliche Lesart in Lisp-Sprachen. Eine andere Reihenfolge ändert bei `Float` nur, wie gerundet wird, und bei `Int` nur, ob am Rand eine Warnung kommt, denn das Umlaufen nach [[NUM-03]] gibt in jeder Reihenfolge denselben Wert. Groß wird der Unterschied nur, wo sich Zahlen auslöschen, wie in der Zeile mit 100000000.0 unten; kein Programm von der Bühne hat eine solche Stelle, und sonst zeigt ihn nur eine Messung (ADR-0079 Satz 2).

| Programm | ergibt |
| --- | --- |
| `(+ 1 2 3)` | 6 |
| `(+ 1 2 0.5)` | 3.5: Die 0.5 macht die ganze Rechnung zur `Float` ([[TYPE-01]], [[NUM-07]], [[NUM-08]]) |
| `(- 10 1 2)` | 7 |
| `(/ 100 2 5)` | 10 |
| `(- 5)` | -5 unter Karte 5 A, sonst `E-AUFRUF-01` |
| `(+ 1)` | `E-AUFRUF-01` |
| `(+ 1.0 100000000.0 -100000000.0)` | 0.0: von links ist 1.0 + 100000000.0 schon 100000000.0 in binary32; von rechts wäre es 1.0 |
| `(+ 2147483647 1 -1)` | 2147483647, mit zwei Warnungen: Beide Schritte verlassen den Bereich ([[NUM-04]]) |
| `(and true false true)` | falsch |
| `(or false false true)` | wahr |
| `(and true 1)` | `E-TYP-09` |
| `(not true false)` | `E-AUFRUF-01` |

**Sätze:** N3, N4, N5, N6.

### W4 Was ein Name ist, den keine Regel nennt (Konflikt in der Zeit)

**Frage.** Nach [[MOD-05]] sieht jedes Modul „jeden Namen der Bibliothek“. Ist ein Name, den kein Satz der Bibliothek nennt, dann `E-NAME-01`?

**Empfehlung.** Noch nicht. Solange die Bibliothek nicht vollständig ist, hält das Modell an jedem Namen, den kein Satz nennt, weiter am Kasten `library` an, wie heute (Z8). Erst das letzte Paket der Bibliothek schließt die Liste; dann wird ein unbekannter Name `E-NAME-01`. Dieses Paket macht also aus etwa 40 Namen bekannte Namen und lässt alle anderen, wie sie sind: `floor-int` unter Karte 2 B, `is-none` (36-bedienung) oder `smooth` halten an und sind keine Fehler.

**Warum ohne Karte.** Es ändert kein Urteil, das heute gilt, und legt nichts fest, was die nächsten Pakete binden würde. Der Konflikt ist einer der Zeit: [[MOD-05]] setzt eine vollständige Liste voraus, die es erst am Ende gibt.

## Kleine Fragen

Bei jeder sagt entschiedener Text die Richtung, oder die Empfehlung ergänzt ihn, wo er schweigt, und kein Programm von der Bühne läuft unter einer anderen Antwort anders. Der Merge entscheidet sie einzeln (ADR-0047 Satz 4).

P1, `-` mit einem Argument, ist nach der Durchsicht Karte 5: Unter der Gegenantwort bekommen zwei Programme einen Fehler, und die Empfehlung macht eine Ausnahme von K1 Regel 4, wie `kern.md` 10.4 sie liest.

**P2 Negieren und Betrag bei −2147483648.** Empfehlung: Sie laufen um wie eine Grundrechenart und warnen wie sie (N9, N10). `(- -2147483648)` (unter Karte 5 B `(neg -2147483648)`) und `(abs -2147483648)` ergeben −2147483648 und eine Warnung zur Laufzeit. So rechnet auch WGSL mit `i32`. Kein Programm erreicht diese Zahl.

**P3 `>`, `<=`, `>=`.** Empfehlung: aus `<` und `=` gebaut (N11 bis N13), also mit [[NUM-17]] und [[NUM-18]] auch für `Float`: Mit einem NaN ist jeder Vergleich falsch.

| Programm | ergibt |
| --- | --- |
| `(> 2 1)` | wahr |
| `(<= 1.0 1.0)` | wahr |
| `(>= 0.0 -0.0)` | wahr |
| `(> 1 0.5)` | wahr (die 1 ist eine `Float`, [[NUM-07]]) |

**P4 `min` und `max` bei Gleichstand und NaN.** Empfehlung: `(min a b)` ist `b`, wenn `b` kleiner ist oder `a` ein NaN, sonst `a` (N14, N15). Bei Gleichstand kommt also das erste heraus, wie bei `min-of` ([[COLL-62]]), und ein NaN fällt weg, solange das andere Argument eine Zahl ist. `kern.md` 10.3 gibt die Frage nach NaN an NM. Das Modell rechnet kein NaN (Kasten `non-finite`), die Zeilen mit NaN rechne ich von Hand. Beide Argumente haben einen Typ, und eine `Float` macht ein Literal ohne Punkt daneben zur `Float` (N17), wie [[NUM-07]] es für Grundrechenarten sagt.

| Programm | ergibt |
| --- | --- |
| `(min 1 2)` | 1 |
| `(max 0.0 -0.0)` | 0.0 (das erste) |
| `(max -0.0 0.0)` | -0.0 |
| `(min 4 2.5)` | 2.5 |
| `(min (/ 0.0 0.0) 1.0)`, von Hand | 1.0 |
| `(min 1.0 (/ 0.0 0.0))`, von Hand | 1.0 |
| `(max 1 2 3)` | `E-AUFRUF-01` (zweistellig, `kern.md` 10.1 F1) |

**P5 `clamp`.** Empfehlung: `(clamp x lo hi)` ist `(min (max x lo) hi)` (N16), wie WGSL `clamp` beschreibt. Ist `lo` größer als `hi`, kommt `hi` heraus; ein NaN als `x` wird `lo`.

| Programm | ergibt |
| --- | --- |
| `(clamp 1.5 0.0 1.0)` | 1.0 |
| `(clamp -3 0 10)` | 0 |
| `(clamp 0.5 1.0 0.0)` | 0.0 |

**P6 `abs`.** Empfehlung: Bei einer `Float` löscht `abs` das Vorzeichen (N18), auch bei -0.0 und NaN; bei einem `Int` ist es die Zahl oder ihre Negation (N19), mit P2 am Rand. Über Vektoren je Komponente (N33).

| Programm | ergibt |
| --- | --- |
| `(abs -2.5)` | 2.5 |
| `(abs -0.0)` | 0.0 |
| `(abs -7)` | 7 |

**P7 `sqrt`.** Empfehlung: die Wurzel nach IEEE 754 in binary32, korrekt gerundet (N20). IEEE 754 verlangt das für die Wurzel wie für die Grundrechenarten; damit gilt „auf das Bit“ ([[ZS-10]]). Die Wurzel einer negativen Zahl ist NaN, ein Wert ([[NUM-11]] sinngemäß, `ne-abschluss.md` 6.5); das Modell hält dort am Kasten `non-finite` an. Formen mit Ersatzwert für NaN (`kern.md` 10.3) kommen mit Teil 2.

| Programm | ergibt |
| --- | --- |
| `(sqrt 2.0)` | 1.4142135 (genau 1.41421353816986083984375) |
| `(sqrt 16)` | 4.0 (die 16 ist eine `Float`) |
| `(sqrt -1.0)` | NaN, im Modell Kasten `non-finite` |

**P8 `round` bei Gleichstand.** Empfehlung: zur geraden Zahl (N22), für `round` wie für `round-int`. Das ist die Rundung von [[NUM-10]] und [[NUM-11]] und die von `round` in WGSL. Der Unterschied zu „weg von der Null“ zeigt sich nur an genau x.5; SZ-12 (`(round (* 100.0 ort.x))`) trifft das mit einer Lage vom Tracker praktisch nie.

**P9 Umwandeln.** Empfehlung: `(float n)` macht aus einem `Int` die nächste `Float`, bei Gleichstand die gerade (N28). Von `Float` zu `Int` (unter Karte 2 A `floor-int`, `ceil-int`, `round-int` und `int`, unter B `floor`, `ceil` und `round`) wird auf den Bereich begrenzt, NaN wird 0, und es gibt eine Warnung zur Laufzeit (N25, N27), wie die Zeile der Tabelle in `ne-abschluss.md` 6.2 es in der Richtung entschieden hat. Der Name `float` ist neu; im Korpus steht keine Umwandlung von `Int` nach `Float`, das alte `33-schritte` hätte sie für `(* 0.02 i)` gebraucht.

| Programm | ergibt |
| --- | --- |
| `(float 3)` | 3.0 |
| `(float 16777217)` | 16777216.0 |
| `(* 0.02 (float 5))` | 0.099999994 (0.02 ist in binary32 etwas kleiner als 0.02) |
| `(* 0.02 5)` | 0.099999994 (die 5 ist ein Literal und wird `Float`) |
| `(let [i 5] (* 0.02 i))` | `E-TYP-09` ([[NUM-05]]) |
| `(int -2.7)` | -2 |
| `(int 30000000000.0)` | 2147483647, mit Warnung |
| `(int (/ 0.0 0.0))`, von Hand | 0, mit Warnung |
| `(round-int -0.5)` | 0 |

**P10 `mix`.** Empfehlung: `(mix a b w)` ist `(lerp a b w)` (N29), für jeden Typ mit einer Instanz von `Lerp`. Der Korpus schreibt `mix` 14-mal, `lerp` als Methode von `Lerp` fünfmal; `mix` ist der Name aus GLSL und WGSL. Zwei Namen für eine Sache sind nicht schön, aber kein Satz verbietet es, und wer `mix` schreibt, soll nicht anhalten. Eine Gegenantwort, die `mix` streicht, verlangt weder ein entschiedener Satz noch ein Programm: K1 Regel 4 spricht von den Signaturen eines Namens, nicht von zwei Namen für eine Sache. Ohne `mix` blieben 31-daten und SZ-03 an diesen Stellen stehen (W4); eine echte Wahl, die man auf einer Karte zeigen könnte, gibt es hier nicht.

| Programm | ergibt |
| --- | --- |
| `(mix 0.0 10.0 0.25)` | 2.5 |
| `(mix 1 2 0.5)` | `E-TYP-12` wie `(lerp 1 2 0.5)` ([[FADE-19]]) |
| `(mix (vec2 0.0 0.0) (vec2 2.0 4.0) 0.5)` | (1.0, 2.0) |

**P11 Vektoren.** Empfehlung: `Vec2` und `Vec3` mit `Float`, `IVec2` und `IVec3` mit `Int` (N30). `vec2`, `vec3`, `ivec2` und `ivec3` nehmen Zahlen und Vektoren ihrer Art, deren Komponenten zusammen ihre Länge ergeben, oder eine einzige Zahl für alle Komponenten (N31); so liest sich K1 Regel 3, die `vec3` unter den Operatoren mit beliebig vielen Argumenten nennt. Die Komponenten heißen `x`, `y`, `z` (N32); Schreibweisen wie `.xy` kommen im Korpus nicht vor und gehören nicht hierher. Die Operatoren auf einer Zahl (`abs`, `floor`, `ceil`, `round`, `fract`, `sqrt`, `min`, `max`, `clamp`) rechnen über einen Vektor je Komponente; das sagt N33 für sie mit. `IVec2` ist neu gegenüber [[67-rasters]], das `ivec3` kennt; SZ-09 schreibt `(texel c (ivec2 (- px.x 1) px.y) :edge :wrap)`. `Vec4` schreibt der Korpus nicht; es bleibt draußen.

| Programm | ergibt |
| --- | --- |
| `(vec2 1 2)` | (1.0, 2.0) |
| `(vec3 (vec2 1.0 2.0) 3.0)` | (1.0, 2.0, 3.0) |
| `(vec2 0.5)` | (0.5, 0.5) |
| `(vec2 1.0 2.0 3.0)` | `E-AUFRUF-01` |
| `(ivec2 1 2.5)` | `E-TYP-09` |
| `(let [v (vec2 1.0 2.0)] v.y)` | 2.0 |
| `(let [v (vec2 1.0 2.0)] v.z)` | `E-TYP-11`: `Vec2` hat kein Feld `z`, wie bei einem Record ([[REC-04]]) |
| `(= (vec2 0.0 1.0) (vec2 -0.0 1.0))` | wahr ([[NUM-17]] je Komponente) |
| `(abs (vec2 -1.0 2.0))` | (1.0, 2.0) |

**P12 `dot`, `length`, `distance`, `normalize`.** Empfehlung: `dot` addiert die Produkte je Komponente von `x` an, jede Rechnung einzeln gerundet, ohne verschmolzenes Multiplizieren (N36); `length` ist `(sqrt (dot v v))` (N37), `distance` ist `(length (- a b))` (N38), `normalize` teilt jede Komponente durch `(length v)` (N39). Eine feste Reihenfolge ist nötig für „auf das Bit“; WGSL legt sie nicht fest, auf der GPU gilt „so genau, wie zwei Rechner übereinstimmen“ ([[ZS-10]]). `normalize` eines Nullvektors ist (NaN, NaN): eine der Ursachen von NaN, für die `kern.md` 10.3 Formen mit Ersatzwert will; die kommen mit Teil 2.

| Programm | ergibt |
| --- | --- |
| `(dot (vec2 1.0 2.0) (vec2 3.0 4.0))` | 11.0 |
| `(length (vec2 3.0 4.0))` | 5.0 |
| `(distance (vec2 1.0 1.0) (vec2 4.0 5.0))` | 5.0 |
| `(normalize (vec2 3.0 4.0))` | (0.6, 0.8), genau (0.60000002384…, 0.80000001192…) |
| `(normalize (vec2 0.0 0.0))` | (NaN, NaN), im Modell Kasten `non-finite` |

**P13 `rgb` und die Kanäle einer Farbe.** Empfehlung: `(rgb r g b)` ist die Farbe (r, g, b, 1) (N41); `rgba` multipliziert selbst ([[RASTER-53]]). Die Kanäle heißen `r`, `g`, `b`, `a` und geben die gespeicherten, vormultiplizierten Werte (N42). Werte außerhalb von 0 bis 1 sind erlaubt; eine lineare Farbe für Licht darf heller als 1 sein. `=` vergleicht je Kanal.

| Programm | ergibt |
| --- | --- |
| `(rgb 1 1 1)` | (1.0, 1.0, 1.0, 1.0) |
| `(rgba 1.0 0.0 0.0 0.5)` | (0.5, 0.0, 0.0, 0.5) |
| `(let [c (rgba 1.0 0.0 0.0 0.5)] c.r)` | 0.5 |
| `(rgb 2.0 0.0 0.0)` | (2.0, 0.0, 0.0, 1.0) |

**P14 `Option` und `or-else`.** Empfehlung: `Option` ist das eingebaute Enum mit den Fällen `(Some x)` und `(None)` (`kern.md` 2 Nr. 4), sein Typ `(Option T)` (N44). Es verhält sich wie jedes Enum: `match`, [[ENUM-02]] (also `(None)` mit Klammern), Gleichheit nach [[IFACE-02]]. `(or-else o x)` ist der Wert in `o`, wenn `o` ein `(Some …)` ist, und sonst `x` (N45); `x` wird als Argument immer gerechnet (`kern.md` 1.1). `or-else` für `Result` gehört zum Paket Fehler.

| Programm | ergibt |
| --- | --- |
| `(or-else (Some 3) 0)` | 3 |
| `(or-else (None) 0)` | 0 |
| `(= (Some 1) (Some 1))` | wahr |
| `(or-else (Some 1) 0.5)` | 1.0: Die 1 wird `Float`, weil der Ausdruck seine Typen gemeinsam bestimmt ([[TYPE-01]], [[NUM-08]]) |
| `(or-else (Some 1) true)` | `E-TYP-09` |
| `(let [o (Some 2)] (match o ((Some x) (* x 10)) ((None) 0)))` | 20 |

**P15 Operatoren auf Listen.** Empfehlung, jede auf einer Liste, mit einem Delegate, wo einer steht ([[FN-05]]): `(remove-where xs pred)` sind die Elemente, für die `pred` falsch ist, in ihrer Folge (N47); `(update-where xs pred f)` ersetzt jedes Element, für das `pred` wahr ist, durch `(f x)` (N48); `(flatten xss)` hängt die Listen einer Liste in ihrer Folge aneinander (N49); `(take xs n)` sind die ersten `n` Elemente, alle, wenn es weniger sind, keines, wenn `n` kleiner als 1 ist (N50); `(take-last xs n)` ebenso die letzten (N51); `(drop-last xs)` ist die Liste ohne ihr letztes Element und die leere Liste bleibt leer (N52, N53); `(find xs pred)` ist `(Some x)` mit dem ersten Element, für das `pred` wahr ist, sonst `(None)` (N54), `find-last` mit dem letzten (N55). `find` gibt `Option` nach der entschiedenen Zeile „Suche … `Option`“. Auf Pools gehen sie nicht; dort schreibt man `filter` ([[64-collections]]).

| Programm | ergibt |
| --- | --- |
| `(remove-where [1 2 3 4] (fn [x] (= (mod x 2) 0)))` | [1 3] |
| `(update-where [1 2 3] (fn [x] (< 1 x)) (fn [x] (* x 10)))` | [1 20 30] |
| `(flatten [[1 2] [] [3]])` | [1 2 3] |
| `(take [1 2 3] 2)` | [1 2] |
| `(take [1 2 3] 5)` | [1 2 3] |
| `(take-last [1 2 3] 2)` | [2 3] |
| `(drop-last [1 2 3])` | [1 2] |
| `(drop-last (list Int))` | [] |
| `(drop-last [1 2 3] 1)` | `E-AUFRUF-01`: `drop-last` nimmt eine Liste (so schreibt es das alte `27-bloom`) |
| `(find [1 2 3 4] (fn [x] (< 2 x)))` | `(Some 3)` |
| `(find-last [1 2 3 4] (fn [x] (< 2 x)))` | `(Some 4)` |
| `(find [1 2] (fn [x] (< 5 x)))` | `(None)` |

**P16 `Lerp` für Vektoren und Farben.** Empfehlung: Die Bibliothek hat Instanzen von `Lerp` für `Vec2`, `Vec3` und `Color`, je Komponente nach der Formel von [[FADE-18]] (N40); für `IVec2` und `IVec3` keine, wie für `Int` ([[FADE-19]]). Damit blendet `xfade` auch Farben und Lagen über ([[63-transitions]]). Beispiele unter P10 und Karte 6.

**P17 `StrokeId`.** Empfehlung: `StrokeId` ist ein Typ der Bibliothek wie `Id` (`kern.md` 4.6): vergleichbar mit `=`, als Schlüssel brauchbar, ohne Literal; seine Werte kommen vom Stift (N72). In SZ-16 hält damit das Feld `id` von `Stroke` nicht mehr an. `Curve` geht an das Paket Zeichnen (siehe „Die Grenze“).

| Programm | ergibt |
| --- | --- |
| `(defrecord S (id StrokeId)) (derive Eq S)` | gültig: `StrokeId` hat `=` |
| `(defrecord S (id StrokeId)) (S :id 3)` | `E-TYP-09`: Ein `Int` ist keine `StrokeId` |

**P18 `now`.** Empfehlung: `now` ist die Show-Zeit des Ticks, als `ShowTime` (N60): der Zeitpunkt des Ticks auf dem Raster seiner Island, nicht die Uhr, wenn er rechnet. Das liest `kern.md` 1.3 („Im Tick feste Werte“) und `ne-abschluss.md` 6.6 Nr. 1 („Zeit ändert nie, was ein Tick rechnet“) zusammen mit [[ISLAND-27]], die `tick-dt` als Spanne dieser Show-Zeit sagt. Am Beispiel einer Island im Bildtakt ohne Bildschirm ([[ISLAND-23]]):

| Programm, Island `main` ohne Bildschirm | ergibt in den Ticks 1, 2, 3 |
| --- | --- |
| `(seconds now)` | 0.0, 0.016666668, 0.033333335 |
| `(< now (prev now now))` | falsch, falsch, falsch |

**P19 `tick-dt` als Wert.** Empfehlung: `tick-dt` ist eine `Duration` (N61). [[ISLAND-27]] nennt ihn „die Show-Zeit seit dem vorigen ausgeführten Tick“, also eine Spanne; [[ISLAND-30]] macht daraus `tick-rate` in Sekunden.

| Programm, Island mit `:tick 120` | ergibt im ersten Tick |
| --- | --- |
| `(seconds tick-dt)` | 0.008333334 ([[ISLAND-29]]: die erste Periode) |
| `(= tick-dt (seconds (/ 1.0 120.0)))` | falsch: 1/120 als `Float` ist nicht genau 2.116.800.000 Einheiten |
| `(+ (prev a 0.0) (seconds tick-dt))` über drei Ticks | 0.008333334, 0.016666668, 0.025000002 |

**P20 Rechnen mit Zeiten.** Empfehlung: `ShowTime` minus `ShowTime` ist eine `Duration`; `ShowTime` plus oder minus `Duration` eine `ShowTime`; `Duration` plus oder minus `Duration` eine `Duration`, `-` mit einer `Duration` negiert sie (N62). `<`, `=` und alles, was darauf gebaut ist (`>`, `<=`, `>=`, `min`, `max`, `clamp`), vergleichen zwei Zeiten desselben Typs (N63). `ShowTime` plus `ShowTime` gibt es nicht, ebenso wenig Zeit mal Zahl; der Korpus braucht es nicht.

| Programm | ergibt |
| --- | --- |
| `(- now now)` | die Dauer 0 |
| `(< (seconds 1.0) (seconds 2.0))` | wahr |
| `(+ now now)` | `E-TYP-09` |
| `(+ tick-dt 1.0)` | `E-TYP-09`: eine Zahl ist keine Dauer |
| `(max (seconds 1.0) tick-dt)` | die Dauer 254.016.000.000 |

**P21 Breite und Umlaufen der Zeit.** Empfehlung: `ShowTime` hat 128 Bit, `Duration` 64 Bit, beide mit Vorzeichen (N59), wie v0.2 es schreibt (ADR-0017, „Zeit hat eigene Typen“; nicht entschieden). Verlässt eine Rechnung den Bereich, läuft sie um und warnt, wie [[NUM-03]] und [[NUM-04]] es für `Int` sagen (N64, N65). 64 Bit reichen für Dauern bis gut 420 Tage. Eine Installation, die länger läuft, erreicht den Rand, wenn sie die Spanne seit ihrem Start ausrechnet; dann läuft die Spanne um und warnt. Kein Programm von der Bühne rechnet eine Spanne über seine ganze Laufzeit aus.

| Programm | ergibt |
| --- | --- |
| `(let [t (+ (+ now (seconds 20000000.0)) (seconds 20000000.0))] (< now t))` | wahr: `ShowTime` hält die Summe (N59) |
| `(+ (seconds 20000000.0) (seconds 20000000.0))` | die Dauer −8.286.104.073.709.551.616, mit Warnung (N64, N65) |
| `(let [t (+ (+ now (seconds 20000000.0)) (seconds 20000000.0))] (- t now))` | ebenso: Die Spanne passt nicht in 64 Bit |

**P22 Wie `seconds` rundet.** Empfehlung (unter Karte 1 A; unter B und C für die jeweilige Richtung): Aus einer `Float` wird die nächste ganze Zahl von Einheiten, bei Gleichstand die gerade; außerhalb des Bereichs von `Duration` die nächste Grenze, NaN wird 0, mit einer Warnung zur Laufzeit wie beim Umwandeln (N68, N25 bis N27). Ein `Int` ist genau. Aus einer Zeit wird die nächste `Float` zum genauen Bruch, also einmal gerundet (N67). So ist `(seconds tick-dt)` bei 120 Hz in jedem Tick dieselbe Zahl, auch nach einer Woche.

| Programm | ergibt |
| --- | --- |
| `(seconds 0.1)` | 25.401.600.379 Einheiten: 0.1 ist in binary32 0.100000001490116…, das Produkt wird gerundet |
| `(seconds 2)` | 508.032.000.000 Einheiten |
| `(seconds (seconds 0.5))` | 0.5 |
| `(seconds 100000000000.0)` | 9.223.372.036.854.775.807 Einheiten, mit Warnung |

**P23 Eine Form, die periodisch auf der ganzzahligen Zeit rechnet.** Empfehlung: `(cycle t d)` ist der Anteil, den `t` in einer Periode der Dauer `d` erreicht hat, als `Float` von 0 bis unter 1, genau gerechnet und einmal gerundet (N69 bis N71). ADR-0017 verlangt so eine Form („Die Bibliothek braucht deshalb Formen, die periodisch auf der ganzzahligen Zeit rechnen“), weil `(seconds now)` nach einem Tag nur noch auf 7,8 ms genau ist. `(cycle now (seconds 2.0))` läuft in jeder Woche der Show gleich glatt. Kein Programm schreibt es heute; SZ-01 rechnet den Takt mit `(seconds now)` und bleibt so gültig. Der Name ist offen für Johannes' Wort; `phase` steht im Korpus schon als Name von Feldern und Bindungen.

| Programm | ergibt |
| --- | --- |
| `(cycle t (seconds 2.0))` mit `t` bei 3,25 s | 0.625 |
| `(cycle t (seconds 2.0))` mit `t` bei 1 Tag und 0,25 s | 0.125, genau wie am ersten Tag |
| `(cycle t (seconds 0.0))` | 0.0 mit Warnung, wie die Division durch null ([[NUM-15]], [[NUM-16]]) |

## Folgerungen aus entschiedenem Text und den Empfehlungen

Sie brauchen keine Antwort, nur deine Bestätigung beim Merge.

- **Z1 Der Kasten `library-modules` fällt weg** ([[70-modules]]). `(use core)` hält nicht mehr an und bringt nach [[MOD-06]] nichts dazu. `korpus/22-pga.fuga` Zeile 25 nennt `(use korpus.pga-gen)`, ein erzeugtes Modul, das im Korpus fehlt; das wird `E-MODUL-01` nach [[MOD-46]], unter jeder Antwort. Die Entscheidung trägt es unter `expects` ([[ADR-0037]]).
- **Z2 Der Kasten `time-values` schrumpft** ([[60-islands]]). `now` und `tick-dt` als Werte kennt das Modell dann (N60, N61). Es bleiben `:max-dt` mit einem anderen Wert als 100 ms, das der Kasten an kern 7 Nr. 9 und NM gibt und das mit Teil 2 kommt, und ein `prev` über `tick-rate`, das kern 4.1 Nr. 2 braucht.
- **Z3 Vektoren abseits ihrer Lage halten nicht mehr an** ([[67-rasters]]). `(vec2 0.5 0.5)` ergibt (0.5, 0.5), `(+ 1.0 (vec2 0.5 0.5))` ergibt (1.5, 1.5); die Beispiele dort, die heute am Kasten `library` anhalten, bekommen diese Werte. Das Beispiel von [[RASTER-53]], `(rgba 1.0 0.0 0.0 0.5)`, ergibt (0.5, 0.0, 0.0, 0.5).
- **Z4 Die acht Operatoren bekommen ihre Zahl von Argumenten.** Die Beispiele in [[20-expressions]], die heute an `(+ 1)`, `(+ 1 2 3)` und `(not true false)` anhalten, ergeben `E-AUFRUF-01`, 6 und `E-AUFRUF-01`.
- **Z5 Neue Warnungen zur Laufzeit gehen in den Kasten `warnings`** ([[20-expressions]]), wie die nach [[NUM-04]]: N10, N27, N65 und N71. NaN aus `sqrt`, `normalize` und `(/ 0.0 0.0)` bleibt beim Kasten `non-finite`.
- **Z6 `merge` bekommt Code** ([[EACH-33]], entschieden). Das Modell führt Events zusammen, wo sie von Islands des Programms kommen; von einem Gerät hält es weiter an der Quelle an (Kasten `sources`).
- **Z7 [[FADE-19]] bleibt, wie es ist.** N40 bringt weitere Instanzen von `Lerp`; der Satz „mit einer Instanz für `Float`“ sagt nicht, dass es nur diese gibt. Die drei Programme mit `smooth` in [[IFACE-03]] halten weiter an, jetzt an `exp` (Teil 2).
- **Z8 Der Kasten `library` bleibt** (W4), für jeden Namen, den kein Satz nennt.
- **Z9 Zeitcodes in SZ-11 werden Fehler.** SZ-11 schreibt in den Zeilen 46, 51, 58 und 65 Zeitcodes wie `00:00:20:00` in `(Some (Sprung …))`, also in einen Record und nicht dorthin, wo eine Deklaration sie liest. Heute hält das Modell vorher an `Some` an; sobald es `Some` kennt, liest es weiter und meldet `E-BLATT-01` ([[READ-20]]), unter jeder Antwort. In `korpus/neu/` darf kein Programm einen Fehler haben (`korpus/neu/README.md`). Der Bau schreibt die Stellen deshalb als Dauern, wie Karte 1 sie schreibt: unter A und B `(seconds 20.0)`, `(seconds 0.0)`, `(seconds 270.0)` und `(seconds 240.0)`, unter C mit `duration`, unter D als Zahl.

## Der Korpus unter den Empfehlungen

Was sich an den Dateien in `korpus/neu/` und im alten Korpus ändert, wenn alle Empfehlungen gelten (Karten 1 bis 6 jeweils A). Ein Programm, das heute an einer Stelle anhält, kommt an ihr vorbei und hält an der nächsten an; das zählt hier nicht. Gezählt sind die neuen Fehler.

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/SZ-12-garten.fuga` | Zeile 42 `(last g.stapel :else k)` | `E-AUFRUF-01` (Karte 3 A) | `(or-else (last g.stapel) k)` |
| `neu/SZ-12-garten.fuga` | Zeile 47, `n` aus `(min 4 (floor …))` an `(n Int)` | `E-TYP-09` (Karte 2 A) | `(min 4 (floor-int (/ p.alter wuchs)))` |
| `neu/SZ-12-garten.fuga` | Zeile 69 `:saat (round (* 100.0 ort.x))` | `E-TYP-09` (Karte 2 A) | `(round-int (* 100.0 ort.x))` |
| `neu/SZ-11-timeline-mit-spuren.fuga` | Zeilen 46, 51, 58 und 65, Zeitcodes in `(Some (Sprung …))` | `E-BLATT-01` (Z9, unter jeder Antwort) | `(seconds 20.0)` und die anderen Dauern |
| `neu/15-strich-leben.fuga` | Zeilen 13 und 15 `(since Time)` | Fehler nach [[TYPE-09]] (Karte 1, unter jeder Antwort) | `(since ShowTime)` |
| `neu/31-daten.fuga` | Zeile 50 `(first p)` über einem Paar | `E-TYP-09` unter beiden Antworten von Karte 3, sobald `p` einen Typ hat (Teil 2) | was Teil 2 für Paare sagt |
| `korpus/22-pga.fuga` | Zeile 25 `(use korpus.pga-gen)` | `E-MODUL-01` (Z1, unter jeder Antwort) | bleibt; das Modul wird erzeugt und fehlt im Korpus |
| `korpus/37-last.fuga` | Zeile 28 `:max-steps (round (mix 32.0 96.0 q))` | `E-TYP-09` (Karte 2 A), sobald der Prüfer `raymarch-bild` kennt | bleibt (alter Korpus) |
| `korpus/08-smooth.fuga` | Zeile 29 `(> (last trace) 0.99)` | `E-TYP-09` (Karte 3 A), sobald das Modell `Test` liest, an dem es vorher anhält | bleibt (alter Korpus) |
| `korpus/27-bloom.fuga` | Zeile 29 `(drop-last runter 1)` | `E-AUFRUF-01` (P15), sobald das Modell bis dorthin liest | bleibt (alter Korpus) |

Für die Dateien in `korpus/neu/` empfehle ich, dass der Bau die drei Zeilen von SZ-12, die vier von SZ-11 und die zwei von 15 so umschreibt, wie die Antworten es sagen, und die Seite `product/SZ-12.md` auf die neue Fassung zeigt, wie Pull Request 255 (der neue Ordner `korpus/neu/`) es mit den anderen Szenarien getan hat. Die alten Dateien bleiben, wie sie sind; ihre Fehler stehen in der Entscheidung unter `expects` ([[ADR-0037]]). Unter Karte 2 B fallen die beiden Zeilen 47 und 69 weg und `37-last` bleibt ohne Fehler; dafür schreibt SZ-01 `(floor phase)`. Unter Karte 3 B fällt Zeile 42 weg, und 33-schritte bekommt `E-AUFRUF-01` in Zeile 40, `28-ledraum` (alt, `(or-else (first …) (control blick))`) ebenso. Unter Karte 1 B, C oder D, Karte 4 B und Karte 5 B kommen die Stellen dazu, die die Karten nennen; unter Karte 6 B kommt kein Fehler dazu, aber 24-delegates sieht anders aus.

Was in `korpus/neu/` danach noch anhält, liegt außerhalb dieses Pakets; die häufigsten Gründe: die Angaben von `Control` (49-mal), `(Texture Color)` (24), `fill` (20), die Quellen (33), `Trigger` (15), `fired?` (13), `output` (27), `smooth` (7), `exp` (6), `over` (6). Neben SZ-12 nutzen `36-bedienung` (`is-none`) und `31-daten` (`second` und `sort-by`) Namen, die dieses Paket nicht bringt; sie halten dort weiter an (W4).

## Neue Codes

Keine. Falsche Zahl von Argumenten ist `E-AUFRUF-01` ([[DEFOP-34]]), ein falscher Typ `E-TYP-09`, ein fehlendes Feld `E-TYP-11`, ein fehlendes `=` oder `Lerp` `E-TYP-12`, ein Fall ohne Klammern `E-AUFRUF-02`, ein Fall eines anderen Typs `E-MUSTER-02`, ein falsch geschriebenes `is` `E-FORM-03`, ein unbekanntes Modul `E-MODUL-01`, ein Zeitcode in einem Ausdruck `E-BLATT-01` ([[READ-20]]). Die Warnungen zur Laufzeit haben, wie die nach [[NUM-04]], noch keinen Code; das Modell zeigt sie nicht (Kasten `warnings`).

## Nicht in diesem Paket

| Was | Wohin | Grund |
| --- | --- | --- |
| `sin`, `cos`, `tan`, `exp`, `log`, `pow`, `atan2` und die anderen transzendenten Funktionen; `smoothstep`, `step`, `unit-circle`, `rotate`, `rotate-uv` | Bibliothek Teil 2 | Wie sie auf der CPU auf das Bit rechnen, ist die Wurzel [[NR-77]]; `smoothstep` und `step` gibt der Plan Teil 2. |
| Rauschen (`noise2`, `fbm`, `curl`), `random`, `random3`, `hash`, `new-id`, `id-of` | Bibliothek Teil 2 | Zufall hängt am Tick und am Kontext (`kern.md` 4.6); eigene Fragen. |
| Farben umwandeln: `shift-hue`, `fade`, `luma`, `gradient-map`, `hsv` | Bibliothek Teil 2 | Brauchen Potenzen und Winkel. |
| Formen mit Ersatzwert für NaN, der Name `:nan-guard` | Bibliothek Teil 2 | `kern.md` 10.3 nennt sie mit `log`, `pow` und `acos` zusammen. |
| Text: `str`, `format`, `upper`, `trim`, `graphemes`, Satz | Bibliothek Teil 2 | Wie eine `Float` als Text aussieht, ist eine Frage für sich. |
| Maps, Paare, `pairs`, `second`, `sort-by`, `group-by`, `get` | Bibliothek Teil 2 | `kern.md` 5 und das Paket Sammlungen geben sie an NM; kein Programm der Welt von SZ-16 braucht sie. |
| `at` mit Randregel, `set-at`, `retain`, `first?`, `is-none` | Bibliothek Teil 2 | `at` mit Randregel ist eine der fünf Zeilen von `ne-abschluss.md` 6.2; sie gehört zu `at!`. |
| `Vec4`, Schreibweisen wie `.xy` | Bibliothek Teil 2 | Der Korpus schreibt sie nicht. |
| `Result`, `try`, `raise`, `at!`, `last!`, `or-else` über `Result` | Paket Fehler | Was Scheitern im Modell tut, ist offen. |
| Operatoren mit Zustand: `smooth`, `rising`, `falling`, `age`, `changed?`, `history` | Bibliothek Teil 2 (Kanten nach `kern.md` 4.3 Nr. 6) | Sie sind Bibliothek auf `prev` und brauchen die Regeln über Zustand in Operatoren. |
| `hold-when` | schon entschieden | eine Umschreibung (`kern.md` 1.2, E7, E14, H6), kein Name der Bibliothek |
| `derive` mit `Lerp`, die Menge der ableitbaren Interfaces, eigene Instanzen von `Lerp` | Bibliothek Teil 2 | `kern.md` K5: „Die Menge und die Regel für diskrete Felder gehören zu NM.“ Kein Programm der Welt von SZ-16 braucht sie. |
| die Namen der Operatoren, die umlaufen sollen | Bibliothek Teil 2 | ADR-0017 lässt sie der Bibliothek; kein Programm in `korpus/neu/` schreibt einen. |
| `not=` | Bibliothek Teil 2 | Kein Programm in `korpus/neu/` schreibt es. |
| `:max-dt` mit einem anderen Wert als 100 ms | Bibliothek Teil 2 | Der Kasten `time-values` gibt es an kern 7 Nr. 9 und NM (Z2). |
| `Curve`, `(Curve T)` | Paket Zeichnen | siehe „Die Grenze“ |
| `Control`, `Trigger`, `fired?`, `PenEvent`, `Committed`, die Quellen, `level` | Paket „Quellen und Drehbuch“ | Abgesprochen mit dem Thread jenes Pakets. |
| `Venue`, `Output`, `output`, `fill`, `over`, `draw-…`, `Texture`, was ein Ausgang mit `a` tut | Pakete Geräte und Ausgänge, Zeichnen | Der Plan vom 15.12. ordnet sie dort ein. |
| `Cues`, `Presets`, `Bindings`, `Timeline`, `beats`, Timecodes wie `00:00:20:00` in Deklarationen | Show | Takt und Timeline gehören der Show; was eine Deklaration an einem Timecode liest, sagt sie ([[READ-20]]). |
| Interfaces mit mehreren Typparametern | NJ ([[NR-41]]) | W2 lässt die Frage offen. |

## Überschneidungen mit offenen Pull Requests

- Pull Request 211 (Speichern und Laden) ändert [[60-islands]] und `model/spec.py`; der Bau dieses Pakets ändert dort den Kasten `time-values` (Z2). Der Bau beginnt erst, wenn 211 auf `main` ist, oder nimmt es beim einzigen Mal, an dem er `main` hereinholt (AGENTS.md Regel 32).
- Pull Requests 221 (Kern-Verweise), 245 (Reparaturen) und 247 (Inkrementelles Rechnen) tragen auf GitHub heute nur ihre Dokumente. 245 ändert nach seinem Dokument Wortlaute in vielen Kapiteln; 247 gibt `changed?` und den Zähler „wie oft gerechnet“ an NM, die hier nicht vorkommen (Teil 2). Was ihre Bauten an [[20-expressions]] ändern, gleicht der Bau dieses Pakets an, wenn er `main` nimmt.
- Das Paket „Quellen und Drehbuch“ (noch ohne Pull Request): Grenze und Ids abgesprochen (siehe „Die Grenze“). `(rgb 1 1 1)` als Vorgabe eines `Control` rechnet nach N41; was `Control` damit tut, sagt jenes Paket.
- Pull Request 255 (der neue Ordner `korpus/neu/`, gemergt als c3e60c2) ist die Grundlage der Zahlen hier.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung ADR-0088 mit den Sätzen N1 bis N72 und jedem Punkt ohne Karte; ein neues Kapitel `73-library` mit den Regeln der Module, der Zahlen, Vektoren, Farben, `Option`, Listen und `is` (Präfix `LIB`), ein neues Kapitel `74-time` mit den Regeln der Zeit (Präfix `TIME`); im Modell die Typen der Bibliothek und die Tabelle aus W2 im Prüfer, die Werte im Rechner, die Zeit als ganze Zahl von Einheiten, `now` und `tick-dt` aus dem Raster der Islands; den Code von [[EACH-33]]; die Folgerungen Z1 bis Z9 in den Kapiteln, die sie nennen; die Zeilen von SZ-12, SZ-11 und 15 und die Einträge unter `expects`. Eine Frage, die der Bau trifft, wird NR-68.

## Belege

- Halte je Datei: ein Skript über `model/spec.py` (lädt die Spezifikation, nimmt die Programme des Treibers `model/drivers/korpus.py` und gibt je Datei Befunde und Halte aus), gelaufen an `main` c3e60c2 am 17.12.2026 in 2,3 Sekunden für 86 Dateien; die Zuordnung zu diesem Paket von Hand nach Namen. Es liegt nicht im Repository.
- Zählungen im Korpus mit `grep` über `korpus/*.fuga`, `korpus/projekt/*.fuga` und `korpus/neu/*.fuga`: `seconds` (42 Stellen in 23 Dateien unter `neu/`), `is` (13 in 4), `use` (Module wie unter W1, nur Namen ohne Punkt, sodass `korpus.audio` nicht zählt), `mix` und `lerp`, `floor`, `round`, `first`, `last`, `ShowTime` und `Time`. `-` mit einem Argument mit einem kleinen Leser für Klammern (17-rauch Zeile 76, 31-daten Zeile 49).
- Zahlen in binary32 (alle Tabellen): nachgerechnet mit `struct` in Python (Umwandeln in binary32 nach jeder Rechnung) und Brüchen für die Zeit; das ist kein Code des Modells.
- Die Codes stehen in [[DEFOP-34]] (`E-AUFRUF-01`), [[NUM-05]] (`E-TYP-09`), [[REC-04]] (`E-TYP-11`), [[FADE-19]] (`E-TYP-12`), [[ENUM-02]] (`E-AUFRUF-02`), [[MATCH-04]] (`E-MUSTER-02`), FADE-22 (`E-FORM-03` an einer Umschreibung), [[MOD-46]] (`E-MODUL-01`), [[MOD-23]] (`E-NAME-07`).

## Was danach passiert

Eine frische Durchsicht hat jeden Punkt gegen den entschiedenen Text gehalten (28 Einwände, 15 davon Pflicht); was sie fand, steht jetzt hier, die Liste im Pull Request. Daraus sind Karte 5 und Karte 6 geworden, und `Curve` ist an das Paket Zeichnen gegangen. Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Module** (W1)

- N1: Die Bibliothek hat die Module `core`, `input`, `show`, `stage`, `audio`, `time`, `text`, `sel`, `scene`, `media`, `view`, `net`, `files`, `ui`, `cluster` und `test`.
- N2: Von den Namen, die Teil 1 der Bibliothek gibt, liegen `seconds`, `cycle`, `ShowTime` und `Duration` in `time`, `StrokeId` in `input` und alle anderen in `core`.

**Rechenzeichen** (W3, Karte 5, P2, P3)

- N3: `+`, `*`, `/`, `and` und `or` nehmen zwei oder mehr Argumente.
- N4: Mit mehr als zwei Argumenten rechnen `+`, `-`, `*`, `/`, `and` und `or` von links: `(op a b c …)` ist `(op (op a b) c …)`.
- N5: `(and a b)` ist wahr, wenn `a` und `b` wahr sind, und sonst falsch.
- N6: `(or a b)` ist wahr, wenn `a` oder `b` wahr ist, und sonst falsch.
- N7 (Karte 5 A): `-` nimmt ein Argument oder mehr. Unter B: „`-` nimmt zwei oder mehr Argumente.“
- N8 (Karte 5 A): `(- x)` ist die Negation von `x`. Unter B: „`(neg x)` ist die Negation von `x`.“
- N9: Die Negation und der Betrag des `Int` −2147483648 sind −2147483648.
- N10: Die Negation und der Betrag des `Int` −2147483648 ergeben eine Warnung zur Laufzeit.
- N11: `(> a b)` ist `(< b a)`.
- N12: `(<= a b)` ist `(or (< a b) (= a b))`.
- N13: `(>= a b)` ist `(or (< b a) (= a b))`.

**Operatoren auf Zahlen** (P4 bis P10, Karte 2)

- N14: `(min a b)` ist `b`, wenn `(< b a)` gilt oder `a` NaN ist, und sonst `a`.
- N15: `(max a b)` ist `b`, wenn `(< a b)` gilt oder `a` NaN ist, und sonst `a`.
- N16: `(clamp x lo hi)` ist `(min (max x lo) hi)`.
- N17: Ist bei `min`, `max` oder `clamp` ein Argument ein `Float`, aber kein Zahlliteral ohne Punkt, wird für alle ein `Float` erwartet.
- N18: Der Betrag einer `Float` ist sie ohne Vorzeichen.
- N19: Der Betrag eines `Int` ist die Zahl, wenn sie nicht negativ ist, und sonst ihre Negation.
- N20: `(sqrt x)` ist die Quadratwurzel der `Float` `x` nach IEEE 754 in binary32, korrekt gerundet.
- N21 (Karte 2 A): `floor`, `ceil` und `round` geben zu einer `Float` die größte ganze Zahl nicht über ihr, die kleinste nicht unter ihr und die nächste, als `Float`. Unter B: „… als `Int`“, und N24 fällt weg.
- N22: Liegt eine Zahl genau zwischen zwei ganzen, geben `round` und `round-int` die gerade.
- N23: `(fract x)` ist `x` minus die größte ganze Zahl nicht über `x`, gerechnet wie `-` mit zwei `Float` ([[NUM-11]]).
- N24 (Karte 2 A): `floor-int`, `ceil-int`, `round-int` und `int` geben zu einer `Float` einen `Int`: abgerundet, aufgerundet, zur nächsten und zur Null hin.
- N25: Wird eine `Float` zum `Int` oder zur `Duration` und liegt sie außerhalb ihres Bereichs, ist das Ergebnis die nähere Grenze.
- N26: Wird ein NaN zum `Int` oder zur `Duration`, ist das Ergebnis 0.
- N27: Wird eine `Float` zum `Int` oder zur `Duration` und liegt sie außerhalb ihres Bereichs oder ist sie NaN, gibt es eine Warnung zur Laufzeit.
- N28: `(float n)` ist der `Int` `n` als `Float`, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.
- N29: `(mix a b w)` ist `(lerp a b w)`.

**Vektoren und Farben** (W2, Karte 6, P11 bis P13, P16)

- N30: Die Bibliothek hat die Typen `Vec2` und `Vec3` mit Komponenten vom Typ `Float` und `IVec2` und `IVec3` mit Komponenten vom Typ `Int`.
- N31: `vec2`, `vec3`, `ivec2` und `ivec3` nehmen Zahlen und Vektoren ihrer Art, deren Komponenten zusammen so viele sind, wie ihr Typ hat, oder eine einzige Zahl für jede Komponente.
- N32: Die Komponenten eines Vektors sind seine Felder `x`, `y` und, bei dreien, `z`.
- N33: `+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `floor`, `ceil`, `round`, `fract` und `sqrt` rechnen über Vektoren je Komponente, und eine Zahl neben einem Vektor rechnen sie mit jeder Komponente, auf welcher Seite sie auch steht.
- N34: Neben einem Vektor wird eine Zahl vom Typ seiner Komponenten erwartet.
- N35: `=` ist bei zwei Vektoren desselben Typs wahr, wenn jede Komponente gleich ist.
- N36: `(dot a b)` ist die Summe der Produkte je Komponente, von `x` an addiert, jedes Produkt und jede Summe einzeln gerundet.
- N37: `(length v)` ist `(sqrt (dot v v))`.
- N38: `(distance a b)` ist `(length (- a b))`.
- N39: `(normalize v)` teilt jede Komponente von `v` durch `(length v)`.
- N40: Die Bibliothek hat Instanzen von `Lerp` für `Vec2`, `Vec3` und `Color`, die je Komponente rechnen wie die für `Float`.
- N41: `(rgb r g b)` ist die Farbe mit den Kanälen r, g, b und a = 1.
- N42: Die Felder `r`, `g`, `b` und `a` einer Farbe sind ihre gespeicherten, vormultiplizierten Kanäle.
- N43 (Karte 6 A): Mit `Color` rechnen die Operatoren aus N33 und `=` wie mit einem Vektor aus ihren vier Kanälen. Unter B: „Die Operatoren aus N33 rechnen bei `Color` über `r`, `g` und `b`, und `a` des Ergebnisses ist das `a` der ersten Farbe unter den Argumenten.“

**`Option` und Listen** (P14, P15, Karte 3)

- N44: `(Option T)` ist das eingebaute Enum mit den Fällen `(Some x)`, mit `x` vom Typ `T`, und `(None)`.
- N45: `(or-else o x)` ist der Wert in `o`, wenn `o` ein `Some` ist, und sonst `x`.
- N46 (Karte 3 A): `first` und `last` geben das erste und das letzte Element einer Liste als `(Some x)` und `(None)`, wenn sie leer ist. Unter B: „`first` und `last` geben das erste und das letzte Element; ist die Liste leer, den Wert von `:else`, und `:else` ist Pflicht.“
- N47: `(remove-where xs p)` ist die Liste der Elemente von `xs`, für die `p` falsch ist, in ihrer Folge.
- N48: `(update-where xs p f)` ersetzt in `xs` jedes Element `x`, für das `p` wahr ist, durch `(f x)`.
- N49: `(flatten xss)` hängt die Listen der Liste `xss` in ihrer Folge aneinander.
- N50: `(take xs n)` sind die ersten `n` Elemente von `xs`, alle, wenn es weniger sind, und keines, wenn `n` kleiner als 1 ist.
- N51: `(take-last xs n)` sind die letzten `n` Elemente von `xs`, alle, wenn es weniger sind, und keines, wenn `n` kleiner als 1 ist.
- N52: `(drop-last xs)` ist `xs` ohne sein letztes Element.
- N53: `(drop-last xs)` einer leeren Liste `xs` ist die leere Liste.
- N54: `(find xs p)` ist `(Some x)` mit dem ersten Element `x`, für das `p` wahr ist, und sonst `(None)`.
- N55: `(find-last xs p)` ist `(Some x)` mit dem letzten Element `x`, für das `p` wahr ist, und sonst `(None)`.

**`is`** (Karte 4)

- N56 (Karte 4 A): `(is x F)` ist `(match x ((F _ …) true) (_ false))`, mit einem `_` für jeden Teil der Nutzlast von `F`. Unter B: „`(is a b)` ist wahr, wenn `a` und `b` denselben Fall desselben Enums tragen.“
- N57 (Karte 4 A): In `is` steht der Fall als Name ohne Klammern; anders geschrieben ist es `E-FORM-03`. Unter B fällt der Satz weg.

**Zeit** (Karte 1, P18 bis P23)

- N58: Die Bibliothek hat die Typen `ShowTime`, einen Zeitpunkt der Show, und `Duration`, eine Spanne, beide in Einheiten zu 1/254.016.000.000 Sekunde.
- N59: `ShowTime` ist eine ganze Zahl mit Vorzeichen in 128 Bit, `Duration` in 64 Bit.
- N60: `now` ist die `ShowTime` des Ticks auf dem Raster seiner Island.
- N61: `tick-dt` ist eine `Duration`.
- N62: Zwei `ShowTime` voneinander abgezogen ergeben eine `Duration`, eine `ShowTime` und eine `Duration` mit `+` oder `-` eine `ShowTime`, zwei `Duration` eine `Duration`, und `-` mit einer `Duration` negiert sie.
- N63: `<` und `=` vergleichen zwei `ShowTime` oder zwei `Duration`.
- N64: Verlässt eine Rechnung mit Zeiten den Bereich ihres Typs, läuft sie um wie eine Grundrechenart mit `Int` ([[NUM-03]]).
- N65: Verlässt eine Rechnung mit Zeiten den Bereich ihres Typs, ergibt das eine Warnung zur Laufzeit.
- N66 (Karte 1 A): `(seconds x)` einer Zahl ist die `Duration` von x Sekunden. Unter B ebenso; unter C heißt der Name `duration`.
- N67 (Karte 1 A): `(seconds t)` einer `Duration` oder `ShowTime` ist die Zahl ihrer Sekunden als `Float`, aus dem genauen Bruch einmal gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle. Unter B heißt der Name `in-seconds`; unter C ebenso `seconds`.
- N68: Wird eine `Float` zur `Duration`, ist das Ergebnis die nächste ganze Zahl von Einheiten, bei Gleichstand die gerade.
- N69: `(cycle t d)` ist der Anteil, den `t` seit dem letzten ganzzahligen Vielfachen von `d` erreicht hat, als `Float` von 0 bis unter 1, aus dem genauen Bruch einmal gerundet.
- N70: Ist `d` nicht größer als null, ist `(cycle t d)` 0.0.
- N71: Ist `d` nicht größer als null, ergibt `(cycle t d)` eine Warnung zur Laufzeit.

Unter Karte 1 D fallen N58 bis N71 weg, und `now` und `tick-dt` sind `Float` in Sekunden.

**Typen mit Werten von außen** (P17)

- N72: `StrokeId` ist ein Typ der Bibliothek mit `=`, ohne Literal, als Schlüssel brauchbar wie `Id`.
