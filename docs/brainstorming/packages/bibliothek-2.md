# Bibliothek Teil 2, Rechnen und Farbe: Fragen zum Entscheiden

Paket Bibliothek Teil 2, Rechnen und Farbe, [Issue #344](https://github.com/fugator/fugator/issues/344). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei c2fef68; die Halte im Korpus noch einmal an a08912d, mit demselben Ergebnis. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Teil 1 der Bibliothek ([[ADR-0088]]) hat die Grundrechenarten, Vektoren, Farben, `Option`, Listen und die Zeit gebracht und einen Teil 2 versprochen (`packages/bibliothek-1.md`, „Die Grenze zwischen Teil 1 und Teil 2“ und „Nicht in diesem Paket“). Dieser zweite Teil ist zu groß für ein Paket; ich habe ihn in drei geteilt, und dies ist das erste:

1. **Rechnen und Farbe** (dieses Paket): `pi`, `tau`, die Winkelfunktionen, `exp`, `log`, `pow`, `smoothstep`, `step`, `unit-circle`, `angle-of`, `rotate`, `limit-length`, `not=`, das Rauschen `noise2`, `noise3`, `fbm` und die Farboperatoren `fade`, `shift-hue`, `luma`, `gradient-map`, `paper-grain`.
2. **Text und Daten**: `str`, `format`, `upper`, `trim`, `graphemes`, `join`, Maps mit `get`, `entries`, `keys`, Paare, `sort-by`, `group-by`, `at` mit seiner Randregel, `set-at`, `count`, `is-none`, `derive` mit `Lerp`, `Hash`, `Ord`.
3. **Operatoren mit Zustand**: `smooth`, `rising`, `falling`, `first?`, `age`, `changed?`, `became?`, `time-true`, `added`, `removed`, `history` und mit ihnen alles von `kern.md` 4.4 Nr. 6 (abgesprochen mit dem Paket „Kern-Rest“, Pull Request 343).

So geschnitten hat es der Koordinator, nicht du; der Schnitt betrifft nur, wie die Vorbereitung aufgeteilt ist, und lässt sich anders machen. Dieses Paket kommt zuerst, weil SZ-16 es braucht: [[ADR-0094]] unter „Folgen“: „SZ-16 erreicht J2, wenn Bibliothek Teil 2 `paper-grain`, `smoothstep`, `noise2`, `shift-hue`, `fade` und `pen-overlay` bringt“. Fünf dieser sechs Namen bringt es; `pen-overlay` liest ein Gerät und gehört nach dem Dokument von ADR-0094 selbst zum Paket Geräte und Ausgänge (W3).

**Stand.** `python model/spec.py run` über die 30 Dateien in `korpus/neu/` (an `main` c2fef68, 28 Sekunden; an a08912d dieselben Halte): 25-mal hält das Modell am Kasten `library` an einem Namen dieses Pakets an, in 16 Dateien. Unter den Empfehlungen kommt es an 8 dieser Stellen vorbei (die Rechnung ist bestimmt), an 14 hält es an [[NR-77]] an, weil der Wert dort an den Bits von `sin`, `exp` oder `pow` hängt, und an 3 Stellen schreibt ein Programm etwas, das die Empfehlung zum Fehler macht (siehe „Der Korpus unter den Empfehlungen“).

**Der Maßstab.** SZ-16 (Malen mit dem Tablett) hält heute an 13 Stellen an. Eine davon ist `paper-grain` in Zeile 63; der Prüfer meldet nur die äußerste Form, dahinter stehen `smoothstep` (Zeile 58), `noise2` (59), `shift-hue` und `fade` (61, 62). Unter den Empfehlungen hält das Modell an keinem dieser fünf Namen mehr an, und was sie rechnen, ist ohne [[NR-77]] bestimmt: Keiner von ihnen braucht `sin` oder `exp`, wenn `shift-hue` nach Karte 3 A rechnet. Laufen sieht man die Zeilen im Modell erst, wenn Striche ankommen: `strokes` beginnt als leere Liste, und das Gerät `huion` und der Typ `PenEvent` fehlen noch. Es bleiben 12 Halte, keiner davon in diesem Paket: `Venue`, die Angaben des Geräts `huion`, die beiden `output`, `pen-overlay` (W3), `Presets`, `Cues`, `Bindings`, die Typen `PenSample` und `PenEvent`, der Fall `Committed` und die Rate von `[0 1]` in Zeile 27.

**So liest du es.** Sechs Punkte bekommen eine Karte, weil ein Programm aus `korpus/neu/` unter der einen Antwort einen Fehler bekommt und unter der anderen nicht, oder anders aussieht (ADR-0079 Satz 1): in welcher Einheit Winkel stehen (Karte 1), was `noise2` gibt (Karte 2), wie `shift-hue` den Farbton dreht (Karte 3), wie `gradient-map` seine Farben bekommt (Karte 4), ob `pow` einen `Int` als Exponenten nimmt (Karte 5) und, wenn Karte 4 B gilt, welche Farben die Verläufe haben und in welche Richtung sie laufen (Karte 6). Die Wurzeln und Konflikte W1 bis W4 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P1 bis P19 und die Folgerungen Z1 bis Z8 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln mit ihren Sätzen (ADR-0047 Satz 4). Bei zwei kleinen Fragen zweifle ich, ob man ihre Antwort spürt (P12, P16); sie sagen es, und du kannst für sie eine Karte verlangen (ADR-0079 Satz 5). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N52; die Beispiele stehen bei den Punkten. Ich habe die Werte von Hand aus den Sätzen gerechnet und Zahlen in binary32 mit einem kleinen Rechner nachgeprüft (unter „Belege“); Code trägt keine Datei. Ein Vektor steht als `(1.5, 2.0)`, eine Farbe als `(r, g, b, a)` mit den gespeicherten, also vormultiplizierten Werten ([[LIB-42]]); wo es ums Aussehen geht, steht dabei, wie ein Bildschirm in sRGB sie zeigt, in Werten von 0 bis 255.

**Was an NR-77 hängt.** Welche Bits `sin`, `exp`, `pow` und die anderen Funktionen auf der CPU geben, ist die offene Frage [[NR-77]]; sie wartet auf Messungen nach Neujahr. Dieses Paket beantwortet sie nicht und braucht sie nicht für seine Sätze: Die Sätze sagen, welche Funktion es ist, was sie nimmt und gibt, in welcher Einheit und wo ihr Bereich endet. Das Modell prüft die Typen und hält am Wert an, wie heute schon [[CAM-06]] an `tan` (W1). Wo eine Tabelle einen Wert einer solchen Funktion zeigt, ist es der korrekt gerundete, also der unter Antwort 1 von [[NR-77]]; das steht jeweils dabei. Alles andere in diesem Paket, darunter das Rauschen und alle Farboperatoren, ist eine Rechnung aus Grundrechenarten und `hash` und ohne [[NR-77]] bestimmt.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Jeder Satz dieses Pakets, der nicht an [[NR-77]] hängt, sagt deshalb, in welcher Reihenfolge gerundet wird. Keiner der Operatoren hat Zustand oder eine Wirkung; N2 macht sie umgebungsfrei, N52 lässt sie sich als deterministisch ausweisen, und die Gesetze [[ZS-20]] bis [[ZS-24]] gelten für sie wie für `+`. Damit fallen sie unter [[ZS-30]] (Gehalten gleich), das nur nativen Code ausnimmt, „der sich nicht als deterministisch ausweist“, und [[AN-01]] verlangt, dass sie halten, was N2, N5 und N52 von ihnen angeben. Das Rauschen ist ein Wert nur seiner Argumente, wie `hash` ([[RAND-05]]): dasselbe `p` gibt in jedem Tick und an jeder Stelle dasselbe. [[ZS-19]] berührt das Paket nicht. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Die Grenze

Was Teil 1 an Teil 2 gegeben hat, und wohin es nun geht (`packages/bibliothek-1.md`, „Nicht in diesem Paket“):

| Was Teil 1 an Teil 2 gab | Wohin | Warum |
| --- | --- | --- |
| `sin`, `cos`, `tan`, `exp`, `log`, `pow`, `atan2` und die anderen transzendenten Funktionen; `smoothstep`, `step`, `unit-circle`, `rotate` | hierher | Rechnen; was an [[NR-77]] hängt, sagt W1. |
| `rotate-uv` | Paket Zeichnen oder Effekte | Es dreht eine Lage in einem Raster, dessen `p.uv` in beiden Achsen von 0 bis 1 läuft ([[RASTER-11]]); auf einem Bild 16:9 verzerrt es, wenn es das Verhältnis der Seiten nicht kennt. Das ist eine Frage des Rasters. `scale-uv` mit ihm. |
| Rauschen: `noise2`, `fbm`, `curl` | `noise2`, `noise3`, `fbm` hierher; `curl` nicht | `curl` schreibt kein Programm in `korpus/neu/`. `random`, `hash` und `new-id` hat [[ADR-0092]] schon gebracht. |
| Farben umwandeln: `shift-hue`, `fade`, `luma`, `gradient-map`, `hsv` | hierher, ohne `hsv` | `hsv` schreibt kein Programm in `korpus/neu/`. |
| Formen mit Ersatzwert für NaN, `:nan-guard` | später, eigenes Paket | `kern.md` 10.3 nennt sie mit Division und `sqrt` zusammen; sie sind eine Frage für sich, und `finite` gibt es schon ([[RASTER-37]]). |
| `not=` | hierher | klein, und es gehört zum Rechnen |
| `Vec4`, Schreibweisen wie `.xy` | später | Kein Programm in `korpus/neu/` schreibt sie. |
| die Namen der Operatoren, die umlaufen sollen | später | ADR-0017 lässt sie der Bibliothek; kein Programm schreibt einen. |
| `:max-dt` mit einem anderen Wert als 100 ms | Paket 3 | Es gehört zur Zeit eines Ticks, wie `smooth`. |
| Text, Maps, Paare, `sort-by`, `group-by`, `get`, `at`, `set-at`, `is-none`, `derive` mit `Lerp` | Paket 2 „Text und Daten“ | |
| Operatoren mit Zustand: `smooth`, `rising`, `falling`, `first?`, `age`, `changed?`, `history` | Paket 3 „Operatoren mit Zustand“ | |

Dazu kommt aus `korpus/neu/`, was dort neben diesen Namen steht: `angle-of` und `limit-length` (26-schwarm), `noise3` (für `fbm` über `Vec3`, SZ-05), `paper-grain` (SZ-16, 15). Nicht hierher gehört `pen-overlay` (W3), ebenso wenig `wrap01` aus 26-schwarm: Es ist `(fract v)` je Komponente, das [[LIB-23]] und [[LIB-33]] schon geben; ein zweiter Name dafür hängt daran, wie die Welt der Kamera ohne Angabe umbricht, und die hat ihre Mitte bei (0, 0) ([[ADR-0094]] Z5), nicht bei (0.5, 0.5).

Mit den Threads der anderen Pakete ist abgesprochen: Das Paket „Gemälde und Animation“ (noch ohne Pull Request; seine Entscheidung soll ADR-0105 werden, seine Kapitel 79-poses und 81-animation) nimmt `sin` und `cos` aus diesem Paket für seine Drehungen; deshalb heißt das Kapitel hier 78-math, denn das Modell lädt die Kapitel nach ihrem Namen. Das Paket „Kern-Rest“ (Pull Request 343) gibt `kern.md` 4.4 Nr. 6 ganz an Paket 3. Das Paket „Zeichnen und Raster“ (Pull Request 337) bringt keinen dieser Namen.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt nur, wenn seine Antwort beim Schreiben oder auf der Bühne zu spüren ist (ADR-0079 Satz 1): an einem Programm aus `korpus/neu/` oder eines Szenarios. Der alte Korpus ist Archiv (`plan-durchsicht-2026-12-15.md` 1.4); was er unter einer Antwort bekommt, macht keine Karte. Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist. Karte 1 kommt zuerst, weil Karte 3 in ihrer Einheit rechnet; Karte 6 kommt nur, wenn Karte 4 mit B beantwortet ist.

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | In welcher Einheit stehen Winkel? | SZ-12 dreht die Schildkröte um `dreh` = 0.42 (Zeilen 39, 40, 50); 26-schwarm `(unit-circle (random i))` (Zeile 23); SZ-16 `(shift-hue (control hue))` mit `:range [0 1]` (Zeilen 28, 61) | A: alle Stellen wie gedacht. B (Bogenmaß überall): 26 und SZ-03 streuen nur in einen Fächer von 57°, SZ-16 dreht den Farbton höchstens um 57°. C (Umdrehungen überall): SZ-12 knickt um 151°, 18-klang filtert bei 7,5 kHz statt 1,2 kHz. D (Grad): SZ-12 wächst fast gerade, 18-klang filtert bei 21 Hz | [[CAM-04]] (`:fov` in Grad); [[TIME-12]] (`cycle` von 0 bis unter 1) |
| 2 | Was gibt `noise2`? | SZ-16 Zeile 59: `:offset (fn [s p u] (* 0.02 (control wobble) (noise2 (+ (* p 4.0) t))))`; 24-delegates Zeile 52 `(noise2 :scale (+ 2.0 x) :seed y)` | A: Der Strich zittert nach beiden Seiten, im Mittel auf seiner Linie; 24 bekommt `E-AUFRUF-01` an `noise2`. B: Der Strich rückt im Mittel um 0.008 zur Seite; 24 ebenso. C: SZ-16 bekommt `E-AUFRUF-01` in Zeile 59; 24 hat an `noise2` keinen Fehler, gibt aber `gradient-map` ein Raster, was [[RASTER-31]] mit einem Keyword nicht liftet. Unter jeder Antwort ist `(+ 2.0 x)` in 24 `E-TYP-09`, weil `x` ein `Int` ist | [[DRAW-59]] (`:offset` gibt eine `Float`); [[DEFOP-34]]; [[RAND-06]]; [[NUM-05]] |
| 3 | Wie dreht `shift-hue` den Farbton? | SZ-16 Zeile 61 mit dem Preset `storm` (`hue 0.1`, Zeile 70), die Malerin wählt die Farbe (`:owner :painter`, Zeile 30) | A: Rot wird linear (1, 0.6, 0) und erscheint goldgelb, (255, 203, 0); ohne [[NR-77]] bestimmt. B: erscheint als (240, 170, 0), ein Kanal unter null; hängt an [[NR-77]]. C: erscheint orange, (233, 81, 0), ein Kanal unter null; hängt an [[NR-77]]. D (HSV auf dem, was der Bildschirm zeigt): erscheint orange, (255, 153, 0), wie in einer Bildbearbeitung; hängt an [[NR-77]]. Weiß bleibt unter allen Weiß | [[RASTER-53]]; [[LIB-42]] |
| 4 | Wie bekommt `gradient-map` seine Farben? | SZ-03-partikel-modul Zeile 54 `(gradient-map (/ t.alter t.leben) :fire)`, SZ-09 Zeile 39 `:korall`, 24-delegates Zeile 52 `:sunset`; im alten Korpus siebenmal so | A (Farben als Argumente): alle drei bekommen `E-AUFRUF-01`, weil eine Farbe fehlt, und schreiben die Farben aus. B (benannte Verläufe, Empfehlung): SZ-03 und 24 wie geschrieben, SZ-09 schreibt `:coral`. C (eine Liste): alle drei `E-TYP-07`; in einem GPU-Körper hält eine Liste im Text an [[NR-54]] an | `kern.md` K1 Regel 2 und 3; die Vorgabe an NM unter K1; [[GPU-42]]; [[COLL-61]] |
| 5 | Nimmt `pow` einen `Int` als Exponenten? | SZ-12 Zeile 50 `(* 0.16 (pow 0.45 n))` mit `n` aus `(min 4 (floor-int …))` | A: SZ-12 bekommt `E-TYP-09` und schreibt `(pow 0.45 (float n))`. B: SZ-12 wie geschrieben, und `(pow 0.45 n)` ist ohne [[NR-77]] bestimmt | [[NUM-05]]; `kern.md` K1 Regel 4 |
| 6 (nur nach 4 B) | Welche Farben haben die Verläufe, und in welche Richtung laufen sie? | SZ-03 Zeile 54 färbt jedes Teilchen mit seinem Alter, von 0 bei der Geburt bis 1 beim Tod; SZ-09 Zeile 39 `:coral`; 24 Zeile 52 `:sunset` | A (die Farben aus P15, alle von dunkel nach hell, Empfehlung): in SZ-03 sind neue Teilchen schwarz und sterbende weiß, bis es `(- 1.0 …)` schreibt. B (`:fire` von hell nach dunkel): SZ-03 glüht weiß auf und erkaltet, wie es steht. C: Farben, die du nennst | [[RASTER-53]] (linear); [[LIB-40]] |

Ohne Karte bleiben die Wurzeln und Konflikte (eigener Abschnitt), die kleinen Fragen und die Folgerungen. Bei jedem dieser Punkte spürt man die Antwort beim Schreiben und auf der Bühne nicht (ADR-0079 Satz 1): Kein Programm aus `korpus/neu/` oder eines Szenarios bekommt unter einer anderen Antwort, die entschiedener Text zulässt, einen anderen Fehler, und was es zeigt, sieht oder hört man nicht anders, oder es unterscheidet sich nur im letzten Bit einer Zahl (Satz 2). Wo ein Punkt knapp daran vorbeigeht, sagt er es (P9, P10, P13, P14). Wo ich zweifle, sagt er auch das, und du kannst für ihn eine Karte verlangen (P12, P16; ADR-0079 „Folgen“ und Satz 5).

| Punkt | Empfehlung, kurz | warum ohne Karte |
| --- | --- | --- |
| W1 | Die Sätze sagen Funktion, Typen, Einheit und Bereich; welches Bit herauskommt, bleibt bei [[NR-77]], und dort hält das Modell an | Wurzel. Sie entscheidet nichts, was ein Programm sieht: Jede Antwort auf [[NR-77]] gibt dieselbe Funktion, nur anders gerundet. |
| W2 | `fbm` und `limit-length` gehen über `Vec2` und `Vec3` durch die Tabelle der Bibliothek, wie `length` | Konflikt mit `kern.md` K1 Regel 4, den [[ADR-0088]] W2 schon so gelöst hat. |
| W3 | `pen-overlay` gehört zum Paket Geräte und Ausgänge | Konflikt mit [[ADR-0094]] unter „Folgen“. Kein Programm wird anders, nur ein anderes Paket bringt den Namen. |
| W4 | `gradient-map` nimmt den Namen seines Verlaufs nur, wenn der Prüfer ihn kennt | Konflikt: verengt `kern.md` K1 Regel 2, und `:blend` an `draw` nimmt heute auch ein Keyword, das erst im Lauf feststeht. Kein Programm in `korpus/neu/` rechnet den Namen. |
| P1 bis P19 | siehe „Kleine Fragen“ | Für jede steht dort, welches Programm sie berührt und warum keines anders wird. |
| Z1 bis Z8 | siehe „Folgerungen“ | Sie folgen aus entschiedenem Text oder aus den Empfehlungen. |

## Was schon gilt

Wörtlich, mit Ort. Darauf stehen die Empfehlungen.

- Parameter (`kern.md` K1, entschieden am 01.12.2026). Regel 2: „Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge. Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`).“ Regel 3: „Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.“ Regel 4: „Ergänzung: Es gibt keine Überladung nach der Anzahl der Argumente. Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces. (Ohne diese Regel wäre Regel 2 nicht eindeutig.)“ Regel 5: „`|>` setzt in den ersten positionellen Parameter ein.“ Regel 6: „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert“. Darunter: „Vorgabe an NM: Ein Parameter, der ein Keyword erwartet, nennt die erlaubte Menge, damit ein vergessenes Argument auffällt.“
- Gleiche Namen (`kern.md` 10.4, „Für das Nachziehen des Korpus“): „Gleiche Namen mit zwei Bedeutungen: `fade` (Farbe in `15`, Schritt in `21`), `step`, `bloom` (Bibliothek in `02`, eigener Operator in `27`): NH, NI, NM.“ und „`(gradient-map :fire x)` in `02` und `20b` gegen `(gradient-map x :ocean)` in `23`, `24` und in den Ketten von `06`, `09`, `27`: zwei Reihenfolgen (K1 Regel 5).“
- Zahlen ([[ADR-0017]]). [[NUM-05]]: „Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.“ [[NUM-08]]: „Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.“ [[NUM-11]]: „Auf der CPU rechnen die Grundrechenarten mit `Float` nach IEEE 754 in binary32, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.“ [[NUM-17]]: „`=` mit zwei `Float` ist wahr, wenn beide nach IEEE 754 gleich sind, und sonst falsch.“, und in seiner Erläuterung: „Nach IEEE 754 sind −0.0 und 0.0 gleich, obwohl ihre Bits verschieden sind“. Aus dem Text von ADR-0017, zitiert aus `ne-abschluss.md` 6.5: „Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754. Nichts scheitert an ihnen.“
- Typen und Sammlungen. [[TYPE-02]]: „Ein Name hat einen Typ für alle seine Gebräuche, und sein Ausdruck und jeder Gebrauch legen ihn zusammen fest (Hindley-Milner, `let` monomorph).“ Seine Erläuterung: „Einen Wert zu benennen ändert seinen Typ nicht: `(let [r 1] (rgb r 0 0))` ist dasselbe Programm wie `(rgb 1 0 0)`, und `r` wird 1.0“. [[COLL-03]]: „Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt `E-TYP-06` mit dem Vorschlag `for-each`: `(sin (list 0.0 1.0))`.“ [[COLL-61]]: „Ein Element, wo eine Sammlung erwartet wird, ist `E-TYP-07`.“
- Scheitern (`ne-abschluss.md` 3, NE3 Nr. 1, entschieden): „Operatoren, die scheitern können, tragen ein Ausrufezeichen (`at!`, `last!` im Korpus); native Operatoren können scheitern, wenn sie es nicht ausschließen.“
- Teil 1 der Bibliothek ([[ADR-0088]]). [[LIB-03]]: „`+`, `*`, `/`, `and` und `or` nehmen zwei oder mehr Argumente.“ [[LIB-31]]: „`vec2`, `vec3`, `ivec2` und `ivec3` nehmen Zahlen und Vektoren ihrer Art, deren Komponenten zusammen so viele sind, wie ihr Typ hat, oder eine einzige Zahl für jede Komponente.“ [[LIB-14]]: „`(min a b)` ist `b`, wenn `(< b a)` gilt oder `a` NaN ist, und sonst `a`.“ [[LIB-15]] ebenso für `max`. [[LIB-16]]: „`(clamp x lo hi)` ist `(min (max x lo) hi)`.“ [[LIB-20]]: „`(sqrt x)` ist die Quadratwurzel der `Float` `x` nach IEEE 754 in binary32, korrekt gerundet.“ [[LIB-21]]: „`floor`, `ceil` und `round` geben zu einer `Float` die größte ganze Zahl nicht über ihr, die kleinste nicht unter ihr und die nächste, als `Float`.“ [[LIB-23]]: „`(fract x)` ist `x` minus die größte ganze Zahl nicht über `x`, gerechnet wie `-` mit zwei `Float` ([[NUM-11]]).“ [[LIB-33]]: „`+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `floor`, `ceil`, `round`, `fract` und `sqrt` rechnen über Vektoren je Komponente, und eine Zahl neben einem Vektor rechnen sie mit jeder Komponente, auf welcher Seite sie auch steht.“ [[LIB-37]]: „`(length v)` ist `(sqrt (dot v v))`.“ [[LIB-39]]: „`(normalize v)` teilt jede Komponente von `v` durch `(length v)`.“ [[LIB-40]]: „Die Bibliothek hat Instanzen von `Lerp` für `Vec2`, `Vec3` und `Color`, die je Komponente rechnen wie die für `Float`.“ [[LIB-42]]: „Die Felder `r`, `g`, `b` und `a` einer Farbe sind ihre gespeicherten, vormultiplizierten Kanäle.“ [[LIB-43]]: „Mit `Color` rechnen die Operatoren aus N33 und `=` wie mit einem Vektor aus ihren vier Kanälen.“ Die Karte 6 dazu, A, am 17.12.2026: „(* 0.5 rot) wird halb durchsichtig. In 24-delegates verblasst die Spur, und das Rauschen darunter scheint nach etwa einer Sekunde durch.“
- `Lerp` ([[FADE-18]]): „`(lerp a b w)` auf `Float` ist `(1 − w) · a + w · b`, gerechnet als `(+ (* (- 1.0 w) a) (* w b))`.“
- Farbe ([[RASTER-53]]): „`Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.“
- Zeit ([[TIME-12]]): „`(cycle t d)` ist der Anteil, den `t` seit dem letzten ganzzahligen Vielfachen von `d` erreicht hat, als `Float` von 0 bis unter 1, aus dem genauen Bruch einmal gerundet.“ Kamera ([[CAM-04]]): „`(camera :eye e :target t :up u :fov w)` ist die Kamera am Ort `e`, die auf `t` blickt, mit `u` als Richtung nach oben und dem Öffnungswinkel `w` in der Höhe, in Grad.“
- Zufall ([[ADR-0092]]). [[RAND-05]]: „`(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; Argumente sind Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime` und `Duration`.“ [[RAND-06]]: „`hash` mischt die Argumente als Wörter zu 32 Bit nacheinander ein, h ← pcg(h xor w) von h = 0 an, nach P12.“ (eine `Float` ist dort ihre 32 Bit, −0.0 wie 0.0). [[RAND-07]]: „`random` und `new-id` lesen Tick und Kontext; `hash`, `hash-float`, `id-of` und `event-id` sind umgebungsfrei; `random`, `random2`, `random3`, `hash` und `hash-float` gehen auch in einem GPU-Körper.“
- Raster ([[ADR-0058]], [[ADR-0080]]). [[RASTER-11]]: „`p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, auf die nächste Zahl in binary32 gerundet.“ [[RASTER-31]]: „Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), ohne Raster-Parameter und ohne Delegates.“ [[RASTER-37]]: „Für eine Wahl je Texel einer Textur gibt es `select` und `(finite x ersatz)`.“
- GPU ([[ADR-0058]]). [[GPU-05]]: „GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`.“ [[GPU-42]]: „In einem GPU-Körper ist eine Liste, deren Länge der Text nicht zeigt, nur über `(bounded liste n)` lesbar.“ [[GPU-43]]: „In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht: eine Zahl im Text als Schrittzahl oder als `:max`, bei einer `Seq` eine Quelle mit einer solchen Zahl; sonst ist es `E-SCHLEIFE-02`.“ [[GPU-29]]: „Im GPU-Körper etwas anzulegen oder zu speichern, etwa eine `Seq` in ein Feld, ist ein Fehler.“, mit dem Code `E-GPU-04`. [[GPU-10]]: „Was auf der GPU nicht geht, ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung.“
- Zeichnen ([[ADR-0094]]). [[DRAW-59]]: „`:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.“ [[DRAW-61]]: „`:offset` gibt `d`, und jeder Punkt der zerlegten Kurve rückt um `d` entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge, und ohne `:offset` ist `d` 0.“ Unter „Folgen“: „SZ-16 erreicht J2, wenn Bibliothek Teil 2 `paper-grain`, `smoothstep`, `noise2`, `shift-hue`, `fade` und `pen-overlay` bringt; J1 braucht weiter `PenSample` als Typ, den das Modell kennt, und die Zustellung über Ports, deren Typ ein Enum oder ein Record ist ([[PORT-17]]); J3 braucht Geräte und die Show-Engine.“ und „Was der Stift liefert, mit Lagen in der Welt der Kamera ohne Angabe (Z5) und was `:fit (FitCurve …)` heißt, sagt das Paket Geräte und Ausgänge; es kann `fit-curve` nennen.“
- Aufrufe ([[DEFOP-34]]): „Passen die Argumente eines Aufrufs nicht zu den Parametern und nennt keine Regel einen anderen Code dafür, ist es `E-AUFRUF-01`: ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal oder ohne Wert, oder ein benannter Parameter ohne Vorgabe fehlt.“
- Klein ([[ADR-0085]]). [[INCR-07]] nennt als „nicht klein“: „was über eine Sammlung, einen Block oder ein Raster rechnet, was rekursiv ist, was einen String baut, was nativer Code liefert“. [[INCR-15]]: „Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.“
- Zusagen. [[ZS-30]], letzter Satz: „Ausgenommen sind Defekte und nativer Code, der sich nicht als deterministisch ausweist.“ [[AN-01]]: „Nativer Code hält, was er angibt (rein, deterministisch, Snapshot, klein)“.
- Die offene Frage [[NR-77]]: „Für `sin`, `exp`, `pow` und die anderen Funktionen der Bibliothek mit `Float` sagt kein entschiedener Text, welches Bit herauskommt.“

## Die Fragen mit Karte

### Karte 1: In welcher Einheit stehen Winkel?

**Worum es geht.** Ein Winkel ist eine Zahl, aber welche: Bogenmaß (ein Kreis ist 2π, etwa 6.28), Umdrehungen (ein Kreis ist 1) oder Grad (ein Kreis ist 360)? WGSL, GLSL und fast jede Bibliothek rechnen `sin` im Bogenmaß. Die Szenarien schreiben beides. Wo eine Zahl aus `random` oder einem `Control` mit `:range [0 1]` ein Winkel wird, meinen sie den ganzen Kreis, also Umdrehungen: `(unit-circle (random i))` in 26-schwarm, `(unit-circle r.x)` mit einer Zufallszahl `r.x` in SZ-03, `(shift-hue (control hue))` in SZ-16. Wo sie mit `sin`, `cos`, `tan` rechnen, meinen sie Bogenmaß: SZ-12 dreht die Schildkröte bei jedem `(Links)` und `(Rechts)` um 0.42 (das sind 24°, ein Pflanzenwinkel), 31-daten fächert die Äste um ±0.5 auf, 18-klang rechnet `(tan (* pi (/ fc tick-rate)))`, die Vorverzerrung eines Filters, die nur im Bogenmaß stimmt. Die Kamera hat ihren Öffnungswinkel in Grad ([[CAM-04]]), wie man ihn an einem Objektiv abliest.

**Das Programm von der Bühne.** SZ-12, Garten aus reinen Funktionen, Zeilen 33 bis 40 und 50:

```fuga
(defop gehe [(g Gang) (z Zeichen) (laenge Float) (dreh Float)] -> Gang :pure
  (let [k g.k]
    (match z
      ((Vor)    (let [b (+ k.pos (* laenge (vec2 (sin k.winkel) (- 0.0 (cos k.winkel)))))] …))
      ((Links)  (with g :k (with k :winkel (- k.winkel dreh))))
      ((Rechts) (with g :k (with k :winkel (+ k.winkel dreh)))) …)))
…
        ende  (fold start wort (fn [g z] (gehe g z (* 0.16 (pow 0.45 n)) 0.42)))
```

und 26-schwarm, Zeile 23, die Richtung jedes neuen Vogels: `:vel (* 0.1 (unit-circle (random i)))`, und SZ-16, Zeilen 28 und 61: `(Control hue :default 0.0 :range [0 1])`, `(shift-hue (control hue))`.

**Die Antworten.**

- **A: Bogenmaß für die Winkelfunktionen, Umdrehungen für `unit-circle` und `shift-hue` (Empfehlung).** `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `rotate` und `angle-of` rechnen im Bogenmaß; `unit-circle` und `shift-hue` nehmen einen Anteil einer Umdrehung, wie `cycle` ihn gibt ([[TIME-12]]). Jede Stelle in `korpus/neu/` tut, was sie meint. Dafür gibt es in einer Bibliothek zwei Einheiten: `(rotate v 0.25)` dreht um 14°, `(unit-circle 0.25)` zeigt nach oben. Wer mit `cycle` dreht, schreibt `(rotate v (* tau (cycle now (seconds 4.0))))`.
- **B: Bogenmaß überall.** Wie A, aber `unit-circle` und `shift-hue` nehmen den Winkel im Bogenmaß. 26-schwarm und SZ-03 streuen ihre Teilchen nur in den Fächer von 0 bis 1 (0° bis 57°), alle fliegen nach rechts oben; SZ-16 dreht den Farbton mit dem ganzen Regler höchstens um 57°, Rot wird höchstens Gelborange. Kein Fehler; die Programme schreiben `(unit-circle (* tau (random i)))` und `(shift-hue (* tau (control hue)))`.
- **C: Umdrehungen überall.** `(sin x)` ist der Sinus von 2πx. 26, SZ-03 und SZ-16 wie gedacht; SZ-12 knickt bei jedem `(Links)` und `(Rechts)` um 151°, die Pflanze faltet sich zu Knoten; 31-daten fächert die Äste um ±180°, sie zeigen zurück; 18-klang filtert bei rund 7,5 kHz statt bei 1,2 kHz, der Vorgabe von `cutoff` (Zeile 12); SZ-04 (mit `rotate-uv`, wenn es kommt) dreht mit der Vorgabe 0.01 je Tick 216° je Sekunde statt 34°.
- **D: Grad, wie `:fov`.** SZ-12 knickt um 0.42°, die Pflanze wächst fast gerade; 31-daten fächert um ±0.5°; 18-klang filtert bei rund 21 Hz; 26 und SZ-03 streuen in einen Fächer von 1°; SZ-16 dreht den Farbton um höchstens 1°.

**Beispiele unter jeder Antwort.** Werte von `sin` und `cos` korrekt gerundet (unter [[NR-77]] Antwort 1); Winkel in Klammern zum Lesen.

| Programm | A (Empfehlung) | B | C | D |
| --- | --- | --- | --- | --- |
| `(sin 0.42)` | 0.40776044 (24°) | 0.40776044 | sin(151.2°) ≈ 0.4818 | sin(0.42°) ≈ 0.00733 |
| Richtung in SZ-12 nach einem `(Rechts)`: `(vec2 (sin w) (- 0.0 (cos w)))`, w = 0.42 | (0.408, −0.913), 24° neben der Senkrechten | ebenso | (0.482, 0.876), fast zurück | (0.007, −1.000), fast geradeaus |
| `(unit-circle 0.25)` | (−0.000000043711388, 1.0), nach oben | (0.969, 0.247), 14° | ebenso wie A | (1.000, 0.004), 0.25° |
| `(unit-circle (random i))` in 26 | jede Richtung | 0° bis 57° | jede Richtung | 0° bis 1° |
| `(shift-hue (rgb 1 0 0) 1.0)` | (1, 0, 0, 1): eine Umdrehung, wieder Rot | um 57°: (1, 0.955, 0, 1) | (1, 0, 0, 1) | um 1° |
| `(tan (* pi (/ 1200.0 48000.0)))` in 18-klang, `cutoff` 1200 | 0.078701712 (Filter bei 1,2 kHz) | 0.078701712 | 0.53786683 (7,5 kHz) | 0.0013707792 (21 Hz) |

**Warum A.** Jede Stelle in `korpus/neu/` rechnet unter A, was ihr Text meint, und unter jeder anderen Antwort sieht oder hört man an mindestens einem Programm den Fehler. Das Bogenmaß bei den Winkelfunktionen ist, was GPU und Lehrbuch sagen; die Umdrehung bei `unit-circle` und `shift-hue` passt zu `cycle` und zu Reglern von 0 bis 1. `unit-circle` rechnet mit dem Winkel `(* tau u)` (N15), wie es eine GPU täte und wie jede Antwort auf [[NR-77]] es kann; `(unit-circle 0.25)` ist darum nicht genau (0, 1), sondern (−0.000000043711388, 1.0), wie `(rotate (vec2 1.0 0.0) (/ pi 2.0))`, weil `tau` nicht genau 2π ist. Gegen A spricht, dass zwei Einheiten nebeneinander stehen; die Namen helfen: Wer einen Kreis meint (`unit-circle`, `shift-hue`), schreibt einen Anteil.

**Sätze:** N8, N9, N10, N15, N18, N36 und N39 nennen die Einheit. Unter B rechnet N15 mit dem Winkel `u` selbst, N36 sagt „um den Winkel k im Bogenmaß“, und N39 lautet H + 6·`(fract (/ k tau))`. Unter C rechnen N8 und N18 mit dem Winkel `(* tau x)` im Bogenmaß, und N9, N10, N17 und N48 geben ihren Winkel geteilt durch `tau`; unter D ebenso mit `(* (/ pi 180.0) x)` und mal `(/ 180.0 pi)`, und N39 lautet H + 6·`(fract (/ k 360.0))`. Unter B, C und D rechnet N15 mit `u` in deren Einheit. Jede dieser Rechnungen ist einzeln gerundet.

### Karte 2: Was gibt `noise2`?

**Worum es geht.** Rauschen ist eine glatte Zufallsfunktion des Orts: Nahe Punkte haben nahe Werte, ferne unabhängige. SZ-16 lässt damit einen Strich zittern, 24-delegates füllt damit Kacheln. Die beiden schreiben `noise2` verschieden: SZ-16 als Funktion eines Orts, `(noise2 (+ (* p 4.0) t))`, 24 als Raster ohne Ort, `(noise2 :scale (+ 2.0 x) :seed y)`. Und es gibt zwei übliche Arten: Gradientenrauschen (wie Perlin), um 0 herum von −1 bis 1, und Wertrauschen, von 0 bis 1.

**Das Programm von der Bühne.** SZ-16, Zeilen 54 bis 63:

```fuga
(let [strokes (port world strokes)
      t       (seconds now)
      canvas  (|> strokes
                  (draw-strokes
                    :grow   (fn [s]     (smoothstep 0 0.4 (- t (seconds s.born))))
                    :offset (fn [s p u] (* 0.02 (control wobble) (noise2 (+ (* p 4.0) t))))
                    :color  (fn [s]     (|> s.color
                                            (shift-hue (control hue))
                                            (fade (- 1 (control dissolve))))))
                  (paper-grain 0.15))] …)
```

`:offset` gibt eine `Float`, um die jeder Punkt des Strichs entlang der Normalen rückt ([[DRAW-59]], [[DRAW-61]]). Mit dem Preset `storm` ist `wobble` 0.8.

**Die Antworten.**

- **A: Gradientenrauschen an einem Ort, von −1 bis 1 (Empfehlung).** `(noise2 p)` nimmt einen `Vec2` und gibt eine `Float` von −1 bis 1; an jedem ganzzahligen Gitterpunkt ist es 0. `:seed` wählt ein anderes Rauschen. Gerechnet wird aus `hash` und Grundrechenarten, ohne [[NR-77]] (P10). SZ-16 zittert unter `storm` bis zu ±0.016 nach beiden Seiten, im Mittel auf seiner Linie. 24-delegates bekommt in Zeile 52 `E-AUFRUF-01`: Es fehlt der Ort, und `:scale` ist kein Parameter ([[DEFOP-34]]); es schreibt den Ort aus, etwa `(generate (rel 1.0) (fn [p] … (noise2 (* (+ 2.0 (float x)) p.uv) :seed y) …))`.
- **B: Wertrauschen an einem Ort, von 0 bis 1.** Aufruf wie A; an jedem Gitterpunkt ist der Wert `(hash-float seed X Y)`, dazwischen geglättet. SZ-16 rückt unter `storm` jeden Strich um 0 bis 0.016 zu einer Seite, im Mittel um 0.008; die Striche liegen sichtbar neben der Linie, die der Stift gezogen hat. 24 bekommt `E-AUFRUF-01` wie unter A.
- **C: ein Raster.** `(noise2 :scale s :seed k)` gibt eine `(Texture Float)` von 0 bis 1 in der Größe der Island. 24 hat an `noise2` keinen Fehler; dahinter gibt es das Raster an `gradient-map`, und das liftet [[RASTER-31]] nicht, weil `:sunset` kein Texel-Typ ist (Z6); das Modell hält dort am Kasten `raster-signatures` an. SZ-16 bekommt `E-AUFRUF-01` in Zeile 59, weil dort ein Ort als positionelles Argument steht, und dürfte im Delegate je Eckpunkt auch kein Raster anlegen ([[GPU-29]]); SZ-16 erreicht J2 dann nicht ohne einen zweiten Namen für Rauschen an einem Ort.

Unter jeder Antwort bekommt 24 in Zeile 52 außerdem `E-TYP-09` an `(+ 2.0 x)`: `x` ist ein `Int` (Zeile 35, `(Fn [Int Int] (Texture Color))`), und [[NUM-05]] mischt nicht. Heute verdeckt der Halt an `noise2` diesen Fehler. 24 schreibt `(+ 2.0 (float x))`.

**Beispiele unter jeder Antwort.** `:seed` 0. Die Werte unter A und B sind bestimmt (ohne [[NR-77]]).

| Programm | A (Empfehlung) | B | C |
| --- | --- | --- | --- |
| `(noise2 (vec2 0.0 0.0))` | 0.0 | 0.49947667 | `E-AUFRUF-01` |
| `(noise2 (vec2 0.5 0.5))` | 0.25 | 0.60428065 | `E-AUFRUF-01` |
| `(noise2 (vec2 0.4 0.8))` | 0.34835768 | 0.39639395 | `E-AUFRUF-01` |
| `:offset` in SZ-16, `wobble` 0.8, Punkt (0.1, 0.2), t = 0 | 0.0055737 | 0.0063423 (immer ≥ 0) | `E-AUFRUF-01` |
| Mittel über 20 000 Orte | −0.0016 | 0.498 | |
| 24-delegates Zeile 52 | `E-AUFRUF-01` an `noise2`, `E-TYP-09` an `(+ 2.0 x)` | ebenso | `E-TYP-09` an `(+ 2.0 x)`; mit `(float x)` ein Halt an `gradient-map` über dem Raster |

**Warum A.** SZ-16 ist der Maßstab, und unter A zittert der Strich um die Linie, die der Stift gezogen hat; unter B liegt er daneben, unter C bekommt er einen Fehler. 24 schreibt eine Form, die kein anderes Programm schreibt, und kann den Ort ausschreiben, wie jedes andere Raster über `generate` ([[RASTER-09]]). Wertrauschen hat mit demselben Gewicht auch keine Kanten, zeigt das Gitter aber eher, weil seine hellsten und dunkelsten Stellen auf den Gitterpunkten liegen; Gradientenrauschen ist dort 0 und damit auch leicht nachzuprüfen.

**Sätze:** N25 bis N32. Unter B lautet N28: „Der Wert einer Ecke E ist `(hash-float seed E.x E.y)`, bei `noise3` mit `E.z` dahinter.“; N29 und N31 fallen weg, und N32 begrenzt auf 0 bis 1. Unter C ersetzt ein Satz über Raster N25 bis N32, und `noise3` und `fbm` brauchen eigene Sätze.

### Karte 3: Wie dreht `shift-hue` den Farbton?

**Worum es geht.** `(shift-hue c k)` dreht den Farbton einer Farbe um k Umdrehungen (unter Karte 1 A), lässt Grau grau und lässt die Deckkraft. Wie man dreht, ist eine Wahl mit sichtbaren Folgen: im Sechseck von HSV, das Rot über Gelb nach Grün führt und Hellwert und Sättigung hält; als Drehung um die Achse der Grautöne, die Helligkeit grob hält, aber Kanäle unter null schiebt; oder in OKLCh, wo die Drehung für das Auge gleichmäßig ist. Und man kann auf den linearen Werten drehen oder auf denen, die der Bildschirm zeigt. Die Farbe ist linear und vormultipliziert ([[RASTER-53]]); der Bildschirm zeigt sie nach sRGB kodiert, und so erscheint das lineare 0.6 als 203 von 255, nicht als 153.

**Das Programm von der Bühne.** SZ-16, Zeilen 60 bis 62, `:color (fn [s] (|> s.color (shift-hue (control hue)) (fade (- 1 (control dissolve)))))`, mit dem Preset `storm` (`hue 0.1`, Zeile 70). Die Malerin wählt die Farbe ihres Pinsels (`brush-color`, `:owner :painter`, Zeile 30); mit dem weißen Pinsel der Vorgabe ändert `shift-hue` nichts, mit einem roten sehr wohl.

**Die Antworten.**

- **A: HSV auf den gespeicherten Kanälen (Empfehlung).** Der größte Kanal M, der kleinste m und ihre Differenz C bleiben; der Farbton läuft im Sechseck weiter (N37 bis N40). Weil jeder Schritt mit den Kanälen skaliert, muss die Farbe dafür nicht entmultipliziert werden: Eine halb durchsichtige Farbe dreht wie die deckende und bleibt halb durchsichtig. Nur Grundrechenarten, also ohne [[NR-77]] bestimmt. Rot unter `storm` wird linear (1, 0.6, 0) und erscheint als (255, 203, 0), ein goldenes Gelb im Farbton 48° statt 36°.
- **B: Drehung um die Achse der Grautöne.** Die Kanäle (r, g, b) drehen als Vektor um (1, 1, 1) um 2πk (die Formel von Rodrigues). Braucht `cos` und `sin` und hängt an [[NR-77]]; das Modell hält an SZ-16 in Zeile 61 an. Rot unter `storm` erscheint als (240, 170, 0), ein dunkleres Gelborange, mit einem blauen Kanal unter null, den erst der Ausgang abschneidet.
- **C: OKLCh.** Die Farbe geht nach OKLab, der Farbton dreht dort, dann zurück. Gleichmäßig für das Auge, braucht aber Kubikwurzeln, `atan2`, `cos` und `sin` und hängt an [[NR-77]]; Rot unter `storm` erscheint als (233, 81, 0), ein Orange im Farbton 21°, mit einem Kanal unter null; Weiß kommt nur bis auf Rundung als Weiß zurück.
- **D: HSV auf dem, was der Bildschirm zeigt.** Die Farbe wird entmultipliziert, nach sRGB kodiert, im Sechseck gedreht, wieder linear gemacht und multipliziert. So drehen Bildbearbeitungen den Farbton: Rot unter `storm` erscheint als (255, 153, 0), Orange im Farbton 36°, linear (1, 0.319, 0). Die Kodierung braucht `pow` und hängt an [[NR-77]]; das Modell hält an SZ-16 in Zeile 61 an. Eine ganz durchsichtige Farbe kann es nicht entmultiplizieren; ein Satz müsste sie lassen, wie sie ist.

**Beispiele unter jeder Antwort.** Unter A in binary32 bestimmt; unter B, C und D mit 64 Bit gerechnet und gerundet, zum Lesen.

| Programm | A (Empfehlung) | B | C | D |
| --- | --- | --- | --- | --- |
| `(shift-hue (rgb 1 0 0) 0.1)` | (1.0, 0.59999990, 0.0, 1.0) | (0.873, 0.403, −0.276, 1) | (0.816, 0.082, −0.101, 1) | (1.0, 0.319, 0.0, 1) |
| wie der Bildschirm das zeigt | (255, 203, 0), Goldgelb, 48° | (240, 170, 0), 43° | (233, 81, 0), Orange, 21° | (255, 153, 0), Orange, 36° |
| `(shift-hue (rgb 1 0 0) 0.5)` | (0.0, 1.0, 1.0, 1.0), Cyan | (−0.333, 0.667, 0.667, 1) | (−0.281, 0.398, 0.707, 1) | (0, 1, 1, 1), Cyan |
| `(shift-hue (rgb 1 0 0) (/ 1.0 3.0))` | (0.0, 1.0, 0.0, 1.0), Grün | (0, 1, 0, 1), bis auf Rundung | ein Grün mit Kanälen unter null | (0, 1, 0, 1), bis auf Rundung |
| `(shift-hue (rgba 1.0 0.0 0.0 0.5) 0.1)` | (0.5, 0.29999995, 0.0, 0.5) | (0.436, 0.202, −0.138, 0.5) | (0.408, 0.041, −0.050, 0.5) | (0.5, 0.159, 0.0, 0.5) |
| `(shift-hue (rgb 1 1 1) 0.1)`, `(shift-hue (rgb 0.5 0.5 0.5) 0.3)` | unverändert, genau | unverändert bis auf Rundung | unverändert bis auf Rundung | unverändert bis auf Rundung |
| was das Modell an SZ-16 Zeile 61 tut | rechnet | hält an [[NR-77]] an | hält an [[NR-77]] an | hält an [[NR-77]] an |

**Warum A.** Unter A bleibt jede Farbe im Bereich ihrer Kanäle, Grau bleibt genau Grau, die Deckkraft bleibt, und SZ-16 kommt bis J2 ohne [[NR-77]]. Der Preis: Weil A auf den linearen Werten dreht, sieht eine Drehung um 0.1 an Rot aus wie eine um 0.13 in einer Bildbearbeitung, und der Sprung von Gelb nach Grün wirkt für das Auge kürzer als der von Rot nach Gelb. Auf der Bühne stellt man `hue` nach dem Auge. D sieht aus wie die Werkzeuge, C ist für das Auge gleichmäßig; beide hängen an [[NR-77]], und SZ-16 käme erst mit dessen Antwort bis J2. Beide können später unter einem eigenen Namen kommen, wenn ein Programm sie braucht.

**Sätze:** N36 bis N40. Unter B ersetzt ein Satz mit der Formel von Rodrigues N37 bis N40, unter C einer mit den Matrizen von OKLab; unter D kommen um N37 bis N40 Sätze zum Entmultiplizieren und zur Kodierung nach sRGB und zurück.

### Karte 4: Wie bekommt `gradient-map` seine Farben?

**Worum es geht.** `gradient-map` macht aus einer Zahl von 0 bis 1 eine Farbe auf einem Verlauf: So glühen Teilchen auf und erkalten. Woher kommen die Farben des Verlaufs? Jeder der zehn Aufrufe im Korpus nennt einen Namen: `:fire` (SZ-03, im alten Korpus 02, 20b, 27), `:sunset` (24, im alten Korpus 09 und 24), `:korall` (SZ-09), `:ocean` (im alten Korpus 06, 23). `kern.md` K1 Regel 2 schreibt genau so ein Keyword als Wert an einen positionellen Parameter (`(tonemap pic :aces)`), und die Vorgabe an NM unter K1 verlangt, dass so ein Parameter die erlaubte Menge nennt.

**Das Programm von der Bühne.** SZ-03, Partikel aus Körpern, Zeilen 52 bis 54, und SZ-09, Gray-Scott, Zeilen 37 bis 39:

```fuga
    (|> (draw-points teile
          :size  (fn [t] (* 4.0 (- 1.0 (/ t.alter t.leben))))
          :color (fn [t] (gradient-map (/ t.alter t.leben) :fire)))
…
(defop farbe [(b Float)] -> Color
  (gradient-map (clamp (* 3.0 b) 0.0 1.0) :korall))
```

**Die Antworten.**

- **A: Farben als Argumente.** `(gradient-map x c₀ c₁ …)`, zwei oder mehr Farben in gleichen Abständen. Jeder kann jeden Verlauf schreiben, die Bibliothek legt keinen fest, und es geht in einem GPU-Körper. Alle drei Programme bekommen `E-AUFRUF-01`, weil ihnen eine Farbe fehlt, wie `(+ :fire)` heute nach [[LIB-03]], und schreiben die Farben aus: `(gradient-map x (rgb 0 0 0) (rgb 0.5 0 0) (rgb 1 0.35 0) (rgb 1 0.9 0.2) (rgb 1 1 1))`.
- **B: benannte Verläufe der Bibliothek (Empfehlung).** `(gradient-map x name)` mit einem der Namen `:fire`, `:ocean`, `:sunset`, `:coral`; die Farben jedes Verlaufs stehen in der Bibliothek (P15), und welche es sind, fragt Karte 6. SZ-03 und 24 laufen, wie sie stehen; SZ-09 schreibt `:coral` statt `:korall`, denn die Namen der Bibliothek sind englisch, und bekommt sonst `E-TYP-09`. Ein Verlauf, den die Bibliothek nicht hat, geht so nicht; wer ihn braucht, schreibt ihn mit `mix` aus, bis ein späteres Paket einen zweiten Namen bringt.
- **C: eine Liste von Farben.** `(gradient-map x farben)` mit einer `(List Color)`. Alle drei bekommen `E-TYP-07`, weil ein Keyword steht, wo eine Liste erwartet wird ([[COLL-61]]). SZ-09 ruft `farbe` in einem GPU-Körper; dort hält eine Liste im Text an [[NR-54]] an, und eine andere ist nur über `bounded` lesbar ([[GPU-42]]).

**Beispiele unter jeder Antwort.** Unter A mit den Farben von `:fire` aus P15 als Argumenten; alle Werte bestimmt.

| Programm | A | B (Empfehlung) | C |
| --- | --- | --- | --- |
| `(gradient-map 0.5 :fire)` | `E-AUFRUF-01` | (1.0, 0.35, 0.0, 1.0) | `E-TYP-07` |
| `(gradient-map 0.1 :fire)` | `E-AUFRUF-01` | (0.2, 0.0, 0.0, 1.0) | `E-TYP-07` |
| `(gradient-map 2.0 :fire)`, außerhalb | `E-AUFRUF-01` | (1.0, 1.0, 1.0, 1.0), das Ende | `E-TYP-07` |
| `(gradient-map 0.5 (rgb 0 0 0) (rgb 1 1 1))` | (0.5, 0.5, 0.5, 1.0) | `E-AUFRUF-01` | `E-AUFRUF-01` |
| `(gradient-map 0.5 (list (rgb 0 0 0) (rgb 1 1 1)))` | `E-AUFRUF-01`, eine Farbe zu wenig | `E-TYP-06` ([[COLL-03]]) | (0.5, 0.5, 0.5, 1.0) |
| SZ-09 `farbe` bei b = 0.1, also x = 0.3 | Fehler, bis die Farben dastehen | mit `:coral`: (0.6, 0.25, 0.24, 1.0) | hält an [[NR-54]] an |

**Warum B.** Alle zehn Aufrufe im Korpus, alte wie neue, schreiben einen Namen; auf der Bühne ist `:fire` schneller getippt als fünf Farben, und K1 sieht Keywords als Werte genau dafür vor. Dafür legt die Bibliothek fest, wie `:fire` aussieht; das fragt Karte 6. Unter A wäre die Bibliothek offener, aber jedes Programm von der Bühne bekäme einen Fehler. Dass der Prüfer den Namen kennen muss, sagt W4.

**Sätze:** N42 bis N44. Unter A lautet N42: „`(gradient-map x c₀ c₁ …)` nimmt eine `Float` und zwei oder mehr Farben.“, und N43 fällt weg; unter C nimmt N42 „eine `Float` und eine `(List Color)` mit zwei oder mehr Farben“.

### Karte 5: Nimmt `pow` einen `Int` als Exponenten?

**Worum es geht.** `(pow x y)` ist x hoch y. Mit zwei `Float` hängt das Bit an [[NR-77]]. SZ-12 schreibt den Exponenten als `Int`: Die Generation `n` einer Pflanze ist eine ganze Zahl, und jede Generation hat Striche der Länge 0.16 · 0.45ⁿ. [[NUM-05]] sagt: „Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.“ Ob `pow` an seinem Exponenten einen `Int` erwartet, sagt nur dieses Paket.

**Das Programm von der Bühne.** SZ-12, Zeilen 47 bis 50:

```fuga
  (let [n     (min 4 (floor-int (/ p.alter wuchs)))
        …
        ende  (fold start wort (fn [g z] (gehe g z (* 0.16 (pow 0.45 n)) 0.42)))]
```

**Die Antworten.**

- **A: nur `Float` (Empfehlung).** `pow` nimmt zwei `Float`. SZ-12 bekommt in Zeile 50 `E-TYP-09` und schreibt `(pow 0.45 (float n))`; der Wert hängt an [[NR-77]], wie bei jedem `pow`.
- **B: auch ein `Int` als Exponent.** Mit einem `Int` n ist `(pow x n)` x n-mal mit sich multipliziert, von links, jedes Produkt gerundet; bei 0 ist es 1.0, bei negativem n der Kehrwert. Ein Zahlliteral ohne Punkt bleibt dort eine `Float` ([[NUM-08]]). `(pow 0.45 n)` in SZ-12 ist dann ohne [[NR-77]] bestimmt. Dafür hat `pow` zwei Signaturen über die Tabelle der Bibliothek (W2), `(pow 0.45 n)` und `(pow 0.45 (float n))` können im letzten Bit verschieden sein, und mit n bis 2³¹ ist `pow` keine feste Arbeit je Aufruf mehr, also nicht klein (N5), außer der Satz rechnet durch Quadrieren, mit einer anderen Rundung.

**Beispiele unter jeder Antwort.**

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(pow 0.45 2)`, die 2 als Literal | 0.20249999 (die 2 ist eine `Float`, [[NUM-08]]; unter [[NR-77]] Antwort 1) | ebenso: das Literal bleibt eine `Float` |
| `(let [n 3] (pow 0.45 n))` | 0.091124989 (unter [[NR-77]] Antwort 1): `n` wird eine `Float` ([[TYPE-02]]) | ebenso |
| `(let [n (min 4 (floor-int 3.5))] (pow 0.45 n))`, wie in SZ-12 | `E-TYP-09` | 0.091124989, bestimmt |
| `(let [n (min 4 (floor-int 3.5))] (pow 0.45 (float n)))` | 0.091124989 (unter [[NR-77]] Antwort 1) | ebenso |
| `(pow 0.9 (* 60.0 dt))` in SZ-05 | hängt an [[NR-77]] | ebenso |

**Warum A.** Zahlen mischen sich nicht ([[NUM-05]], [[NUM-06]]); eine Ausnahme für `pow` wäre die erste, und sie gäbe zwei Ergebnisse für dieselbe Rechnung. SZ-12 kostet es ein `float`. Unter B ist `(pow 0.45 n)` ohne [[NR-77]] bestimmt; das wiegt die Ausnahme nicht auf, weil SZ-12 auch `sin` und `cos` braucht und deshalb ohnehin an [[NR-77]] anhält.

**Sätze:** N13. Unter B kommen zwei Sätze dazu: „`(pow x n)` mit einem `Int` n ist das Produkt aus |n| Faktoren x, von links, jedes Produkt gerundet, bei n = 0 gleich 1.0 und bei n < 0 gleich 1.0 geteilt durch dieses Produkt; |n| ist der Betrag als ganze Zahl, bei −2147483648 also 2147483648.“ und „Ein Zahlliteral ohne Punkt als Exponent von `pow` ist eine `Float`.“

### Karte 6: Welche Farben haben die Verläufe, und in welche Richtung laufen sie?

Nur wenn Karte 4 B gilt.

**Worum es geht.** Unter Karte 4 B legt die Bibliothek für `:fire`, `:ocean`, `:sunset` und `:coral` je eine Folge von Farben fest, von x = 0 bis 1 in gleichen Abständen (P15). Man sieht sie in jedem Programm, das einen Verlauf nennt, und eine Frage darin sieht man auf der Bühne sofort: In welche Richtung läuft ein Verlauf? Die üblichen Farbskalen laufen von dunkel nach hell, so dass viel hell ist. SZ-03 aber färbt jedes Teilchen mit seinem Alter, `(/ t.alter t.leben)`, das bei der Geburt 0 ist und beim Tod 1.

**Das Programm von der Bühne.** SZ-03, Zeilen 52 bis 54 (oben unter Karte 4): Die Teilchen entstehen an den Händen der Besucher, sinken und werden kleiner, je älter sie sind, `(* 4.0 (- 1.0 (/ t.alter t.leben)))`.

**Die Antworten.**

- **A: die Farben aus P15, alle von dunkel nach hell (Empfehlung).** `:fire` geht auf dem Bildschirm von Schwarz über Dunkelrot (188, 0, 0), Orange (255, 160, 0) und Blassgelb (255, 243, 124) zu Weiß; die anderen drei werden ebenso von 0 nach 1 heller. In SZ-03 sind neue Teilchen schwarz und glühen auf, je älter und kleiner sie werden; wer weiß glühende Teilchen will, die erkalten, schreibt `(- 1.0 (/ t.alter t.leben))`. SZ-09 zeigt viel `b` hell, 24 das Rauschen hell, wo es hoch ist.
- **B: wie A, aber `:fire` von hell nach dunkel.** SZ-03 glüht, wie es steht: Teilchen beginnen weiß und erkalten über Orange und Rot zu Schwarz. Dafür läuft `:fire` anders herum als die anderen drei, und wer mit `:fire` eine Stärke zeigt (im alten Korpus 20b und 27), sieht viel als dunkel.
- **C: andere Farben, die du nennst.** Du gibst die Farben an, auf der Karte oder im Pull Request, auch ihre Richtung; bis dahin baut der Bau mit denen aus P15.

**Beispiele unter jeder Antwort.** Linear in binary32, dahinter, wie der Bildschirm es zeigt; alle Werte bestimmt.

| Programm | A (Empfehlung) | B | C |
| --- | --- | --- | --- |
| `(gradient-map 0.0 :fire)`, ein neues Teilchen in SZ-03 | (0.0, 0.0, 0.0, 1.0), Schwarz | (1.0, 1.0, 1.0, 1.0), Weiß | deine Farben |
| `(gradient-map 0.1 :fire)` | (0.2, 0.0, 0.0, 1.0), (124, 0, 0) | (1.0, 0.96000004, 0.68, 1.0), (255, 250, 215) | |
| `(gradient-map 0.5 :fire)` | (1.0, 0.35, 0.0, 1.0), (255, 160, 0) | ebenso | |
| `(gradient-map 1.0 :fire)`, ein Teilchen, das stirbt | (1.0, 1.0, 1.0, 1.0), Weiß | (0.0, 0.0, 0.0, 1.0), Schwarz | |
| `(gradient-map 0.75 :coral)` | (1.0, 0.60000002, 0.52499998, 1.0), (255, 203, 192) | ebenso | |

**Warum A.** Eine Richtung für alle vier Verläufe ist leichter zu behalten, und sie ist die der üblichen Farbskalen: Viel ist hell. SZ-03 kostet es ein `(- 1.0 …)`, und auf der Bühne sieht man sofort, wenn die Richtung nicht stimmt. Die Farben selbst sind Geschmack; sie sind so gewählt, dass jeder Verlauf auf dem Bildschirm stetig heller wird und am hellen Ende fast weiß ist.

**Sätze:** N43. Unter B: „… `:fire` in umgekehrter Folge.“; unter C N43 mit deinen Farben.

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder von ihm abweicht. Ihr Merge entscheidet sie.

### W1 Die Grenze an NR-77 (Wurzel)

**Frage.** Wie weit kann dieses Paket Sätze über `sin`, `exp` und `pow` geben, solange [[NR-77]] offen ist?

**Empfehlung.** So weit, wie sie die Funktion festlegen, nicht ihr Bit. Die Sätze N8 bis N13, N15, N16 und N18 sagen, welche mathematische Funktion es ist, welche Typen sie nimmt und gibt und in welcher Einheit; N14 sagt, wo der Bereich endet und NaN herauskommt. Auf welches Bit die Funktion rundet, sagen sie nicht. Das Modell prüft an jedem Aufruf die Typen, meldet Fehler und hält am Wert mit `open_question('NR-77', …)` an, wie [[CAM-06]] es an `tan` schon tut. Bestimmt ohne [[NR-77]] sind `pi` und `tau` (Konstanten, keine Funktionen), die Stellen, an denen eine Funktion keinen reellen Wert hat (P19: N17, N48 bis N51), und alles in diesem Paket außer den Funktionen: `smoothstep`, `step`, `limit-length`, `not=`, das Rauschen und die Farboperatoren. Kommt die Antwort auf [[NR-77]], rechnet das Modell die Werte nach ihr; die Sätze bleiben.

**Warum.** Jede Antwort auf [[NR-77]] gibt dieselbe Funktion, nur auf verschiedene Bits gerundet; kein Programm sieht einen Unterschied, nur eine Messung (ADR-0079 Satz 2). Drei Dinge habe ich bewusst nicht in die Sätze genommen: den Verweis auf IEEE 754 Abschnitt 9.2, weil der dort verlangt, korrekt zu runden, und damit Antwort 1 von [[NR-77]] vorwegnähme; Werte an Stellen, an denen nur die Rundung entscheidet, etwa `(exp -200.0)`, korrekt gerundet 0.0; und welches Vorzeichen eine Null als Ergebnis trägt, etwa bei `(sin -0.0)`, denn auch das ist ein Bit. Wo eine Funktion an einer endlichen Stelle keinen reellen Wert hat, gibt es dagegen nichts zu runden, und keine Antwort auf [[NR-77]] sagt, was herauskommt; dort sagt es P19. Was nur an NaN hängt (N14), sagt jede Antwort gleich. Wo ein Satz einen Bereich nennt (N9, N10), ist es der Bereich des genauen Werts; gerundet kann das Ergebnis eine Stelle darüber liegen, wie `pi` über π. Was die Funktionen an NaN und Unendlich als Argument geben, sagt dieses Paket nicht: Das Modell bildet beide noch nicht (Kasten `non-finite`), und erst wenn es das kann, braucht es dafür einen Satz.

| Programm | ergibt |
| --- | --- |
| `(sin 0.5)` | hält an [[NR-77]] an |
| `(sin 1)` | hält an [[NR-77]] an; die 1 ist eine `Float` ([[NUM-08]]) |
| `(let [n 1] (sin n))` | ebenso: `n` wird eine `Float` ([[TYPE-02]]) |
| `(let [n (floor-int 2.5)] (sin n))` | `E-TYP-09` ([[NUM-05]]) |
| `(sin true)` | `E-TYP-09` |
| `(cos 0.0 1.0)` | `E-AUFRUF-01` |
| `(sin (list 0.0 1.0))` | `E-TYP-06` ([[COLL-03]]) |
| `(asin 2.0)`, `(acos 2.0)` | NaN nach N14; das Modell hält am Kasten `non-finite` an |
| `(asin 0.5)` | hält an [[NR-77]] an; unter Antwort 1 0.52359879 |
| `(exp 1.0)` | hält an [[NR-77]] an; unter Antwort 1 2.7182817 |
| `(log 1.0)` | hält an [[NR-77]] an; unter Antwort 1 0.0 |
| `(log -1.0)`, `(pow -8.0 0.5)` | NaN nach N14; das Modell hält am Kasten `non-finite` an |
| `(pow -8.0 3.0)` | hält an [[NR-77]] an; unter Antwort 1 −512.0 |
| `(pow 0.0 0.0)` | 1.0 (N49) |
| `pi` | 3.1415927 |
| `(angle-of (vec2 0.0 0.0))` | 0.0 |
| `(smoothstep 0.0 0.4 0.2)` | 0.5 |

**Sätze:** N8 bis N18, N48 bis N51. **Folgerungen:** Z1, Z2, Z4.

### W2 Ein Name über `Vec2` und `Vec3` (Konflikt)

**Frage.** `(fbm p)` rechnet in SZ-05 über einen `Vec3`; dieselbe Form über einen `Vec2` ist das übliche Rauschen für Bilder. `limit-length` steht in 26-schwarm über `Vec2`, die Länge eines `Vec3` zu begrenzen ist ebenso nötig. `kern.md` K1 Regel 4: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“

**Empfehlung.** Wie [[ADR-0088]] W2 es für `length`, `normalize` und die Rechenzeichen getan hat: `fbm` und `limit-length` gehen über `Vec2` und `Vec3` durch die Tabelle der Bibliothek ([[LIB-33]], [[LIB-37]]); ein Programm kann die Tabelle nicht erweitern. `noise2` und `noise3` bleiben zwei Namen, weil der Korpus `noise2` schreibt und es nicht nötig ist, eine zweite Ausnahme zu machen, wo ein Name genügt. Unter Karte 5 B käme `pow` mit zwei Signaturen dazu.

**Warum.** Die Gegenantwort, Interfaces mit mehreren Typparametern, kann heute niemand schreiben ([[NR-41]] ist offen und gehört zum Paket Interfaces, nicht hierher); bis dahin hielte jedes Programm mit `fbm` an.

| Programm | ergibt |
| --- | --- |
| `(fbm (vec2 0.5 0.5))` | 0.12903225 (0.25 / 1.9375) |
| `(fbm (vec3 0.5 0.5 0.5))` | 0.12903225 |
| `(fbm 0.5)` | `E-TYP-09` |
| `(limit-length (vec3 0.0 3.0 4.0) 2.5)` | (0.0, 1.5, 2.0) |

**Sätze:** N19, N33.

### W3 `pen-overlay` (Konflikt)

**Frage.** [[ADR-0094]] sagt unter „Folgen“, SZ-16 erreiche J2, wenn Teil 2 der Bibliothek `paper-grain`, `smoothstep`, `noise2`, `shift-hue`, `fade` und `pen-overlay` bringt. Dieselbe Entscheidung sagt aber: „Was der Stift liefert, … sagt das Paket Geräte und Ausgänge“, und ihr Dokument (`packages/zeichnen-in-3d.md`, „Nicht in diesem Paket“) gibt `pen-overlay` mit `output`, `Venue` und dem, was `Pen` liefert, an jenes Paket. `abgleich.md` zählt `pen-overlay` zu den Quellen, die von außerhalb der Island lesen.

**Empfehlung.** `pen-overlay` kommt mit dem Paket Geräte und Ausgänge. `(pen-overlay huion)` zeichnet, wo der Stift gerade schwebt; dafür muss das Modell wissen, was das Gerät `huion` in diesem Tick liefert, und das sagt jenes Paket. Dieses Paket bringt die anderen fünf Namen; SZ-16 braucht für J2 dann noch jenes Paket.

**Warum.** Brächte dieses Paket `pen-overlay`, müsste es festlegen, was ein Stift liefert, und nähme damit dem Paket Geräte und Ausgänge seine Frage weg. Willst du `pen-overlay` hier, bekommt es eine Karte (ADR-0079 Satz 5).

**Folgerung:** Z7.

### W4 Der Name des Verlaufs muss feststehen (Konflikt)

**Frage.** Muss das Keyword an `gradient-map` (unter Karte 4 B) beim Prüfen feststehen, oder darf es ein Wert sein, der erst im Lauf kommt, etwa `(if c :fire :ocean)` oder ein Keyword aus einem Port? `kern.md` K1 Regel 2 sagt nur: „davor ist es ein Wert“.

**Empfehlung.** Der Prüfer muss den Namen kennen: ein Keyword im Aufruf oder ein Name, den ein `let` an ein Keyword bindet, denn einen Wert zu benennen ändert das Programm nicht ([[TYPE-02]]). Alles andere ist `E-TYP-09` (N42). Wer zwischen zwei Verläufen wählt, schreibt zwei Aufrufe: `(if c (gradient-map x :fire) (gradient-map x :ocean))`.

**Warum.** `gradient-map` darf nicht scheitern (N3, NE3), und ein Keyword außerhalb der Menge, das erst im Lauf kommt, gäbe still einen falschen Verlauf. Das verengt K1 Regel 2: Nicht jeder Wert vom Typ `Keyword` ist dort erlaubt. Darin unterscheidet sich `gradient-map` von `:blend` an `draw`, das heute ein Keyword aus dem Lauf nimmt (`:blend (if c :add :over)` rechnet); für ein unbekanntes `:blend` schlägt Pull Request 337 vor, dass das `draw` in diesem Tick scheitert ([[NR-05]]), und das geht hier nicht. Kein Programm in `korpus/neu/` rechnet den Namen; die Gegenantwort spürte erst ein Programm, das es täte.

| Programm | ergibt |
| --- | --- |
| `(gradient-map 0.5 :fire)` | (1.0, 0.35, 0.0, 1.0) |
| `(let [g :fire] (gradient-map 0.5 g))` | (1.0, 0.35, 0.0, 1.0) |
| `(let [c true] (gradient-map 0.5 (if c :fire :ocean)))` | `E-TYP-09` |
| `(let [c true] (if c (gradient-map 0.5 :fire) (gradient-map 0.5 :ocean)))` | (1.0, 0.35, 0.0, 1.0) |

**Sätze:** N42.

## Kleine Fragen

Bei jeder sagt entschiedener Text die Richtung, oder die Empfehlung ergänzt ihn, wo er schweigt, und man spürt die Antwort an keinem Programm von der Bühne; wo ich daran zweifle, sagt der Punkt es (P12, P16). Der Merge entscheidet sie einzeln (ADR-0047 Satz 4).

**P1 Modul, Reinheit, GPU, klein.** Empfehlung: Alle Namen dieses Pakets liegen in `core` (N1), wie die von Teil 1 außer Zeit und `StrokeId` ([[LIB-02]]). Sie sind umgebungsfrei (N2) und weisen sich als deterministisch aus (N52): Ein `:init` darf sie rufen ([[PORT-22]]), wie `hash`; [[ZS-30]] gilt für sie, und [[AN-01]] verlangt, dass sie es halten. Keiner scheitert (N3); NE3 lässt native Operatoren scheitern, „wenn sie es nicht ausschließen“, und N3 schließt es aus, auch an NaN (ADR-0017: „Nichts scheitert an ihnen.“). Alle außer `paper-grain` gehen in einem GPU-Körper (N4); das brauchen SZ-16 (`noise2` in `:offset`, je Eckpunkt, ein GPU-Slot nach [[GPU-05]]), 15-strich-leben (`fade` in `:fragment`), 17-rauch (`smoothstep` im Delegate eines Volumens) und 26-schwarm (`smoothstep` und `limit-length` im Körper über einen GPU-Pool). Alle außer `paper-grain` weisen sich als klein aus (N5, [[INCR-15]]): Sie rechnen feste Arbeit je Aufruf, auch `fbm` mit höchstens 12 Oktaven. `paper-grain` rechnet über ein Raster und ist nach [[INCR-07]] nicht klein. Es legt auch ein Raster an, und das ist in einem GPU-Körper schon nach [[GPU-29]] ein Fehler, `E-GPU-04`, dessen Meldung den Ausweg nennt ([[GPU-10]]): `paper-grain` nach dem `generate`, in der Kette. Einen eigenen Satz dafür braucht es nicht.

| Programm | ergibt |
| --- | --- |
| `(use core) (smoothstep 0.0 1.0 0.5)` | 0.5 |
| `(defisland a :tick 120 :out [(n Float :init (noise2 (vec2 0.5 0.5)))] (send 1.0 -> n))` | kein Fehler; `n` beginnt bei 0.25 |
| `(generate (rel 1.0) (fn [p] (noise2 p.uv)))` | ein Raster, je Texel bestimmt |
| `(for-each [x [(vec2 0.5 0.5) (vec2 1.5 0.5)] :key x] (noise2 x))` | `[0.25 -0.5]`; der Körper ist klein ([[INCR-15]]), weil `noise2` sich als klein ausweist (N5). Heute hält das Modell an diesem Muster am Kasten `library` an ([[INCR-18]]) |

**P2 `pi` und `tau`.** Empfehlung: die nächste `Float` zu π und zu 2π (N6, N7). `pi` hat die Bits 0x40490FDB und ist 3.1415927410125732, also etwas größer als π; `tau` ist 0x40C90FDB, 6.2831854820251465, genau das Doppelte. 18-klang schreibt `(* pi (/ fc tick-rate))`. Keine andere Antwort ist denkbar, außer sie ganz wegzulassen; dann bekäme 18-klang einen Fehler, und das will kein Text.

**P3 Typen der Funktionen.** Empfehlung: `sin` bis `pow` nehmen `Float`; ein Zahlliteral ohne Punkt ist dort eine `Float` ([[NUM-08]]), auch wenn ein `let` es an einen Namen bindet ([[TYPE-02]]); ein `Int`, der es durch seinen Ausdruck ist, etwa `(floor-int 2.5)`, ist dort `E-TYP-09` ([[NUM-05]]). Über Vektoren rechnen sie nicht: Kein Programm in `korpus/neu/` schreibt `(sin (vec2 …))`, und ein Satz wie [[LIB-33]] kann kommen, wenn eins es braucht. Beispiele unter W1.

**P4 Bereich und NaN.** Empfehlung: `asin` und `acos` außerhalb von −1 bis 1, `log` unter 0 und `pow` mit negativer Basis und einem Exponenten, der keine ganze Zahl ist, geben NaN (N14), wie jede Mathematikbibliothek. Das Modell rechnet kein NaN und hält am Kasten `non-finite` an. Die Formen mit Ersatzwert, die `kern.md` 10.3 für `log`, `pow` und `acos` will, kommen später (siehe „Die Grenze“).

**P5 `atan2` und `angle-of`.** Empfehlung: `(atan2 y x)` nimmt erst y, dann x, wie C, WGSL und GLSL, und gibt den Winkel von −π bis π (N10). `(angle-of v)` ist `(atan2 v.y v.x)` (N16) und für den Nullvektor 0.0, weil `(atan2 0.0 0.0)` 0.0 ist (N17, P19). 26-schwarm dreht jeden Vogel in die Richtung seiner Geschwindigkeit, `(rotate v.pos (angle-of b.vel))`; ein Vogel, der steht, schaut nach rechts, und dieser eine Wert ist ohne [[NR-77]] bestimmt. N17 gilt auch für `(vec2 -0.0 0.0)`, das nach [[LIB-35]] und [[NUM-17]] gleich `(vec2 0.0 0.0)` ist; nach IEEE 754 gäbe `(atan2 0.0 -0.0)` π.

| Programm | ergibt |
| --- | --- |
| `(angle-of (vec2 0.0 0.0))` | 0.0 |
| `(angle-of (vec2 0.0 1.0))` | 1.5707964 (unter [[NR-77]] Antwort 1) |
| `(atan2 1.0 1.0)` | 0.78539819 (unter [[NR-77]] Antwort 1) |
| `(atan2 0.0 -1.0)` | 3.1415927, `pi` (N48, bestimmt) |

**P6 `rotate`.** Empfehlung: `(rotate v a)` dreht von der x-Achse zur y-Achse (N18), in der Welt der Kamera ohne Angabe also gegen den Uhrzeigersinn, weil y dort nach oben zeigt ([[ADR-0094]] Z5); jedes Produkt und jede Summe einzeln gerundet, ohne verschmolzenes Multiplizieren, wie [[LIB-36]].

| Programm | ergibt (unter [[NR-77]] Antwort 1) |
| --- | --- |
| `(rotate (vec2 1.0 0.0) (/ pi 2.0))` | (−0.000000043711388, 1.0) |
| `(rotate (vec2 1.0 0.0) 0.42)` | (0.91308892, 0.40776044) |

**P7 `limit-length`.** Empfehlung: `(limit-length v m)` ist `v`, wenn `(length v)` nicht größer als `m` ist, sonst `(* (normalize v) m)` (N19); ein `m` unter 0 zählt als 0 (N20), sonst kehrte der Vektor die Richtung um. 26-schwarm Zeile 50 begrenzt so die Geschwindigkeit auf 0.4.

| Programm | ergibt |
| --- | --- |
| `(limit-length (vec2 3.0 4.0) 2.5)` | (1.5, 2.0) |
| `(limit-length (vec2 0.3 0.4) 1.0)` | (0.3, 0.4), unverändert |
| `(limit-length (vec2 3.0 4.0) -1.0)` | (0.0, 0.0) |
| `(limit-length (vec2 0.0 0.0) 0.0)` | (0.0, 0.0), ohne durch 0 zu teilen |

**P8 `not=`.** Empfehlung: `(not= a b)` ist `(not (= a b))` (N21), mit allem, was `=` vergleicht. Kein Programm in `korpus/neu/` schreibt es; Teil 1 hat es hierher gegeben. `(not= 1 2)` ist wahr, `(not= (vec2 1.0 2.0) (vec2 1.0 2.0))` falsch.

**P9 `smoothstep` und `step`.** Empfehlung: die Formel von WGSL, `t·t·(3 − 2t)` mit `t` aus `clamp` (N22), mit fester Reihenfolge der Rundung; `(step e x)` ist 1.0, wenn `e` nicht größer als `x` ist (N24), in der Reihenfolge von WGSL und GLSL. Liegt `a` über `b`, steigt `smoothstep` nicht, sondern fällt: 17-rauch (Zeile 60) und 26-schwarm (Zeile 45) schreiben `(smoothstep radius 0.0 d)`, eine Wirkung, die in der Mitte 1 ist und am Rand 0. Das gibt N22 ohne eigenen Satz. Knapp ohne Karte: Ein Fehler für umgekehrte Kanten bekäme in 17 und 26 einen, aber entschiedener Text lässt ihn nicht zu: `smoothstep` trägt kein `!` und darf nach NE3 nicht scheitern, und die Kanten sind dort Werte zur Laufzeit; jede Formel, die dort einen Wert gibt, gibt bis auf Rundung denselben, weil `smoothstep` an seiner Mitte symmetrisch ist. Sind `a` und `b` gleich, teilte N22 durch 0; N23 macht daraus `(step a x)`.

| Programm | ergibt |
| --- | --- |
| `(smoothstep 0 0.4 0.1)`, SZ-16 Zeile 58 mit einem Strich, 0.1 s alt | 0.15625 |
| `(smoothstep 0 0.4 0.2)` | 0.5 |
| `(smoothstep 0 0.4 0.5)` | 1.0 |
| `(smoothstep 1.0 0.0 0.25)` | 0.84375 |
| `(smoothstep 0.5 0.5 0.5)`, `(smoothstep 0.5 0.5 0.4)` | 1.0, 0.0 |
| `(step 0.5 0.5)`, `(step 0.5 0.4)` | 1.0, 0.0 |
| `(let [n 1] (smoothstep 0.0 1.0 n))` | 1.0: `n` wird eine `Float` ([[TYPE-02]]) |
| `(let [n (floor-int 1.5)] (smoothstep 0.0 1.0 n))` | `E-TYP-09` |

**P10 Wie `noise2` rechnet** (unter Karte 2 A). Empfehlung, in Schritten (N25 bis N30, N32): Die vier Ecken der Gitterzelle um `p` sind `(floor p.x)` oder eins mehr mal `(floor p.y)` oder eins mehr, als `Float`, damit kein Umwandeln in `Int` an seine Grenze stößt ([[LIB-25]]); `f` ist `(fract p)`. Jede Ecke bekommt aus `(hash seed X Y)` eine von vier Richtungen (±1, ±1): Bit 31 gibt das Vorzeichen von x, Bit 30 das von y. Ihr Wert ist die Richtung mal dem Abstand von `p` zur Ecke, ±dx ± dy, eine Summe, einmal gerundet (das Vorzeichen zu wechseln ist genau). Die vier Werte werden nach [[FADE-18]] gemischt, erst in x, dann in y, mit dem Gewicht s(t) = t³(t(6t − 15) + 10), von links gerechnet (die Glättung fünften Grades von Perlin, glatt bis zur zweiten Ableitung). Mit diesen vier Richtungen liegt der Wert genau zwischen −1 und 1 und erreicht 1 in der Mitte einer Zelle, deren vier Ecken alle zu ihr zeigen; `clamp` fängt die Rundung am Rand. Ohne `:seed` ist der Seed 0. Knapp ohne Karte: Eine andere Bauart, etwa mit acht oder zwölf Richtungen statt vier, gäbe ein anderes Muster, aber dasselbe Bild, glatt, um 0 herum und ohne Kanten; welches Muster es ist, sieht man nicht. Bis auf `hash` sind es Grundrechenarten, also ohne [[NR-77]] bestimmt, auf der CPU auf das Bit. Ein Ort, der als `(seconds now)` wächst, wird mit der Dauer der Show grober, wie jede `Float` (ADR-0017, „Zeit“): Nach einem Tag liegen benachbarte Werte von `t` 0,0078 auseinander, und das Zittern in SZ-16 springt dann in Stufen; wer lange spielt, nimmt `(cycle now d)`.

| Programm | ergibt |
| --- | --- |
| `(noise2 (vec2 0.0 0.0))`, `(noise2 (vec2 3.0 -7.0))` | 0.0, 0.0 (Gitterpunkte; an manchen, etwa (−20, 2), −0.0, das gleich 0.0 ist) |
| `(noise2 (vec2 0.5 0.5))` | 0.25: Ecke (1, 1) zeigt zur Mitte, die anderen drei geben 0 |
| `(noise2 (vec2 0.5 0.5) :seed 1)` | 0.75 |
| `(noise2 (vec2 0.25 0.75))` | 0.046400070 |
| `(noise2 (vec2 1.25 0.5))` | −0.30175781 |
| `(noise2 0.5)` | `E-TYP-09` |
| `(noise2 (vec2 0.5 0.5) :seed 1.5)` | `E-TYP-09` |
| `(noise2 (vec2 0.5 0.5) :scale 2.0)` | `E-AUFRUF-01` ([[DEFOP-34]]) |

**P11 `noise3`.** Empfehlung: wie `noise2` über einen `Vec3`, mit acht Ecken, `(hash seed X Y Z)`, Bit 29 für z, gemischt in x, dann y, dann z (N25 bis N30); mit den acht Richtungen (±1, ±1, ±1) liegt der Wert zwischen −1.5 und 1.5, also teilt `noise3` durch 1.5 (N31) und begrenzt dann (N32). Kein Programm ruft `noise3` selbst; `fbm` über einen `Vec3` braucht es (SZ-05).

| Programm | ergibt |
| --- | --- |
| `(noise3 (vec3 0.0 0.0 0.0))` | 0.0 |
| `(noise3 (vec3 0.5 0.5 0.5))` | 0.25 (0.375 / 1.5) |
| `(noise3 (vec3 0.25 0.5 0.75))` | 0.30418587 |

**P12 `fbm`.** Empfehlung: fünf Oktaven ohne Angabe, jede doppelt so fein und halb so stark wie die vorige, jede mit dem nächsten Seed, damit die Oktaven nicht am Ursprung übereinander liegen; die Summe geteilt durch die Summe der Stärken (bei fünf 1.9375), damit der Wert wie `noise2` von −1 bis 1 reicht (N33). `:octaves` zählt unter 1 als 1 und über 12 als 12 (N34): So hat `fbm` auch in einem GPU-Körper eine feste Grenze ([[GPU-43]]) und bleibt klein (P1), ohne dass `:octaves` im Text stehen muss. SZ-05 rechnet `(fbm (vec3 (* 3.0 p.uv) (* 0.1 t)))` im Delegate von `generate` (Wolken, die mit der Timeline ziehen). Zweifel: Ob man fünf Oktaven ohne Angabe spürt, ist nicht klar. Die fünfte trägt 0.0625 / 1.9375, rund 3 % des Werts, in Zellen von 1/16 der ersten; in SZ-05 sind das rund 48 Zellen über die Breite des Bilds. Mit vier Oktaven wären die Wolken etwas glatter, mit sechs etwas feiner. Willst du dafür eine Karte, bekommst du eine (ADR-0079 Satz 5).

| Programm | ergibt |
| --- | --- |
| `(fbm (vec2 0.5 0.5))` | 0.12903225: nur die erste Oktave trägt, die anderen liegen auf Gitterpunkten |
| `(fbm (vec2 0.3 0.7) :octaves 1)` | 0.081890985, gleich `(noise2 (vec2 0.3 0.7))` |
| `(fbm (vec2 0.3 0.7))` | 0.20775586 |
| `(fbm (vec3 1.5 1.5 0.0))`, SZ-05 bei p.uv = (0.5, 0.5) und t = 0 | −0.17204301 |
| `(fbm (vec2 0.3 0.7) :octaves 40)` | wie mit 12 |

**P13 `fade`.** Empfehlung: `(fade c k)` ist `(* (clamp k 0.0 1.0) c)` (N35): Mit [[LIB-43]] und Karte 6 A von [[ADR-0088]] wird die Farbe über alle vier Kanäle durchsichtiger. SZ-16 blendet so mit `dissolve` aus, 15-strich-leben mit `s.alpha`. `clamp` hält `k` zwischen 0 und 1, damit eine Rechnung wie `(- 1 (control dissolve))` mit einem Regler über seinen Bereich hinaus keine Farbe über 1 macht. Knapp ohne Karte: Ohne `clamp` sähe ein Programm erst dann anders aus, wenn `k` den Bereich verlässt, und das tut kein Programm in `korpus/neu/`.

| Programm | ergibt |
| --- | --- |
| `(fade (rgb 1 0 0) 0.5)` | (0.5, 0.0, 0.0, 0.5) |
| `(fade (rgb 1 1 1) (- 1 0.25))`, SZ-16 mit `dissolve` 0.25 | (0.75, 0.75, 0.75, 0.75) |
| `(fade (rgb 1 0 0) 1.5)` | (1.0, 0.0, 0.0, 1.0) |
| `(fade (rgb 1 0 0) -1.0)` | (0.0, 0.0, 0.0, 0.0) |

**P14 `luma`.** Empfehlung: die Leuchtdichte linearer Farben mit den Primärfarben von sRGB und Rec. 709, 0.2126 r + 0.7152 g + 0.0722 b, von links (N41), auf den gespeicherten Kanälen: Eine halb durchsichtige Farbe hat die halbe Leuchtdichte, was sie zum Bild beiträgt. Über ein Raster geliftet ([[RASTER-31]]): `(luma bild)` in SZ-04 ist eine `(Texture Float)`, über die `mean` mittelt. Knapp ohne Karte: SZ-04 nimmt dieses Mittel nur als Maß der Helligkeit für die Rückkopplung (Zeile 15); andere Gewichte, etwa die von Rec. 601 (0.299, 0.587, 0.114), verschöben es um wenige Hundertstel, und sie gehören zu kodierten Farben, nicht zu linearen.

| Programm | ergibt |
| --- | --- |
| `(luma (rgb 1 1 1))` | 1.0 |
| `(luma (rgb 1 0 0))` | 0.21259999 |
| `(luma (rgba 1.0 1.0 1.0 0.5))` | 0.5 |

**P15 Wie `gradient-map` mischt** (unter Karte 4 B). Empfehlung: vier Verläufe in linearen Farben, ihre Farben in gleichen Abständen (N43); `x` wird auf 0 bis 1 begrenzt, ein NaN also zur ersten Farbe ([[LIB-16]]); zwischen zwei Farben mischt `lerp` nach [[LIB-40]] (N44). Welche Farben es sind und in welche Richtung sie laufen, fragt Karte 6; die Tabelle ist dort Antwort A.

| Name | Farben, von 0 bis 1, linear | wie der Bildschirm sie zeigt |
| --- | --- | --- |
| `:fire` | (0, 0, 0), (0.5, 0, 0), (1, 0.35, 0), (1, 0.9, 0.2), (1, 1, 1) | (0, 0, 0), (188, 0, 0), (255, 160, 0), (255, 243, 124), (255, 255, 255) |
| `:ocean` | (0, 0, 0.05), (0, 0.15, 0.35), (0, 0.5, 0.6), (0.7, 0.95, 1) | (0, 0, 63), (0, 108, 160), (0, 188, 203), (218, 249, 255) |
| `:sunset` | (0.05, 0.02, 0.2), (0.4, 0.05, 0.35), (1, 0.4, 0.1), (1, 0.85, 0.4) | (63, 39, 124), (170, 63, 160), (255, 170, 89), (255, 237, 170) |
| `:coral` | (0, 0.1, 0.15), (1, 0.35, 0.3), (1, 0.85, 0.75) | (0, 89, 108), (255, 160, 149), (255, 237, 225) |

Alle deckend (a = 1). Ein anderes Keyword, oder eines, das der Prüfer nicht kennt, ist `E-TYP-09` (N42, W4); so fällt ein vergessenes Argument auf, wie die Vorgabe an NM unter K1 es will. Das Paket „Zeichnen und Raster“ (Pull Request 337, Frage [[NR-05]]) schlägt für ein unbekanntes `:blend` einen eigenen Code vor; ein gemeinsamer Code für „ein Keyword außerhalb seiner Menge“ wäre schöner und kann eine Folgerung jenes Pakets werden.

| Programm | ergibt |
| --- | --- |
| `(gradient-map 0.75 :coral)` | (1.0, 0.60000002, 0.52499998, 1.0) |
| `(gradient-map (/ 0.0 0.0) :fire)`, von Hand | (0, 0, 0, 1), die erste Farbe |
| `(gradient-map 0.5 :korall)` | `E-TYP-09` |
| `(let [g :fire] (gradient-map 0.5 g))` | (1.0, 0.35, 0.0, 1.0), wie mit `:fire` im Aufruf (W4) |
| `(let [c true] (gradient-map 0.5 (if c :fire :ocean)))` | `E-TYP-09` (W4) |

**P16 `paper-grain`.** Empfehlung: `(paper-grain img k)` dunkelt jeden Texel eines Bilds je nach einem feinen Rauschen ab, wie Papier, das die Farbe in seinen Tälern dünner annimmt (N45 bis N47). Der Faktor ist 1 − k·(1 − g)/2 mit g aus `noise2` an der Mitte des Texels, gemessen in Höhen des Bilds mal `:scale`: Auf den Höhen des Rauschens (g = 1) bleibt die Farbe, in den Tälern (g = −1) wird sie um den Anteil k dunkler. `a` bleibt, damit ein durchsichtiger Grund durchsichtig bleibt. In Höhen gemessen, ist das Korn auf einem Bild 16:9 rund und auf jeder Auflösung gleich grob; `:scale` 400 gibt auf 1080 Zeilen Zellen von rund 2,7 Pixeln. `k` zählt nur von 0 bis 1. Der Ort des Korns rundet einmal aus dem genauen Bruch, wie `p.uv` ([[RASTER-11]]). SZ-16 und 15-strich-leben schreiben `(paper-grain 0.15)` als letzten Schritt einer Kette: Die Täler werden um 15 % dunkler. Zweifel: Wie grob das Korn ist, sieht man. `:scale` 400 gibt auf 1080 Zeilen Zellen von 2,7 Pixeln und auf 2160 Zeilen von 5,4; 200 gäbe auf 1080 Zeilen Zellen von 5,4 Pixeln, 800 von 1,35. Bei k = 0.15 dunkelt das Korn höchstens um 15 %; ob man zwischen 300 und 600 einen Unterschied sieht, kann ich ohne Bild nicht sagen. Ebenso offen ist, ob das Korn in Höhen des Bilds gemessen werden soll, wie hier, oder in Texeln, dann wäre es auf jeder Auflösung gleich viele Pixel groß. Willst du für das Korn eine Karte, bekommst du eine (ADR-0079 Satz 5).

Beispiel auf einem weißen Bild von 2 × 2 Texeln mit `:scale 2.0`, also q = p.px + 0.5:

| Texel | q | g | Farbe nach `(paper-grain bild 0.5 :scale 2.0)` |
| --- | --- | --- | --- |
| (0, 0) | (0.5, 0.5) | 0.25 | (0.8125, 0.8125, 0.8125, 1.0) |
| (1, 0) | (1.5, 0.5) | −0.5 | (0.625, 0.625, 0.625, 1.0) |
| (0, 1) | (0.5, 1.5) | 0.0 | (0.75, 0.75, 0.75, 1.0) |
| (1, 1) | (1.5, 1.5) | −0.5 | (0.625, 0.625, 0.625, 1.0) |

Mit k = 0.15 ist der dunkelste Wert eines weißen Texels 0.85000002, der hellste 1.0.

**P17 Einzelheiten von `shift-hue`** (unter Karte 3 A). Empfehlung: k zählt als Anteil einer Umdrehung über `fract` (N39): `(shift-hue c 1.0)` ist `c`, `(shift-hue c -0.1)` ist `(shift-hue c 0.9)`. Bei gleichen größten Kanälen entscheidet die Folge r, g, b (N38), was am Ergebnis nichts ändert, weil die Formel an den Grenzen der Sechstel stetig ist. Kanäle über 1 (lineare Farbe heller als Weiß) und unter 0 dreht es ebenso. `(shift-hue (rgb 0.2 0.4 1.0) 0.1)`, ein Blau, wird (0.48000032, 0.19999999, 1.0, 1.0), ein Violett.

**P18 `fade` und `step` mit zwei Bedeutungen.** `kern.md` 10.4 gibt die Frage an NM: `fade` heißt in 15 eine Farbe, im alten 21 ein Schritt; `step` hat im alten Korpus zwei Bedeutungen. Empfehlung: `fade` ist die Farbe (P13), `step` die Kante (P9), wie `korpus/neu/` sie schreibt. Ein eigener Name verdeckt einen der Bibliothek, wo er gilt: „Ein Parameter eines `fn` oder `defop` verdeckt im Körper … einen Namen der Bibliothek“ ([[DEFOP-13]]). 24-delegates nennt einen Parameter `step` (Zeile 11) und ruft dort seine Funktion, ohne Fehler. Das alte 21 ist Archiv.

**P19 Stellen ohne reellen Wert.** Empfehlung: Wo eine Funktion an einer endlichen Stelle keinen reellen Wert hat, sagt ein Satz, was herauskommt, wie IEEE 754 es für diese Stellen nennt, aber ohne das Vorzeichen einer Null im Argument: `(atan2 0.0 0.0)` ist 0.0 (N17), `(atan2 y x)` mit `y` gleich 0.0 und `x` unter 0 ist `pi` (N48), `(pow x 0.0)` ist 1.0 (N49), `(pow 0.0 y)` mit `y` unter 0 ist Unendlich (N50), und `(log 0.0)` ist minus Unendlich (N51). Keine Antwort auf [[NR-77]] sagt das: Antwort 1 rundet den genauen Wert, und den gibt es hier nicht. Eine Null mit Vorzeichen zählt wie die ohne, wie `=` es sagt ([[NUM-17]]); darin weicht N48 von IEEE 754 ab, das für −0.0 dort −π gibt, und N50 ebenso, das für −0.0 und einen ungeraden ganzen Exponenten minus Unendlich gibt. Kein Programm in `korpus/neu/` trifft eine dieser Stellen, und man spürt sie nicht; ohne Satz müsste das Modell dort aber wählen (AGENTS.md Regel 5).

| Programm | ergibt |
| --- | --- |
| `(atan2 0.0 0.0)`, `(angle-of (vec2 0.0 0.0))` | 0.0 |
| `(atan2 0.0 -1.0)`, `(atan2 -0.0 -1.0)` | 3.1415927 (`pi`); nach IEEE 754 wäre das zweite −π |
| `(pow 0.0 0.0)`, `(pow 2.5 0.0)` | 1.0 |
| `(pow 0.0 -1.0)` | Unendlich; das Modell hält am Kasten `non-finite` an |
| `(log 0.0)` | minus Unendlich; ebenso |

## Folgerungen aus entschiedenem Text und den Empfehlungen

Sie brauchen keine Antwort, nur deine Bestätigung beim Merge.

- **Z1 Der Kasten `library` gibt 25 Halte in `korpus/neu/` frei.** An 8 kommt das Modell vorbei: `fade` und `paper-grain` in 15, `smoothstep` in 17 und 26, `limit-length` in 26, `luma` in SZ-04, `fbm` in SZ-05, `paper-grain` in SZ-16. An 14 hält es an [[NR-77]] an: `exp` in 04, 17 (zweimal), SZ-01 und SZ-02, `tan` in 18, `sin` und `cos` in 31 und SZ-12, `pow` in SZ-04-modul und SZ-05, `unit-circle` in 26 und SZ-03-modul. An 3 meldet es einen Fehler (siehe „Der Korpus unter den Empfehlungen“). Für jeden Namen, den kein Satz nennt, bleibt der Kasten. In SZ-05 kommt das Modell an `fbm` vorbei und meldet dann wohl `E-AUFRUF-01` an `(vec3 (* 3.0 p.uv) (* 0.1 t))` in Zeile 32: Im Delegate von `generate` zählt es `p.uv` als eine Komponente (`(generate (rel 1.0) (fn [p] (vec3 p.uv 0.5)))` gibt heute „vec3 hat 3 Komponenten, nicht 2“), obwohl [[LIB-31]] einen `Vec2` und eine Zahl erlaubt und `(vec3 (vec2 1.0 2.0) 0.5)` richtig rechnet. Das ist ein Fehler des Modells, kein Punkt dieses Pakets; ich schlage dafür ein eigenes Issue vor.
- **Z2 Die Beispiele von [[NR-77]] halten an [[NR-77]] an.** `(sin 25.486645)` und die Zelle mit `(exp -0.1)` stehen dort heute mit `open=library`; mit diesem Paket hält das Modell an der Frage selbst an, und der Absatz „Das Modell kennt keine Funktion der Bibliothek …“ sagt das. Die Frage bleibt offen.
- **Z3 Drei Beispiele nehmen einen anderen unbekannten Namen.** [[20-expressions]] zeigt mit `(fbm p)` im Delegate von `generate` und [[INCR-18]] mit `(for-each [x [1 2] :key x] (noise2 x))`, dass das Modell an einem Namen anhält, den es nicht kennt. Mit diesem Paket kennt es sie, und beide wären `E-TYP-09` (`p` ist dort der Texel, kein `Vec2`; `x` ist ein `Int`). Der Bau gibt ihnen einen Namen, den kein Paket bringen soll, etwa `no-such-op`, damit sie weiter zeigen, was sie zeigen. [[COLL-03]] zeigt mit `(sin (list 0.0 1.0))` den Fehler `E-TYP-06`, den die Regel selbst nennt; das Beispiel steht heute mit `open=library` und bekommt diesen Fehler.
- **Z4 Die drei Programme mit `smooth` in [[IFACE-03]] halten an [[NR-77]] an** statt am Kasten `library`, weil sie `exp` rufen. [[ADR-0088]] Z7 hat das so vorhergesagt.
- **Z5 [[CAM-06]] und [[DRAW-46]] bleiben, wie sie sind.** Ihr `tan` steht im Satz, nicht im Programm; das Modell hält dort weiter an [[NR-77]] an.
- **Z6 Die Texel-Operatoren dieses Pakets werden über Raster geliftet** ([[RASTER-30]], [[RASTER-31]]): `smoothstep`, `step`, `fade`, `shift-hue`, `luma`, `not=` und die Funktionen rechnen Texel für Texel, wenn sie Raster bekommen. Das Rauschen nimmt einen `Vec2` oder `Vec3` und einen `Int`, und das sind Texel-Typen; `(noise2 raster)` über ein Raster aus `Vec2` geht also auch. `gradient-map` nicht: Sein Keyword ist kein Texel-Typ ([[RASTER-31]]), und das Beispiel von RASTER-31 mit einem `String` hält am Kasten `raster-signatures` an. Wer einen Verlauf über ein Raster legen will, schreibt einen eigenen Operator über `Float`, wie `farbe` in SZ-09, der dann geliftet wird.
- **Z7 Die Seite von SZ-16 nennt für J2 dieses Paket und Geräte und Ausgänge** (W3). Was [[ADR-0094]] unter „Folgen“ sagt, bleibt als Text, wie er ist.
- **Z8 Ein Ort für die Kurzschrift `wrap01`.** 26-schwarm schreibt `(wrap01 (+ b.pos (* dt vel)))`; das ist `(fract …)` je Komponente ([[LIB-23]], [[LIB-33]]). Der Name bleibt am Kasten `library` (siehe „Die Grenze“), bis das Paket entscheidet, das die Welt umbrechen lässt.

## Der Korpus unter den Empfehlungen

Was sich an den Dateien in `korpus/neu/` ändert, wenn alle Empfehlungen gelten (Karten 1, 2, 3, 5 und 6 jeweils A, Karte 4 B). Ein Programm, das heute an einer Stelle anhält, kommt an ihr vorbei und hält an der nächsten an; das zählt hier nicht. Gezählt sind die neuen Fehler.

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/SZ-12-garten.fuga` | Zeile 50 `(pow 0.45 n)`, `n` ein `Int` | `E-TYP-09` (Karte 5 A) | `(pow 0.45 (float n))` |
| `neu/SZ-09-gpu-simulation.fuga` | Zeile 39 `(gradient-map … :korall)` | `E-TYP-09` (Karte 4 B) | `:coral` |
| `neu/24-delegates.fuga` | Zeile 52 `(noise2 :scale (+ 2.0 x) :seed y)` | `E-AUFRUF-01` an `noise2` (Karte 2 A) und `E-TYP-09` an `(+ 2.0 x)` (unter jeder Antwort, [[NUM-05]]) | den Ort ausschreiben: `(generate (rel 1.0) (fn [p] (gradient-map (* 0.5 (+ 1.0 (noise2 (* (+ 2.0 (float x)) p.uv) :seed y))) :sunset)))`, mit `(* 0.5 (+ 1.0 …))`, weil `noise2` von −1 bis 1 reicht |
| `neu/SZ-03-partikel-modul.fuga` | Zeile 54 `(gradient-map (/ t.alter t.leben) :fire)` | kein Fehler, aber neue Teilchen sind schwarz und sterbende weiß (Karte 6 A) | `(gradient-map (- 1.0 (/ t.alter t.leben)) :fire)`, damit sie weiß aufglühen und erkalten |

Unter Karte 4 A kommen SZ-03-modul Zeile 54 und 24 Zeile 52 mit `E-AUFRUF-01` dazu, unter C mit `E-TYP-07`, und SZ-09 schreibt statt `:coral` die Farben aus; unter Karte 5 B fällt die Zeile von SZ-12 weg; unter Karte 2 C fällt in 24 `E-AUFRUF-01` weg, `E-TYP-09` bleibt, und SZ-16 bekommt `E-AUFRUF-01` in Zeile 59; unter Karte 6 B fällt die Zeile von SZ-03 weg; unter Karte 1 B, C oder D kommt kein Fehler dazu, aber die Programme der Karte sehen und klingen anders.

Ich empfehle, dass der Bau die vier Zeilen so umschreibt, wie die Antworten es sagen. Im alten Korpus, der bleibt, wie er ist: `(gradient-map :fire x)` in 02 und 20b steht in der anderen Reihenfolge und wird `E-TYP-09`, sobald das Modell bis dorthin liest (die Einträge unter `expects`, [[ADR-0037]]).

Was in `korpus/neu/` an Namen der Nähe danach noch anhält, liegt außerhalb dieses Pakets: `rotate-uv` und `scale-uv` (SZ-04-modul), `wrap01` (26), `tonemap` (SZ-04), `pen-overlay` (SZ-16), die Operatoren mit Zustand (`smooth` in fünf Dateien, `rising` und `age` in SZ-05).

## Neue Codes

Keine. Ein falscher Typ ist `E-TYP-09`, ein falsches Argument `E-AUFRUF-01` ([[DEFOP-34]]), eine Sammlung, wo ein Element erwartet wird, `E-TYP-06` ([[COLL-03]]), ein Element, wo eine Sammlung erwartet wird, `E-TYP-07` ([[COLL-61]]), und ein Raster, das ein GPU-Körper anlegt, `E-GPU-04` ([[GPU-29]]).

## Nicht in diesem Paket

| Was | Wohin | Grund |
| --- | --- | --- |
| Text: `str`, `format`, `upper`, `lower`, `trim`, `graphemes`, `drop-last-grapheme`, `join` | Paket 2 „Text und Daten“ | Wie eine `Float` als Text aussieht, ist eine Frage für sich. |
| Maps, `get`, `entries`, `keys`, Paare, `second`, `sort-by`, `group-by`, `at` mit Randregel, `set-at`, `count`, `is-none` | Paket 2 | `kern.md` 5 und das Paket Sammlungen geben sie an NM. |
| `derive` mit `Lerp`, `Hash`, `Ord`, die Menge der ableitbaren Interfaces | Paket 2 | `kern.md` K5: „Die Menge und die Regel für diskrete Felder gehören zu NM.“ |
| `smooth`, `rising`, `falling`, `first?`, `age`, `changed?`, `became?`, `time-true`, `added`, `removed`, `history`, `:max-dt` | Paket 3 „Operatoren mit Zustand“ | Bibliothek auf `prev`; `kern.md` 4.4 Nr. 6 und K6. |
| `pen-overlay` | Paket Geräte und Ausgänge | W3 |
| `rotate-uv`, `scale-uv` | Paket Zeichnen oder Effekte | „Die Grenze“ |
| `wrap01` | das Paket, das die Welt umbrechen lässt | Z8 |
| `tonemap`, `shimmer`, `glow`, `trails` | Paket Effekte oder Ausgänge | Sie rechnen über Bilder und gehören zu dem, was ein Ausgang zeigt. |
| Formen mit Ersatzwert für NaN, `:nan-guard` | eigenes Paket | `kern.md` 10.3; `finite` gibt es schon ([[RASTER-37]]). |
| was die Funktionen an NaN und Unendlich als Argument geben | wenn das Modell sie bilden kann | W1 |
| die Funktionen je Komponente über Vektoren, `Vec4`, `.xy` | wenn ein Programm sie braucht | P3 |
| `curl`, `hsv`, OKLCh | wenn ein Programm sie braucht | Karte 3 nennt OKLCh und HSV auf den gezeigten Werten als Gegenantworten. |
| die Namen der Operatoren, die umlaufen sollen | später | ADR-0017; kein Programm schreibt einen. |
| `saw`, `svf-lowpass`, `midi->hz` und die anderen Namen des Klangs | Paket Klang | SZ-02 ruft `saw` und `svf-lowpass` aus der Bibliothek, neben `exp`; 18-klang ruft `midi->hz` neben `tan` und definiert `saw` und `svf-lowpass` selbst (Zeilen 22, 41). |
| `cross`, Quaternionen, `turn`, `Pose`, `ease` | Paket „Gemälde und Animation“ (seine Entscheidung soll ADR-0105 werden) | Dort beantwortet es [[NR-101]] und [[NR-102]] und nimmt `sin` und `cos` von hier. |
| Interfaces mit mehreren Typparametern | Paket Interfaces ([[NR-41]]) | W2 |
| welches Bit `sin`, `exp`, `pow` geben | [[NR-77]], nach Neujahr | W1 |

## Überschneidungen mit offenen Pull Requests

- Pull Request 337 (Zeichnen und Raster) bringt keinen Namen dieses Pakets. Sein Bau ändert [[67-rasters]] und [[77-draw]]; das Lifting der Texel-Operatoren (Z6) liegt in [[67-rasters]]. Für ein unbekanntes Keyword schlägt es einen eigenen Code vor (P15).
- Pull Request 343 (Kern-Rest) gibt `kern.md` 4.4 Nr. 6 an Paket 3, nicht an dieses.
- Das Paket „Gemälde und Animation“ (noch ohne Pull Request) braucht `sin` und `cos` und lädt nach 78-math. Sein Bau kommt nach diesem oder nimmt dessen Kapitel beim einzigen Mal, an dem er `main` hereinholt (AGENTS.md Regel 32).
- Pull Request 316 (Typen-Restcodes) bringt IFACE-15: `=` auf Typvariablen verlangt `Eq`; `not=` (N21) erbt das, weil es `=` ruft. Er ändert auch den Code, mit dem [[RASTER-31]] liftet; Z6 baut auf dem auf, der zuerst auf `main` ist.
- Pull Requests 321, 333, 334, 335 und 339 ändern Werkzeuge oder Beispiele, nicht die Namen hier.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0107) mit den Sätzen N1 bis N52 und jedem Punkt ohne Karte; ein neues Kapitel `78-math` mit den Regeln dieses Pakets (Präfix `MATH`); im Modell die Signaturen im Prüfer, die Tabelle aus W2 für `fbm` und `limit-length`, die Werte von `smoothstep`, `step`, `limit-length`, `not=`, dem Rauschen über `hash` aus [[75-identity]] und den Farboperatoren, das Anhalten an [[NR-77]] für die Funktionen wie in [[CAM-06]]; die Folgerungen Z1 bis Z8 in den Kapiteln, die sie nennen; die Zeilen in `korpus/neu/` aus „Der Korpus unter den Empfehlungen“. Eine Frage, die der Bau trifft, wird NR-120 und folgende, bis NR-129.

## Belege

- Halte je Datei: `python model/spec.py run` über jede Datei in `korpus/neu/`, an `main` c2fef68 am 22.12.2026, 28 Sekunden, und noch einmal an a08912d, mit denselben 25 Halten in 16 Dateien; die Zuordnung zu diesem Paket von Hand nach Namen. Das Skript liegt nicht im Repository.
- Zählungen der Aufrufe mit einem kleinen Leser für Klammern über `korpus/neu/*.fuga`, ohne Kommentare: `exp` 5 in 4 Dateien, `pow` 3 in 3, `smoothstep` 3 in 3, `gradient-map` 3 in 3, `sin` und `cos` je 2 in 2, `unit-circle` 2 in 2, `noise2` 2 in 2, `fade` 2 in 2, `paper-grain` 2 in 2, `tan`, `rotate`, `angle-of`, `limit-length`, `fbm`, `shift-hue`, `luma` je 1. `gradient-map` in allen Dateien `.fuga` des Korpus: 10 Aufrufe, 3 in `neu/` und 7 im alten Korpus (02, 06, 09, 20b, 23, 24, 27), alle mit einem Namen.
- Zahlen in binary32: nachgerechnet mit `struct` in Python (Runden auf binary32 nach jeder Rechnung), `hash` nach [[RAND-06]] (geprüft an dessen Beispielen `(hash 7 1)`, `(hash 1 7)`, `(hash 0.0)`). Korrekt gerundete Werte von `sin`, `cos`, `tan`, `atan2`, `exp`, `pow` mit `mpmath` auf 200 Bit, dann auf 24 Bit gerundet; das ist der Wert unter Antwort 1 von [[NR-77]], kein Code des Modells. Die Gegenantworten von Karte 3 (B, C und D) mit 64 Bit. Wie eine Farbe auf dem Bildschirm erscheint: kodiert nach sRGB mit 64 Bit, auf 0 bis 255 gerundet.
- Fehlercodes, die ein Satz nicht selbst nennt, am Modell an `main` nachgeprüft, an einem Operator, den es kennt: `(min :fire)` gibt `E-AUFRUF-01` vor dem Typ, `(min 0.5 :fire)` `E-TYP-09`, `(floor (list 1.0))` `E-TYP-06`, ein Keyword an einem Parameter `(List Color)` `E-TYP-07`, `(let [n 1] (sqrt n))` 1.0 und `(let [n (floor-int 2.5)] (sqrt n))` `E-TYP-09`.
- Dass `noise2` in [−1, 1] und `noise3` in [−1.5, 1.5] liegt: Die Schranke jeder Ecke ist ihr Gewicht mal der Summe der Beträge ihres Abstands; ihre Summe ist in der Mitte der Zelle am größten, 1 und 1.5, und wird dort erreicht, wenn alle Ecken zur Mitte zeigen. Nachgeprüft auf einem Gitter von 201 × 201 Punkten einer Zelle.
- Mittel und Streuung des Rauschens über 20 000 zufällige Orte zwischen −50 und 50: unter Karte 2 A −0.0016 (Streuung 0.31), unter B 0.498.

## Was danach passiert

Vor der ersten Karte hält eine frische Durchsicht jeden Punkt gegen den entschiedenen Text; was sie findet, kommt hierher, die Liste in den Pull Request.

Die Durchsicht ist gelaufen (22.12.2026, mit frischem Kontext, von einem Agenten, der dieses Dokument nicht geschrieben hat): 20 Einwände, 6 davon „must“, alle eingearbeitet; die Liste mit dem, was aus jedem wurde, steht im Pull Request. Die Zahlenwerte hat sie nachgerechnet und richtig gefunden. Was sich dadurch geändert hat: Karte 6 und W4 sind neu, ebenso P19 mit N48 bis N51 und der Satz N52; Karte 3 hat eine Antwort D und zeigt, wie der Bildschirm die Farben zeigt; die Codes unter Karte 4 und die Beispiele mit einem gebundenen `Int` stimmen jetzt; 24-delegates bekommt unter jeder Antwort `E-TYP-09`; `unit-circle` rechnet mit `(* tau u)`; `gradient-map` wird nicht über Raster geliftet; `paper-grain` in einem GPU-Körper ist nach [[GPU-29]] ein Fehler; P12 und P16 nennen einen Zweifel.

Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“. Was an [[NR-77]] hängt, rechnet das Modell erst, wenn [[NR-77]] beantwortet ist; der Bau muss darauf nicht warten.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Namen und Eigenschaften** (P1)

- N1: Die Namen, die dieser Teil der Bibliothek gibt, liegen in `core`.
- N2: Die Operatoren dieses Teils sind umgebungsfrei.
- N3: Kein Operator dieses Teils scheitert.
- N4: Die Operatoren dieses Teils außer `paper-grain` gehen auch in einem GPU-Körper.
- N5: Die Operatoren dieses Teils außer `paper-grain` weisen sich als klein aus.
- N52: Die Operatoren dieses Teils weisen sich als deterministisch aus.

**Zahlen und Winkel** (W1, Karte 1, Karte 5, P2 bis P5)

- N6: `pi` ist die `Float`, die π am nächsten liegt.
- N7: `tau` ist die `Float`, die 2π am nächsten liegt.
- N8 (Karte 1 A): `(sin x)`, `(cos x)` und `(tan x)` sind Sinus, Kosinus und Tangens der `Float` `x` im Bogenmaß, als `Float`. Unter C „in Umdrehungen“, unter D „in Grad“.
- N9 (Karte 1 A): `(asin x)`, `(acos x)` und `(atan x)` sind der Winkel im Bogenmaß, dessen Sinus, Kosinus und Tangens die `Float` `x` ist, bei `asin` und `atan` von −π/2 bis π/2, bei `acos` von 0 bis π. Unter C und D in deren Einheit.
- N10 (Karte 1 A): `(atan2 y x)` ist der Winkel im Bogenmaß von der positiven x-Achse zum Punkt (x, y), größer als −π und höchstens π. Unter C und D in deren Einheit.
- N11: `(exp x)` ist e hoch `x`, für eine `Float` `x`, als `Float`.
- N12: `(log x)` ist der natürliche Logarithmus der `Float` `x`, als `Float`.
- N13 (Karte 5 A): `(pow x y)` ist `x` hoch `y`, für zwei `Float`, als `Float`. Unter B kommt der Satz aus Karte 5 dazu.
- N14: Außerhalb ihres Bereichs ist das Ergebnis NaN: bei `asin` und `acos` außerhalb von −1 bis 1, bei `log` unter 0 und bei `pow` mit einer negativen Basis und einem Exponenten, der keine ganze Zahl ist.

**Stellen ohne reellen Wert** (P19)

- N48: `(atan2 y x)` ist `pi`, wenn `y` gleich 0.0 und `x` kleiner als 0.0 ist.
- N49: `(pow x y)` ist 1.0, wenn `y` gleich 0.0 ist.
- N50: `(pow x y)` ist Unendlich, wenn `x` gleich 0.0 und `y` kleiner als 0.0 ist.
- N51: `(log x)` ist minus Unendlich, wenn `x` gleich 0.0 ist.

**Vektoren** (Karte 1, W2, P5 bis P8)

- N15 (Karte 1 A): `(unit-circle u)` ist `(vec2 (cos w) (sin w))` mit w gleich `(* tau u)`, für eine `Float` `u` als Anteil einer Umdrehung. Unter B, C und D ist w gleich `u`, in deren Einheit.
- N16: `(angle-of v)` ist `(atan2 v.y v.x)` des `Vec2` `v`.
- N17 (P19): `(atan2 y x)` ist 0.0, wenn `y` und `x` beide gleich 0.0 sind.
- N18 (Karte 1 A): `(rotate v a)` dreht den `Vec2` `v` um den Winkel `a` im Bogenmaß von der x-Achse zur y-Achse, zu x·cos a − y·sin a und x·sin a + y·cos a, jedes Produkt und jede Summe einzeln gerundet. Unter C und D in deren Einheit.
- N19: `(limit-length v m)` ist für einen `Vec2` oder `Vec3` `v` gleich `v`, wenn `(length v)` nicht größer als `m` ist, und sonst `(* (normalize v) m)`.
- N20: Ist `m` kleiner als 0, rechnet `limit-length` mit 0.
- N21: `(not= a b)` ist `(not (= a b))`.

**Kanten** (P9)

- N22: `(smoothstep a b x)` ist `(* (* t t) (- 3.0 (* 2.0 t)))` mit `t` gleich `(clamp (/ (- x a) (- b a)) 0.0 1.0)`, für drei `Float`.
- N23: Sind `a` und `b` gleich, ist `(smoothstep a b x)` gleich `(step a x)`.
- N24: `(step e x)` ist 1.0, wenn `(<= e x)` gilt, und sonst 0.0, für zwei `Float`.

**Rauschen** (Karte 2, P10 bis P12)

- N25 (Karte 2 A): `(noise2 p)` nimmt einen `Vec2`, `(noise3 p)` einen `Vec3`, und beide geben eine `Float`. Unter C ersetzt ein Satz über ein Raster N25 bis N32.
- N26: `noise2`, `noise3` und `fbm` nehmen `:seed`, einen `Int`, ohne Angabe 0.
- N27: Die Ecken um `p` sind die Punkte, deren Komponenten `(floor c)` oder `(+ (floor c) 1.0)` zur Komponente `c` von `p` sind, und `f` ist `(fract p)`.
- N28 (Karte 2 A): Zu einer Ecke E gibt h = `(hash seed E.x E.y)`, bei `noise3` mit `E.z` dahinter, die Richtung g, deren Komponente −1 ist, wenn ihr Bit von h gesetzt ist, und sonst 1: Bit 31 für x, Bit 30 für y, Bit 29 für z. Unter B: „Der Wert einer Ecke E ist `(hash-float seed E.x E.y)`, bei `noise3` mit `E.z` dahinter.“
- N29 (Karte 2 A): Der Wert einer Ecke E ist die Summe von g·d über die Komponenten, mit d = f − (E − `(floor p)`), von x an addiert, jede Summe gerundet. Unter B fällt der Satz weg.
- N30: Zwischen den Ecken wird nach [[FADE-18]] gemischt, erst in x, dann in y, bei `noise3` zuletzt in z, jeweils mit dem Gewicht s der Komponente von `f`, s(t) = `(* (* (* t t) t) (+ (* t (- (* t 6.0) 15.0)) 10.0))`.
- N31: `noise3` teilt das Ergebnis durch 1.5. Unter Karte 2 B fällt der Satz weg.
- N32 (Karte 2 A): `noise2` und `noise3` begrenzen das Ergebnis mit `(clamp r -1.0 1.0)`. Unter B mit `(clamp r 0.0 1.0)`.
- N33: `(fbm p)` ist mit `noise2` über einen `Vec2` und mit `noise3` über einen `Vec3` die Summe von 0.5^k mal dem Rauschen an `p`·2^k mit dem Seed seed + k für k von 0 bis n − 1, von k = 0 an addiert, geteilt durch die Summe der 0.5^k und begrenzt wie in N32.
- N34: `:octaves` ist ein `Int`, ohne Angabe 5, und gibt n; eines unter 1 zählt als 1, eines über 12 als 12.

**Farbe** (Karte 3, Karte 4, P13 bis P17)

- N35: `(fade c k)` ist `(* (clamp k 0.0 1.0) c)`.
- N36 (Karte 3 A): `(shift-hue c k)` dreht den Farbton der gespeicherten Kanäle r, g, b der Farbe `c` um k Umdrehungen im Sechseck des Modells HSV und lässt `a`. Unter Karte 1 B „um den Winkel k im Bogenmaß“, unter Karte 1 D „um den Winkel k in Grad“; unter Karte 3 B, C und D nach deren Sätzen.
- N37 (Karte 3 A): Mit M = `(max (max r g) b)`, m = `(min (min r g) b)` und C = M − m ist `(shift-hue c k)` gleich `c`, wenn C 0 ist.
- N38 (Karte 3 A): Der Farbton H ist (g − b)/C, plus 6, wenn das kleiner als 0 ist, wenn M gleich r ist; sonst (b − r)/C + 2, wenn M gleich g ist; sonst (r − g)/C + 4.
- N39 (Karte 3 A): Der neue Farbton H′ ist H + 6·`(fract k)`, weniger 6, wenn das 6 oder mehr ist. Unter Karte 1 B H + 6·`(fract (/ k tau))`, unter Karte 1 D H + 6·`(fract (/ k 360.0))`, jede Rechnung einzeln gerundet.
- N40 (Karte 3 A): Der Kanal mit der Zahl n, 5 für r, 3 für g und 1 für b, ist M − C·`(clamp (min q (- 4.0 q)) 0.0 1.0)`, mit q = n + H′, weniger 6, wenn das 6 oder mehr ist.
- N41: `(luma c)` ist 0.2126·r + 0.7152·g + 0.0722·b der gespeicherten Kanäle, von links addiert, jedes Produkt und jede Summe einzeln gerundet.
- N42 (Karte 4 B, W4): `(gradient-map x name)` nimmt eine `Float` und eines der Keywords `:fire`, `:ocean`, `:sunset` und `:coral`, im Aufruf geschrieben oder als Wert eines Namens, den ein `let` an ein solches Keyword bindet; jedes andere Argument dort ist `E-TYP-09`. Unter A: „`(gradient-map x c₀ c₁ …)` nimmt eine `Float` und zwei oder mehr Farben.“ Unter C: „… eine `Float` und eine `(List Color)` mit zwei oder mehr Farben.“
- N43 (Karte 4 B, Karte 6 A): Die Verläufe `:fire`, `:ocean`, `:sunset` und `:coral` haben die deckenden Farben aus P15 in ihrer Folge, von x = 0 an. Unter Karte 6 B läuft `:fire` in umgekehrter Folge, unter Karte 6 C stehen deine Farben da; unter Karte 4 A und C fällt der Satz weg.
- N44: Mit den n Farben c₀ bis cₙ₋₁ und s = `(* (clamp x 0.0 1.0) (float (- n 1)))` ist `(gradient-map x …)` gleich `(lerp cᵢ cᵢ₊₁ (- s (float i)))`, mit i der größten ganzen Zahl nicht über s, höchstens n − 2.
- N45: `(paper-grain img k)` nimmt eine `(Texture Color)` und eine `Float` und gibt eine `(Texture Color)` derselben Größe.
- N46: In jedem Texel bleibt `a`, und r, g und b werden mit `(- 1.0 (* k (* 0.5 (- 1.0 g))))` multipliziert, mit `k` auf 0 bis 1 begrenzt und g gleich `(noise2 q)`.
- N47: q ist je Komponente (p.px + 0.5)·s/H, aus dem genauen Bruch einmal gerundet, mit H der Höhe des Rasters in Texeln und s dem Wert von `:scale`, ohne Angabe 400.

## Nachtrag vom 22.12.2026, 14:35 UTC: die Karten

Johannes hat am 22.12.2026 um 14:04:23 UTC im Projekt-Chat „Ja“ dazu gesagt, dass die Karten kommen. Sie kamen eine nach der anderen; vor jeder Wahl stand in diesem Dokument noch kein Nachtrag. Seine Antworten, jede durch Tippen auf der Karte:

| Karte | Antwort | Zeit (UTC) | Empfehlung |
| --- | --- | --- | --- |
| 1 Einheit der Winkel | „A: Bogenmaß, Kreis in Umdrehungen“ | 14:06:01 | A, gefolgt |
| 2 `noise2` | zuerst „B: Wertrauschen, 0 bis 1“ (14:06:58); dann schrieb er um 14:07:43 im Projekt-Chat „Karte 2 nochmal“, und die Karte kam ein zweites Mal, mit denselben drei Antworten und in einfacheren Worten dazu, was die Striche in SZ-16 unter jeder tun; dort „A: Gradientenrauschen, -1 bis 1“ | 14:12:39 | A, gefolgt; die zweite Wahl ersetzt die erste |
| 3 `shift-hue` | „A: HSV auf den linearen Kanälen“ | 14:13:14 | A, gefolgt |
| 4 `gradient-map` | „A: Farben als Argumente“ | 14:14:55 | B; er hat anders gewählt |
| 5 `pow` mit `Int` | „A: nur Float“ | 14:29:38 | A, gefolgt |
| 6 Farben und Richtung der Verläufe | nicht gesendet: Sie fragte nur unter Karte 4 B | | |

Was Karte 4 A gegenüber dem Text bis hier ändert; alles andere bleibt, wie es steht, weil die übrigen Karten wie empfohlen ausgingen.

- **N42** lautet, wie unter Karte 4 A angegeben: „`(gradient-map x c₀ c₁ …)` nimmt eine `Float` und zwei oder mehr Farben.“ Das ist ein Operator mit einer festen Stelle vorn und beliebig vielen am Ende, ohne benannte Parameter, wie `kern.md` K1 Regel 3 ihn zulässt. Mit nur einer Farbe ist es `E-AUFRUF-01`, wie `(+ 1)` nach [[LIB-03]]; das Keyword eines Verlaufs an der Stelle einer Farbe, etwa `(gradient-map 0.5 :fire :ocean)`, ist `E-TYP-09`.
- **N43** fällt weg; seine Nummer bleibt frei. **N44** bleibt und rechnet mit den Farben des Aufrufs.
- **W4** fällt weg: Es gibt keinen Namen eines Verlaufs mehr, den der Prüfer kennen müsste, und damit auch keine Verengung von `kern.md` K1 Regel 2.
- **P15** gilt ohne die Verläufe der Bibliothek: Die Farben stehen in gleichen Abständen, `x` wird auf 0 bis 1 begrenzt, ein NaN gibt die erste Farbe, und zwischen zwei Farben mischt `lerp` nach [[LIB-40]]. Die Tabelle der vier Verläufe ist kein Satz mehr; sie bleibt als Vorschlag für die Farben, die SZ-03, SZ-09 und 24 nun ausschreiben. Der Gedanke eines gemeinsamen Codes für „ein Keyword außerhalb seiner Menge“ betrifft dieses Paket nicht mehr.
- Die Beispiele aus P15 werden:

| Programm | ergibt |
| --- | --- |
| `(gradient-map 0.5 (rgb 0 0 0) (rgb 1 1 1))` | (0.5, 0.5, 0.5, 1.0) |
| `(gradient-map 0.75 (rgb 0.0 0.1 0.15) (rgb 1.0 0.35 0.3) (rgb 1.0 0.85 0.75))`, die Farben von `:coral` | (1.0, 0.60000002, 0.52499998, 1.0) |
| `(gradient-map (/ 0.0 0.0) (rgb 0 0 0) (rgb 1 1 1))`, von Hand | (0, 0, 0, 1), die erste Farbe |
| `(gradient-map 2.0 (rgb 0 0 0) (rgb 1 1 1))`, außerhalb | (1.0, 1.0, 1.0, 1.0), die letzte Farbe |
| `(gradient-map 0.5 (rgb 1 0 0))` | `E-AUFRUF-01`, eine Farbe zu wenig |
| `(gradient-map 0.5 :fire)` | `E-AUFRUF-01`: Die Zahl der Argumente prüft der Prüfer vor ihren Typen |
| `(gradient-map 0.5 (list (rgb 0 0 0) (rgb 1 1 1)))` | `E-AUFRUF-01`, wie unter Karte 4 |

- **Der Korpus.** In der Tabelle „Der Korpus unter den Empfehlungen“ gilt für die drei Aufrufe in `korpus/neu/`: Jeder bekommt `E-AUFRUF-01` und schreibt seine Farben aus. Vorschläge, aus der Tabelle in P15:
  - `neu/SZ-03-partikel-modul.fuga` Zeile 54: `(gradient-map (/ t.alter t.leben) (rgb 1 1 1) (rgb 1 0.9 0.2) (rgb 1 0.35 0) (rgb 0.5 0 0) (rgb 0 0 0))`. So glühen neue Teilchen weiß und erkalten zu Schwarz, wie der Text es meint; die Zeile zu Karte 6 A, `(- 1.0 …)`, entfällt.
  - `neu/SZ-09-gpu-simulation.fuga` Zeile 39: `(gradient-map (clamp (* 3.0 b) 0.0 1.0) (rgb 0.0 0.1 0.15) (rgb 1.0 0.35 0.3) (rgb 1.0 0.85 0.75))` statt `:korall`.
  - `neu/24-delegates.fuga` Zeile 52: im Vorschlag zu Karte 2 statt `:sunset` die Farben `(rgb 0.05 0.02 0.2) (rgb 0.4 0.05 0.35) (rgb 1 0.4 0.1) (rgb 1 0.85 0.4)`; `E-AUFRUF-01` an `noise2` und `E-TYP-09` an `(+ 2.0 x)` bleiben, wie sie dort stehen.
  - Im alten Korpus, der bleibt, wie er ist, bekommen alle sieben Aufrufe `E-AUFRUF-01`, sobald das Modell bis dorthin liest, auch `(gradient-map :fire x)` in 02 und 20b.
- **Einleitung und Einteilung.** Wo oben „sechs Punkte bekommen eine Karte“ steht: Fünf Karten gingen hinaus, die sechste fragte nur unter Karte 4 B.

Gebaut wird erst auf sein Wort: Sein „Ja“ galt den Karten. Der Bau kommt in diesen Pull Request, wie „Was danach passiert“ es sagt, mit der Entscheidung ADR-0107.

## Nachtrag vom 22.12.2026, 15:10 UTC: zwei Berichtigungen

- **Die Uhrzeit des Nachtrags davor.** Seine Überschrift sagt „14:35 UTC“. Er wurde um 14:30 UTC geschrieben und um 14:31:39 UTC festgeschrieben (Commit c4f7fa0), also vor Johannes' Nachricht zum Bau. Seine Aussagen ändern sich nicht.
- **Z6 und `gradient-map`.** Z6 nimmt `gradient-map` von den Texel-Operatoren aus, weil sein Keyword kein Texel-Typ ist. Mit Karte 4 A gibt es kein Keyword mehr: Seine Argumente sind eine `Float` und Farben, alle von fester Größe aus Zahlen. Nach [[RASTER-31]] ist es damit ein Texel-Operator wie `fade` und `shift-hue`, und `(gradient-map raster c₀ c₁)` über ein Raster aus `Float` rechnet Texel für Texel ([[RASTER-30]]). Kein neuer Satz kommt dazu. Dass das Modell diese Namen über Rastern rechnet, bringt nicht dieses Paket, sondern „Rechnen mit Bildern“ (Issue #361); bis dahin hält es dort am Kasten `library` an, wie an den Namen aus Teil 1.

Gebaut wird auf Johannes' Nachricht „Alles drei“ vom 22.12.2026, 14:34:31 UTC, im Projekt-Chat.
