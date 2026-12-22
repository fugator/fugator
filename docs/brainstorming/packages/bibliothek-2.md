# Bibliothek Teil 2, Rechnen und Farbe: Fragen zum Entscheiden

Paket Bibliothek Teil 2, Rechnen und Farbe, [Issue #344](https://github.com/fugator/fugator/issues/344). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei c2fef68. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Teil 1 der Bibliothek ([[ADR-0088]]) hat die Grundrechenarten, Vektoren, Farben, `Option`, Listen und die Zeit gebracht und einen Teil 2 versprochen (`packages/bibliothek-1.md`, „Die Grenze zwischen Teil 1 und Teil 2“ und „Nicht in diesem Paket“). Dieser zweite Teil ist zu groß für ein Paket; ich habe ihn in drei geteilt, und dies ist das erste:

1. **Rechnen und Farbe** (dieses Paket): `pi`, `tau`, die Winkelfunktionen, `exp`, `log`, `pow`, `smoothstep`, `step`, `unit-circle`, `angle-of`, `rotate`, `limit-length`, `not=`, das Rauschen `noise2`, `noise3`, `fbm` und die Farboperatoren `fade`, `shift-hue`, `luma`, `gradient-map`, `paper-grain`.
2. **Text und Daten**: `str`, `format`, `upper`, `trim`, `graphemes`, `join`, Maps mit `get`, `entries`, `keys`, Paare, `sort-by`, `group-by`, `at` mit seiner Randregel, `set-at`, `count`, `is-none`, `derive` mit `Lerp`, `Hash`, `Ord`.
3. **Operatoren mit Zustand**: `smooth`, `rising`, `falling`, `first?`, `age`, `changed?`, `became?`, `time-true`, `added`, `removed`, `history` und mit ihnen alles von `kern.md` 4.4 Nr. 6 (abgesprochen mit dem Paket „Kern-Rest“, ADR-0106).

So geschnitten hat es der Koordinator, nicht du; der Schnitt betrifft nur, wie die Vorbereitung aufgeteilt ist, und lässt sich anders machen. Dieses Paket kommt zuerst, weil SZ-16 es braucht: [[ADR-0094]] unter „Folgen“: „SZ-16 erreicht J2, wenn Bibliothek Teil 2 `paper-grain`, `smoothstep`, `noise2`, `shift-hue`, `fade` und `pen-overlay` bringt“. Fünf dieser sechs Namen bringt es; `pen-overlay` liest ein Gerät und gehört nach dem Dokument von ADR-0094 selbst zum Paket Geräte und Ausgänge (W3).

**Stand.** `python model/spec.py run` über die 30 Dateien in `korpus/neu/` (an `main` c2fef68, 28 Sekunden): 25-mal hält das Modell am Kasten `library` an einem Namen dieses Pakets an, in 17 Dateien. Unter den Empfehlungen kommt es an 8 dieser Stellen vorbei (die Rechnung ist bestimmt), an 14 hält es an [[NR-77]] an, weil der Wert dort an den Bits von `sin`, `exp` oder `pow` hängt, und an 3 Stellen schreibt ein Programm etwas, das die Empfehlung zum Fehler macht (siehe „Der Korpus unter den Empfehlungen“).

**Der Maßstab.** SZ-16 (Malen mit dem Tablett) hält heute an 13 Stellen an. Eine davon ist `paper-grain` in Zeile 63; der Prüfer meldet nur die äußerste Form, dahinter stehen `smoothstep` (Zeile 58), `noise2` (59), `shift-hue` und `fade` (61, 62). Unter den Empfehlungen rechnet das Modell die Zeilen 56 bis 63 ganz, ohne [[NR-77]]: Keiner dieser fünf Namen braucht `sin` oder `exp`, wenn `shift-hue` nach Karte 3 A rechnet. Es bleiben 12 Halte, keiner davon in diesem Paket: `Venue`, die Angaben des Geräts `huion`, die beiden `output`, `pen-overlay` (W3), `Presets`, `Cues`, `Bindings`, die Typen `PenSample` und `PenEvent`, der Fall `Committed` und die Rate von `[0 1]` in Zeile 27.

**So liest du es.** Fünf Punkte bekommen eine Karte, weil ein Programm aus `korpus/neu/` unter der einen Antwort einen Fehler bekommt und unter der anderen nicht, oder anders aussieht (ADR-0079 Satz 1): in welcher Einheit Winkel stehen (Karte 1), was `noise2` gibt (Karte 2), wie `shift-hue` den Farbton dreht (Karte 3), wie `gradient-map` seine Farben bekommt (Karte 4) und ob `pow` einen `Int` als Exponenten nimmt (Karte 5). Die Wurzeln und Konflikte W1 bis W3 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P1 bis P18 und die Folgerungen Z1 bis Z8 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln mit ihren Sätzen (ADR-0047 Satz 4). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N47; die Beispiele stehen bei den Punkten. Ich habe die Werte von Hand aus den Sätzen gerechnet und Zahlen in binary32 mit einem kleinen Rechner nachgeprüft (unter „Belege“); Code trägt keine Datei. Ein Vektor steht als `(1.5, 2.0)`, eine Farbe als `(r, g, b, a)` mit den gespeicherten, also vormultiplizierten Werten ([[LIB-42]]).

**Was an NR-77 hängt.** Welche Bits `sin`, `exp`, `pow` und die anderen Funktionen auf der CPU geben, ist die offene Frage [[NR-77]]; sie wartet auf Messungen nach Neujahr. Dieses Paket beantwortet sie nicht und braucht sie nicht für seine Sätze: Die Sätze sagen, welche Funktion es ist, was sie nimmt und gibt, in welcher Einheit und wo ihr Bereich endet. Das Modell prüft die Typen und hält am Wert an, wie heute schon [[CAM-06]] an `tan` (W1). Wo eine Tabelle einen Wert einer solchen Funktion zeigt, ist es der korrekt gerundete, also der unter Antwort 1 von [[NR-77]]; das steht jeweils dabei. Alles andere in diesem Paket, darunter das Rauschen und alle Farboperatoren, ist eine Rechnung aus Grundrechenarten und `hash` und ohne [[NR-77]] bestimmt.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Jeder Satz dieses Pakets, der nicht an [[NR-77]] hängt, sagt deshalb, in welcher Reihenfolge gerundet wird. Keiner der Operatoren hat Zustand oder eine Wirkung; sie sind rein und umgebungsfrei (N2), und die Gesetze [[ZS-20]] bis [[ZS-24]] gelten für sie wie für `+`. Das Rauschen ist ein Wert nur seiner Argumente, wie `hash` ([[RAND-05]]): dasselbe `p` gibt in jedem Tick und an jeder Stelle dasselbe. [[ZS-19]] berührt das Paket nicht. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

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
| Text, Maps, Paare, `sort-by`, `group-by`, `get`, `at`, `set-at`, `first?`, `is-none`, `derive` mit `Lerp` | Paket 2 „Text und Daten“ | |
| Operatoren mit Zustand: `smooth`, `rising`, `falling`, `age`, `changed?`, `history` | Paket 3 „Operatoren mit Zustand“ | |

Dazu kommt aus `korpus/neu/`, was dort neben diesen Namen steht: `angle-of` und `limit-length` (26-schwarm), `noise3` (für `fbm` über `Vec3`, SZ-05), `paper-grain` (SZ-16, 15). Nicht hierher gehört `pen-overlay` (W3), ebenso wenig `wrap01` aus 26-schwarm: Es ist `(fract v)` je Komponente, das [[LIB-23]] und [[LIB-33]] schon geben; ein zweiter Name dafür hängt daran, wie die Welt der Kamera ohne Angabe umbricht, und die hat ihre Mitte bei (0, 0) ([[ADR-0094]] Z5), nicht bei (0.5, 0.5).

Mit den Threads der anderen Pakete ist abgesprochen: Das Paket „Gemälde und Animation“ (ADR-0105, Kapitel 79-poses und 81-animation) nimmt `sin` und `cos` aus diesem Paket für seine Drehungen; deshalb heißt das Kapitel hier 78-math, denn das Modell lädt die Kapitel nach ihrem Namen. Das Paket „Kern-Rest“ (Pull Request 343) gibt `kern.md` 4.4 Nr. 6 ganz an Paket 3. Das Paket „Zeichnen und Raster“ (Pull Request 337) bringt keinen dieser Namen.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt nur, wenn seine Antwort beim Schreiben oder auf der Bühne zu spüren ist (ADR-0079 Satz 1): an einem Programm aus `korpus/neu/` oder eines Szenarios. Der alte Korpus ist Archiv (`plan-durchsicht-2026-12-15.md` 1.4); was er unter einer Antwort bekommt, macht keine Karte. Die fünf Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist. Karte 1 kommt zuerst, weil Karte 3 in ihrer Einheit rechnet.

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | In welcher Einheit stehen Winkel? | SZ-12 dreht die Schildkröte um `dreh` = 0.42 (Zeilen 39, 40, 50); 26-schwarm `(unit-circle (random i))` (Zeile 23); SZ-16 `(shift-hue (control hue))` mit `:range [0 1]` (Zeilen 28, 61) | A: alle Stellen wie gedacht. B (Bogenmaß überall): 26 und SZ-03 streuen nur in einen Fächer von 57°, SZ-16 dreht den Farbton höchstens um 57°. C (Umdrehungen überall): SZ-12 knickt um 151°, 18-klang filtert bei 6,3 kHz statt 1 kHz. D (Grad): SZ-12 wächst fast gerade, 18-klang filtert bei 17 Hz | [[CAM-04]] (`:fov` in Grad); [[TIME-12]] (`cycle` von 0 bis unter 1) |
| 2 | Was gibt `noise2`? | SZ-16 Zeile 59: `:offset (fn [s p u] (* 0.02 (control wobble) (noise2 (+ (* p 4.0) t))))`; 24-delegates Zeile 52 `(noise2 :scale (+ 2.0 x) :seed y)` | A: Der Strich zittert nach beiden Seiten, im Mittel auf seiner Linie; 24 bekommt `E-AUFRUF-01`. B: Der Strich rückt im Mittel um 0.008 zur Seite; 24 ebenso `E-AUFRUF-01`. C: 24 läuft; SZ-16 bekommt `E-AUFRUF-01` in Zeile 59 | [[DRAW-59]] (`:offset` gibt eine `Float`); [[DEFOP-34]]; [[RAND-06]] |
| 3 | Wie dreht `shift-hue` den Farbton? | SZ-16 Zeile 61 mit dem Preset `storm` (`hue 0.1`, Zeile 70), die Malerin wählt die Farbe (`:owner :painter`, Zeile 30) | A: Rot wird Orange (1, 0.6, 0); ohne [[NR-77]] bestimmt. B: Rot wird (0.87, 0.40, −0.28), ein Kanal unter null; hängt an [[NR-77]]. C: Rot bleibt fast Rot, (0.82, 0.08, −0.10); hängt an [[NR-77]]. Weiß bleibt unter allen Weiß | [[RASTER-53]]; [[LIB-42]] |
| 4 | Wie bekommt `gradient-map` seine Farben? | SZ-03-partikel-modul Zeile 54 `(gradient-map (/ t.alter t.leben) :fire)`, SZ-09 Zeile 39 `:korall`, 24-delegates Zeile 52 `:sunset`; im alten Korpus elfmal so | A (Farben als Argumente): alle drei bekommen `E-TYP-09` und schreiben die Farben aus. B (benannte Verläufe, Empfehlung): SZ-03 und 24 wie geschrieben, SZ-09 schreibt `:coral`. C (eine Liste): alle drei `E-TYP-09`; in einem GPU-Körper hält eine Liste im Text an [[NR-54]] an | `kern.md` K1 Regel 2 und 3; die Vorgabe an NM unter K1; [[GPU-42]] |
| 5 | Nimmt `pow` einen `Int` als Exponenten? | SZ-12 Zeile 50 `(* 0.16 (pow 0.45 n))` mit `n` aus `(min 4 (floor-int …))` | A: SZ-12 bekommt `E-TYP-09` und schreibt `(pow 0.45 (float n))`. B: SZ-12 wie geschrieben, und `(pow 0.45 n)` ist ohne [[NR-77]] bestimmt | [[NUM-05]]; `kern.md` K1 Regel 4 |

Ohne Karte bleiben die Wurzeln und Konflikte (eigener Abschnitt), die kleinen Fragen und die Folgerungen. Bei jedem dieser Punkte gibt kein Programm aus `korpus/neu/` und keines eines Szenarios unter einer anderen Antwort, die entschiedener Text zulässt, einen anderen Wert oder einen anderen Fehler; wo eine andere Antwort nur im letzten Bit einer Zahl etwas ändert, zählt das nicht (ADR-0079 Satz 2). Wo ein Punkt knapp daran vorbeigeht, sagt er es (P9, P13).

| Punkt | Empfehlung, kurz | warum ohne Karte |
| --- | --- | --- |
| W1 | Die Sätze sagen Funktion, Typen, Einheit und Bereich; welches Bit herauskommt, bleibt bei [[NR-77]], und dort hält das Modell an | Wurzel. Sie entscheidet nichts, was ein Programm sieht: Jede Antwort auf [[NR-77]] gibt dieselbe Funktion, nur anders gerundet. |
| W2 | `fbm` und `limit-length` gehen über `Vec2` und `Vec3` durch die Tabelle der Bibliothek, wie `length` | Konflikt mit `kern.md` K1 Regel 4, den [[ADR-0088]] W2 schon so gelöst hat. |
| W3 | `pen-overlay` gehört zum Paket Geräte und Ausgänge | Konflikt mit [[ADR-0094]] unter „Folgen“. Kein Programm wird anders, nur ein anderes Paket bringt den Namen. |
| P1 bis P18 | siehe „Kleine Fragen“ | Für jede steht dort, welches Programm sie berührt und warum keines anders wird. |
| Z1 bis Z8 | siehe „Folgerungen“ | Sie folgen aus entschiedenem Text oder aus den Empfehlungen. |

## Was schon gilt

Wörtlich, mit Ort. Darauf stehen die Empfehlungen.

- Parameter (`kern.md` K1, entschieden am 01.12.2026). Regel 2: „Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge. Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`).“ Regel 3: „Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.“ Regel 4: „Ergänzung: Es gibt keine Überladung nach der Anzahl der Argumente. Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces. (Ohne diese Regel wäre Regel 2 nicht eindeutig.)“ Regel 5: „`|>` setzt in den ersten positionellen Parameter ein.“ Regel 6: „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert“. Darunter: „Vorgabe an NM: Ein Parameter, der ein Keyword erwartet, nennt die erlaubte Menge, damit ein vergessenes Argument auffällt.“
- Gleiche Namen (`kern.md` 10.4, „Für das Nachziehen des Korpus“): „Gleiche Namen mit zwei Bedeutungen: `fade` (Farbe in `15`, Schritt in `21`), `step`, `bloom` (Bibliothek in `02`, eigener Operator in `27`): NH, NI, NM.“ und „`(gradient-map :fire x)` in `02` und `20b` gegen `(gradient-map x :ocean)` in `23`, `24` und in den Ketten von `06`, `09`, `27`: zwei Reihenfolgen (K1 Regel 5).“
- Zahlen ([[ADR-0017]]). [[NUM-05]]: „Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.“ [[NUM-08]]: „Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.“ [[NUM-11]]: „Auf der CPU rechnen die Grundrechenarten mit `Float` nach IEEE 754 in binary32, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.“ Aus dem Text von ADR-0017, zitiert aus `ne-abschluss.md` 6.5: „Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754. Nichts scheitert an ihnen.“
- Scheitern (`ne-abschluss.md` 3, NE3 Nr. 1, entschieden): „Operatoren, die scheitern können, tragen ein Ausrufezeichen (`at!`, `last!` im Korpus); native Operatoren können scheitern, wenn sie es nicht ausschließen.“
- Teil 1 der Bibliothek ([[ADR-0088]]). [[LIB-14]]: „`(min a b)` ist `b`, wenn `(< b a)` gilt oder `a` NaN ist, und sonst `a`.“ [[LIB-15]] ebenso für `max`. [[LIB-16]]: „`(clamp x lo hi)` ist `(min (max x lo) hi)`.“ [[LIB-20]]: „`(sqrt x)` ist die Quadratwurzel der `Float` `x` nach IEEE 754 in binary32, korrekt gerundet.“ [[LIB-21]]: „`floor`, `ceil` und `round` geben zu einer `Float` die größte ganze Zahl nicht über ihr, die kleinste nicht unter ihr und die nächste, als `Float`.“ [[LIB-23]]: „`(fract x)` ist `x` minus die größte ganze Zahl nicht über `x`, gerechnet wie `-` mit zwei `Float` ([[NUM-11]]).“ [[LIB-33]]: „`+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `floor`, `ceil`, `round`, `fract` und `sqrt` rechnen über Vektoren je Komponente, und eine Zahl neben einem Vektor rechnen sie mit jeder Komponente, auf welcher Seite sie auch steht.“ [[LIB-37]]: „`(length v)` ist `(sqrt (dot v v))`.“ [[LIB-39]]: „`(normalize v)` teilt jede Komponente von `v` durch `(length v)`.“ [[LIB-40]]: „Die Bibliothek hat Instanzen von `Lerp` für `Vec2`, `Vec3` und `Color`, die je Komponente rechnen wie die für `Float`.“ [[LIB-42]]: „Die Felder `r`, `g`, `b` und `a` einer Farbe sind ihre gespeicherten, vormultiplizierten Kanäle.“ [[LIB-43]]: „Mit `Color` rechnen die Operatoren aus N33 und `=` wie mit einem Vektor aus ihren vier Kanälen.“ Die Karte 6 dazu, A, am 17.12.2026: „(* 0.5 rot) wird halb durchsichtig. In 24-delegates verblasst die Spur, und das Rauschen darunter scheint nach etwa einer Sekunde durch.“
- `Lerp` ([[FADE-18]]): „`(lerp a b w)` auf `Float` ist `(1 − w) · a + w · b`, gerechnet als `(+ (* (- 1.0 w) a) (* w b))`.“
- Farbe ([[RASTER-53]]): „`Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.“
- Zeit ([[TIME-12]]): „`(cycle t d)` ist der Anteil, den `t` seit dem letzten ganzzahligen Vielfachen von `d` erreicht hat, als `Float` von 0 bis unter 1, aus dem genauen Bruch einmal gerundet.“ Kamera ([[CAM-04]]): „`(camera :eye e :target t :up u :fov w)` ist die Kamera am Ort `e`, die auf `t` blickt, mit `u` als Richtung nach oben und dem Öffnungswinkel `w` in der Höhe, in Grad.“
- Zufall ([[ADR-0092]]). [[RAND-05]]: „`(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; Argumente sind Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime` und `Duration`.“ [[RAND-06]]: „`hash` mischt die Argumente als Wörter zu 32 Bit nacheinander ein, h ← pcg(h xor w) von h = 0 an, nach P12.“ (eine `Float` ist dort ihre 32 Bit, −0.0 wie 0.0). [[RAND-07]]: „`random` und `new-id` lesen Tick und Kontext; `hash`, `hash-float`, `id-of` und `event-id` sind umgebungsfrei; `random`, `random2`, `random3`, `hash` und `hash-float` gehen auch in einem GPU-Körper.“
- Raster ([[ADR-0058]], [[ADR-0080]]). [[RASTER-11]]: „`p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, auf die nächste Zahl in binary32 gerundet.“ [[RASTER-31]]: „Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), ohne Raster-Parameter und ohne Delegates.“ [[RASTER-37]]: „Für eine Wahl je Texel einer Textur gibt es `select` und `(finite x ersatz)`.“
- GPU ([[ADR-0058]]). [[GPU-05]]: „GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`.“ [[GPU-42]]: „In einem GPU-Körper ist eine Liste, deren Länge der Text nicht zeigt, nur über `(bounded liste n)` lesbar.“ [[GPU-43]]: „In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht: eine Zahl im Text als Schrittzahl oder als `:max`, bei einer `Seq` eine Quelle mit einer solchen Zahl; sonst ist es `E-SCHLEIFE-02`.“
- Zeichnen ([[ADR-0094]]). [[DRAW-59]]: „`:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.“ [[DRAW-61]]: „`:offset` gibt `d`, und jeder Punkt der zerlegten Kurve rückt um `d` entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge, und ohne `:offset` ist `d` 0.“ Unter „Folgen“: „SZ-16 erreicht J2, wenn Bibliothek Teil 2 `paper-grain`, `smoothstep`, `noise2`, `shift-hue`, `fade` und `pen-overlay` bringt; J1 braucht weiter `PenSample` als Typ, den das Modell kennt, und die Zustellung über Ports, deren Typ ein Enum oder ein Record ist ([[PORT-17]]); J3 braucht Geräte und die Show-Engine.“ und „Was der Stift liefert, mit Lagen in der Welt der Kamera ohne Angabe (Z5) und was `:fit (FitCurve …)` heißt, sagt das Paket Geräte und Ausgänge; es kann `fit-curve` nennen.“
- Aufrufe ([[DEFOP-34]]): „Passen die Argumente eines Aufrufs nicht zu den Parametern und nennt keine Regel einen anderen Code dafür, ist es `E-AUFRUF-01`: ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal oder ohne Wert, oder ein benannter Parameter ohne Vorgabe fehlt.“
- Klein ([[ADR-0085]]). [[INCR-07]] nennt als „nicht klein“: „was über eine Sammlung, einen Block oder ein Raster rechnet, was rekursiv ist, was einen String baut, was nativer Code liefert“. [[INCR-15]]: „Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.“
- Die offene Frage [[NR-77]]: „Für `sin`, `exp`, `pow` und die anderen Funktionen der Bibliothek mit `Float` sagt kein entschiedener Text, welches Bit herauskommt.“

## Die Fragen mit Karte

### Karte 1: In welcher Einheit stehen Winkel?

**Worum es geht.** Ein Winkel ist eine Zahl, aber welche: Bogenmaß (ein Kreis ist 2π, etwa 6.28), Umdrehungen (ein Kreis ist 1) oder Grad (ein Kreis ist 360)? WGSL, GLSL und fast jede Bibliothek rechnen `sin` im Bogenmaß. Die Szenarien schreiben beides. Wo eine Zahl aus `random` oder einem `Control` mit `:range [0 1]` ein Winkel wird, meinen sie den ganzen Kreis, also Umdrehungen: `(unit-circle (random i))` in 26-schwarm und SZ-03, `(shift-hue (control hue))` in SZ-16. Wo sie mit `sin`, `cos`, `tan` rechnen, meinen sie Bogenmaß: SZ-12 dreht die Schildkröte bei jedem `+` um 0.42 (das sind 24°, ein Pflanzenwinkel), 31-daten fächert die Äste um ±0.5 auf, 18-klang rechnet `(tan (* pi (/ fc tick-rate)))`, die Vorverzerrung eines Filters, die nur im Bogenmaß stimmt. Die Kamera hat ihren Öffnungswinkel in Grad ([[CAM-04]]), wie man ihn an einem Objektiv abliest.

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
- **C: Umdrehungen überall.** `(sin x)` ist der Sinus von 2πx. 26, SZ-03 und SZ-16 wie gedacht; SZ-12 knickt bei jedem `+` um 151°, die Pflanze faltet sich zu Knoten; 31-daten fächert die Äste um ±180°, sie zeigen zurück; 18-klang filtert bei rund 6,3 kHz statt bei 1 kHz; SZ-04 (mit `rotate-uv`, wenn es kommt) dreht mit der Vorgabe 0.01 je Tick 216° je Sekunde statt 34°.
- **D: Grad, wie `:fov`.** SZ-12 knickt um 0.42°, die Pflanze wächst fast gerade; 31-daten fächert um ±0.5°; 18-klang filtert bei rund 17 Hz; 26 und SZ-03 streuen in einen Fächer von 1°; SZ-16 dreht den Farbton um höchstens 1°.

**Beispiele unter jeder Antwort.** Werte von `sin` und `cos` korrekt gerundet (unter [[NR-77]] Antwort 1); Winkel in Klammern zum Lesen.

| Programm | A (Empfehlung) | B | C | D |
| --- | --- | --- | --- | --- |
| `(sin 0.42)` | 0.40776044 (24°) | 0.40776044 | sin(151.2°) ≈ 0.4818 | sin(0.42°) ≈ 0.00733 |
| Richtung in SZ-12 nach einem `+`: `(vec2 (sin w) (- 0.0 (cos w)))`, w = 0.42 | (0.408, −0.913), 24° neben der Senkrechten | ebenso | (0.482, 0.876), fast zurück | (0.007, −1.000), fast geradeaus |
| `(unit-circle 0.25)` | (0.0, 1.0) | (0.969, 0.247), 14° | (0.0, 1.0) | (1.000, 0.004), 0.25° |
| `(unit-circle (random i))` in 26 | jede Richtung | 0° bis 57° | jede Richtung | 0° bis 1° |
| `(shift-hue (rgb 1 0 0) 1.0)` | (1, 0, 0, 1): eine Umdrehung, wieder Rot | um 57°: (1, 0.955, 0, 1) | (1, 0, 0, 1) | um 1° |
| `(tan (* pi (/ 1000.0 48000.0)))` in 18-klang | 0.06554347 (Filter bei 1 kHz) | 0.06554347 | ≈ 0.4360 (6,3 kHz) | ≈ 0.001142 (17 Hz) |

**Warum A.** Jede Stelle in `korpus/neu/` rechnet unter A, was ihr Text meint, und unter jeder anderen Antwort sieht oder hört man an mindestens einem Programm den Fehler. Das Bogenmaß bei den Winkelfunktionen ist, was GPU und Lehrbuch sagen; die Umdrehung bei `unit-circle` und `shift-hue` passt zu `cycle` und zu Reglern von 0 bis 1. Und `(unit-circle 0.25)` ist genau (0, 1): Der Satz rundet 2πu nicht, bevor er den Kosinus nimmt (N15), während `(rotate (vec2 1.0 0.0) (/ pi 2.0))` (−0.0000000437, 1.0) gibt, weil `pi` nicht genau π ist. Gegen A spricht, dass zwei Einheiten nebeneinander stehen; die Namen helfen: Wer einen Kreis meint (`unit-circle`, `shift-hue`), schreibt einen Anteil.

**Sätze:** N8, N9, N10, N15, N18 und N36 nennen die Einheit. Unter B steht in N15 und N36 „im Bogenmaß“, unter C in N8 bis N10 und N18 „in Umdrehungen“, unter D überall „in Grad“.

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

- **A: Gradientenrauschen an einem Ort, von −1 bis 1 (Empfehlung).** `(noise2 p)` nimmt einen `Vec2` und gibt eine `Float` von −1 bis 1; an jedem ganzzahligen Gitterpunkt ist es 0. `:seed` wählt ein anderes Rauschen. Gerechnet wird aus `hash` und Grundrechenarten, ohne [[NR-77]] (P10). SZ-16 zittert unter `storm` bis zu ±0.016 nach beiden Seiten, im Mittel auf seiner Linie. 24-delegates bekommt in Zeile 52 `E-AUFRUF-01`: Es fehlt der Ort, und `:scale` ist kein Parameter ([[DEFOP-34]]); es schreibt den Ort aus, etwa `(generate (rel 1.0) (fn [p] … (noise2 (* (+ 2.0 x) p.uv) :seed y) …))`.
- **B: Wertrauschen an einem Ort, von 0 bis 1.** Aufruf wie A; an jedem Gitterpunkt ist der Wert `(hash-float seed X Y)`, dazwischen geglättet. SZ-16 rückt unter `storm` jeden Strich um 0 bis 0.016 zu einer Seite, im Mittel um 0.008; die Striche liegen sichtbar neben der Linie, die der Stift gezogen hat. 24 bekommt `E-AUFRUF-01` wie unter A.
- **C: ein Raster.** `(noise2 :scale s :seed k)` gibt eine `(Texture Float)` von 0 bis 1 in der Größe der Island. 24 läuft, wie es steht. SZ-16 bekommt `E-AUFRUF-01` in Zeile 59, weil dort ein Ort als positionelles Argument steht, und kann im Delegate je Eckpunkt kein Raster lesen; SZ-16 erreicht J2 dann nicht ohne einen zweiten Namen für Rauschen an einem Ort.

**Beispiele unter jeder Antwort.** `:seed` 0. Die Werte unter A und B sind bestimmt (ohne [[NR-77]]).

| Programm | A (Empfehlung) | B | C |
| --- | --- | --- | --- |
| `(noise2 (vec2 0.0 0.0))` | 0.0 | 0.49947667 | `E-AUFRUF-01` |
| `(noise2 (vec2 0.5 0.5))` | 0.25 | 0.60428065 | `E-AUFRUF-01` |
| `(noise2 (vec2 0.4 0.8))` | 0.34835768 | 0.39639395 | `E-AUFRUF-01` |
| `:offset` in SZ-16, `wobble` 0.8, Punkt (0.1, 0.2), t = 0 | 0.0055737 | 0.0063423 (immer ≥ 0) | `E-AUFRUF-01` |
| Mittel über 20 000 Orte | −0.0016 | 0.498 | |
| 24-delegates Zeile 52 | `E-AUFRUF-01` | `E-AUFRUF-01` | ein Raster je Kachel |

**Warum A.** SZ-16 ist der Maßstab, und unter A zittert der Strich um die Linie, die der Stift gezogen hat; unter B liegt er daneben, unter C bekommt er einen Fehler. 24 schreibt eine Form, die kein anderes Programm schreibt, und kann den Ort ausschreiben, wie jedes andere Raster über `generate` ([[RASTER-09]]). Gradientenrauschen hat keine Kanten an den Gitterlinien, die das Auge sieht, und mit 0 an den Gitterpunkten ist es leicht nachzuprüfen.

**Sätze:** N25 bis N32. Unter B lauten N28 und N29: „Der Wert einer Ecke E ist `(hash-float seed E.x E.y)`.“, und N32 begrenzt auf 0 bis 1. Unter C ersetzt ein Satz über Raster N25 bis N32, und `noise3` und `fbm` brauchen eigene Sätze.

### Karte 3: Wie dreht `shift-hue` den Farbton?

**Worum es geht.** `(shift-hue c k)` dreht den Farbton einer Farbe um k Umdrehungen (unter Karte 1 A), lässt Grau grau und lässt die Deckkraft. Wie man dreht, ist eine Wahl mit sichtbaren Folgen: im Sechseck von HSV, das Rot über Gelb nach Grün führt und Hellwert und Sättigung hält; als Drehung um die Achse der Grautöne, die Helligkeit grob hält, aber Kanäle unter null schiebt; oder in OKLCh, wo die Drehung für das Auge gleichmäßig ist. Die Farbe ist linear und vormultipliziert ([[RASTER-53]]).

**Das Programm von der Bühne.** SZ-16, Zeilen 60 bis 62, `:color (fn [s] (|> s.color (shift-hue (control hue)) (fade (- 1 (control dissolve)))))`, mit dem Preset `storm` (`hue 0.1`, Zeile 70). Die Malerin wählt die Farbe ihres Pinsels (`brush-color`, `:owner :painter`, Zeile 30); mit dem weißen Pinsel der Vorgabe ändert `shift-hue` nichts, mit einem roten sehr wohl.

**Die Antworten.**

- **A: HSV auf den gespeicherten Kanälen (Empfehlung).** Der größte Kanal M, der kleinste m und ihre Differenz C bleiben; der Farbton läuft im Sechseck weiter (N37 bis N40). Weil jeder Schritt mit den Kanälen skaliert, muss die Farbe dafür nicht entmultipliziert werden: Eine halb durchsichtige Farbe dreht wie die deckende und bleibt halb durchsichtig. Nur Grundrechenarten, also ohne [[NR-77]] bestimmt. Rot unter `storm` wird Orange.
- **B: Drehung um die Achse der Grautöne.** Die Kanäle (r, g, b) drehen als Vektor um (1, 1, 1) um 2πk (die Formel von Rodrigues). Braucht `cos` und `sin` und hängt an [[NR-77]]; das Modell hält an SZ-16 in Zeile 61 an. Rot unter `storm` wird ein dunkleres Orange mit einem blauen Kanal unter null, den erst der Ausgang abschneidet.
- **C: OKLCh.** Die Farbe geht nach OKLab, der Farbton dreht dort, dann zurück. Gleichmäßig für das Auge, braucht aber Kubikwurzeln, `atan2`, `cos` und `sin` und hängt an [[NR-77]]; Rot unter `storm` bleibt fast Rot, mit einem Kanal unter null; Weiß kommt nur bis auf Rundung als Weiß zurück.

**Beispiele unter jeder Antwort.** Unter A in binary32 bestimmt; unter B und C mit 64 Bit gerechnet und gerundet, zum Lesen.

| Programm | A (Empfehlung) | B | C |
| --- | --- | --- | --- |
| `(shift-hue (rgb 1 0 0) 0.1)` | (1.0, 0.59999990, 0.0, 1.0) | (0.873, 0.403, −0.276, 1) | (0.816, 0.082, −0.101, 1) |
| `(shift-hue (rgb 1 0 0) 0.5)` | (0.0, 1.0, 1.0, 1.0), Cyan | (−0.333, 0.667, 0.667, 1) | (−0.281, 0.398, 0.707, 1) |
| `(shift-hue (rgb 1 0 0) (/ 1.0 3.0))` | (0.0, 1.0, 0.0, 1.0), Grün | (0, 1, 0, 1), bis auf Rundung | ein Grün mit Kanälen unter null |
| `(shift-hue (rgba 1.0 0.0 0.0 0.5) 0.1)` | (0.5, 0.29999995, 0.0, 0.5) | (0.436, 0.202, −0.138, 0.5) | (0.408, 0.041, −0.050, 0.5) |
| `(shift-hue (rgb 1 1 1) 0.1)`, `(shift-hue (rgb 0.5 0.5 0.5) 0.3)` | unverändert, genau | unverändert bis auf Rundung | unverändert bis auf Rundung |
| SZ-16, `storm`, roter Pinsel | Orange | dunkleres Orange, Blau abgeschnitten | Rot, leicht ins Orange |
| was das Modell an SZ-16 Zeile 61 tut | rechnet | hält an [[NR-77]] an | hält an [[NR-77]] an |

**Warum A.** Unter A bleibt jede Farbe im Bereich ihrer Kanäle, Grau bleibt genau Grau, die Deckkraft bleibt, und SZ-16 kommt bis J2 ohne [[NR-77]]. So drehen auch die meisten Werkzeuge der Bühne den Farbton (HSV); dass der Sprung von Gelb nach Grün für das Auge kürzer wirkt als der von Rot nach Gelb, ist der Preis. C wäre schöner und kann später unter einem eigenen Namen kommen, wenn ein Programm es braucht.

**Sätze:** N36 bis N40. Unter B ersetzt ein Satz mit der Formel von Rodrigues N37 bis N40, unter C einer mit den Matrizen von OKLab.

### Karte 4: Wie bekommt `gradient-map` seine Farben?

**Worum es geht.** `gradient-map` macht aus einer Zahl von 0 bis 1 eine Farbe auf einem Verlauf: Teilchen glühen weiß und erkalten über Gelb und Rot zu Schwarz. Woher kommen die Farben des Verlaufs? Jeder Aufruf im Korpus nennt einen Namen: `:fire` (SZ-03, und im alten Korpus in 02, 06, 09, 20b, 27), `:sunset` (24), `:korall` (SZ-09), `:ocean` (alter Korpus 23, 24). `kern.md` K1 Regel 2 schreibt genau so ein Keyword als Wert an einen positionellen Parameter (`(tonemap pic :aces)`), und die Vorgabe an NM unter K1 verlangt, dass so ein Parameter die erlaubte Menge nennt.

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

- **A: Farben als Argumente.** `(gradient-map x c₀ c₁ …)`, zwei oder mehr Farben in gleichen Abständen. Jeder kann jeden Verlauf schreiben, die Bibliothek legt keinen fest, und es geht in einem GPU-Körper. Alle drei Programme bekommen an ihrem Keyword `E-TYP-09`, weil dort eine Farbe erwartet wird, und schreiben die Farben aus: `(gradient-map x (rgb 0 0 0) (rgb 0.5 0 0) (rgb 1 0.35 0) (rgb 1 0.9 0.2) (rgb 1 1 1))`.
- **B: benannte Verläufe der Bibliothek (Empfehlung).** `(gradient-map x name)` mit einem der Namen `:fire`, `:ocean`, `:sunset`, `:coral`; die Farben jedes Verlaufs stehen in der Bibliothek (P15). SZ-03 und 24 laufen, wie sie stehen; SZ-09 schreibt `:coral` statt `:korall`, denn die Namen der Bibliothek sind englisch, und bekommt sonst `E-TYP-09`. Ein Verlauf, den die Bibliothek nicht hat, geht so nicht; wer ihn braucht, schreibt ihn mit `mix` aus, bis ein späteres Paket einen zweiten Namen bringt.
- **C: eine Liste von Farben.** `(gradient-map x farben)` mit einer `(List Color)`. Alle drei bekommen `E-TYP-09` wie unter A. SZ-09 ruft `farbe` in einem GPU-Körper; dort hält eine Liste im Text an [[NR-54]] an, und eine andere ist nur über `bounded` lesbar ([[GPU-42]]).

**Beispiele unter jeder Antwort.** Unter A mit den Farben von `:fire` aus P15 als Argumenten; alle Werte bestimmt.

| Programm | A | B (Empfehlung) | C |
| --- | --- | --- | --- |
| `(gradient-map 0.5 :fire)` | `E-TYP-09` | (1.0, 0.35, 0.0, 1.0) | `E-TYP-09` |
| `(gradient-map 0.1 :fire)` | `E-TYP-09` | (0.2, 0.0, 0.0, 1.0) | `E-TYP-09` |
| `(gradient-map 2.0 :fire)`, außerhalb | `E-TYP-09` | (1.0, 1.0, 1.0, 1.0), das Ende | `E-TYP-09` |
| `(gradient-map 0.5 (rgb 0 0 0) (rgb 1 1 1))` | (0.5, 0.5, 0.5, 1.0) | `E-AUFRUF-01` | `E-AUFRUF-01` |
| `(gradient-map 0.5 (list (rgb 0 0 0) (rgb 1 1 1)))` | `E-TYP-09` | `E-TYP-09` | (0.5, 0.5, 0.5, 1.0) |
| SZ-09 `farbe` bei b = 0.1, also x = 0.3 | Fehler, bis die Farben dastehen | mit `:coral`: (0.6, 0.25, 0.24, 1.0) | hält an [[NR-54]] an |

**Warum B.** Alle 14 Stellen des Korpus, alte wie neue, schreiben einen Namen; auf der Bühne ist `:fire` schneller getippt als fünf Farben, und K1 sieht Keywords als Werte genau dafür vor. Dafür legt die Bibliothek fest, wie `:fire` aussieht: Das ist Geschmack, und die Farben in P15 sind mein Vorschlag, den du beim Merge ändern kannst. Unter A wäre die Bibliothek offener, aber jedes Programm von der Bühne bekäme einen Fehler.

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
- **B: auch ein `Int` als Exponent.** Mit einem `Int` n ist `(pow x n)` x n-mal mit sich multipliziert, von links, jedes Produkt gerundet; bei 0 ist es 1.0, bei negativem n der Kehrwert. SZ-12 läuft, wie es steht, und sein Wert ist ohne [[NR-77]] bestimmt. Dafür hat `pow` zwei Signaturen über die Tabelle der Bibliothek (W2), und `(pow 0.45 3)` und `(pow 0.45 3.0)` können im letzten Bit verschieden sein.

**Beispiele unter jeder Antwort.**

| Programm | A (Empfehlung) | B |
| --- | --- | --- |
| `(pow 0.45 2)`, die 2 als Literal | 0.20249999 (die 2 ist eine `Float`, [[NUM-08]]; unter [[NR-77]] Antwort 1) | 0.20249999; B muss noch sagen, ob das Literal hier ein `Int` ist (dann 0.45 · 0.45) oder eine `Float` |
| `(let [n 3] (pow 0.45 n))` | `E-TYP-09` | 0.091124989, bestimmt |
| `(let [n 3] (pow 0.45 (float n)))` | 0.091124989 (unter [[NR-77]] Antwort 1) | ebenso |
| `(pow 0.9 (* 60.0 dt))` in SZ-05 | hängt an [[NR-77]] | ebenso |

**Warum A.** Zahlen mischen sich nicht ([[NUM-05]], [[NUM-06]]); eine Ausnahme für `pow` wäre die erste, und sie gäbe zwei Ergebnisse für dieselbe Rechnung. SZ-12 kostet es ein `float`. B hat den Vorteil, dass SZ-12 ohne [[NR-77]] rechnet; das wiegt die Ausnahme nicht auf, weil SZ-12 auch `sin` und `cos` braucht und deshalb ohnehin an [[NR-77]] anhält.

**Sätze:** N13. Unter B kommt ein Satz dazu: „`(pow x n)` mit einem `Int` n ist x n-mal mit sich multipliziert, von links, jedes Produkt gerundet, für n = 0 ist es 1.0 und für n < 0 `(/ 1.0 (pow x |n|))`.“

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder von ihm abweicht. Ihr Merge entscheidet sie.

### W1 Die Grenze an NR-77 (Wurzel)

**Frage.** Wie weit kann dieses Paket Sätze über `sin`, `exp` und `pow` geben, solange [[NR-77]] offen ist?

**Empfehlung.** So weit, wie sie die Funktion festlegen, nicht ihr Bit. Die Sätze N8 bis N13, N15, N16 und N18 sagen, welche mathematische Funktion es ist, welche Typen sie nimmt und gibt und in welcher Einheit; N14 sagt, wo der Bereich endet und NaN herauskommt. Auf welches Bit die Funktion rundet, sagen sie nicht. Das Modell prüft an jedem Aufruf die Typen, meldet Fehler und hält am Wert mit `open_question('NR-77', …)` an, wie [[CAM-06]] es an `tan` schon tut. Bestimmt ohne [[NR-77]] sind `pi` und `tau` (Konstanten, keine Funktionen), `(angle-of (vec2 0.0 0.0))` (N17) und alles in diesem Paket außer den Funktionen: `smoothstep`, `step`, `limit-length`, `not=`, das Rauschen und die Farboperatoren. Kommt die Antwort auf [[NR-77]], rechnet das Modell die Werte nach ihr; die Sätze bleiben.

**Warum.** Jede Antwort auf [[NR-77]] gibt dieselbe Funktion, nur auf verschiedene Bits gerundet; kein Programm sieht einen Unterschied, nur eine Messung (ADR-0079 Satz 2). Zwei Dinge habe ich bewusst nicht in die Sätze genommen: den Verweis auf IEEE 754 Abschnitt 9.2, weil der dort verlangt, korrekt zu runden, und damit Antwort 1 von [[NR-77]] vorwegnähme; und Werte an Sonderstellen wie `(log 0.0)` oder `(exp -200.0)`, weil auch sie an der Rundung der Funktion hängen. Was nur an NaN hängt (N14), sagt jede Antwort gleich.

| Programm | ergibt |
| --- | --- |
| `(sin 0.5)` | hält an [[NR-77]] an |
| `(sin 1)` | hält an [[NR-77]] an; die 1 ist eine `Float` ([[NUM-08]]) |
| `(let [n 1] (sin n))` | `E-TYP-09` ([[NUM-05]]) |
| `(sin true)` | `E-TYP-09` |
| `(cos 0.0 1.0)` | `E-AUFRUF-01` |
| `(sin (list 0.0 1.0))` | `E-TYP-06` ([[COLL-03]]) |
| `(asin 2.0)` | NaN nach N14; das Modell hält am Kasten `non-finite` an |
| `pi` | 3.1415927 |
| `(angle-of (vec2 0.0 0.0))` | 0.0 |
| `(smoothstep 0.0 0.4 0.2)` | 0.5 |

**Sätze:** N8 bis N18. **Folgerungen:** Z1, Z2, Z4.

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

## Kleine Fragen

Bei jeder sagt entschiedener Text die Richtung, oder die Empfehlung ergänzt ihn, wo er schweigt, und kein Programm von der Bühne läuft unter einer anderen Antwort anders. Der Merge entscheidet sie einzeln (ADR-0047 Satz 4).

**P1 Modul, Reinheit, GPU, klein.** Empfehlung: Alle Namen dieses Pakets liegen in `core` (N1), wie die von Teil 1 außer Zeit und `StrokeId` ([[LIB-02]]). Sie sind umgebungsfrei (N2): Ein `:init` darf sie rufen ([[PORT-22]]), wie `hash`. Keiner scheitert (N3); NE3 lässt native Operatoren scheitern, „wenn sie es nicht ausschließen“, und N3 schließt es aus, auch an NaN (ADR-0017: „Nichts scheitert an ihnen.“). Alle außer `paper-grain` gehen in einem GPU-Körper (N4); das brauchen SZ-16 (`noise2` in `:offset`, je Eckpunkt, ein GPU-Slot nach [[GPU-05]]), 15-strich-leben (`fade` in `:fragment`), 17-rauch (`smoothstep` im Delegate eines Volumens) und 26-schwarm (`smoothstep` und `limit-length` im Körper über einen GPU-Pool). Alle außer `paper-grain` weisen sich als klein aus (N5, [[INCR-15]]): Sie rechnen feste Arbeit je Aufruf, auch `fbm` mit höchstens 12 Oktaven. `paper-grain` rechnet über ein Raster und ist nach [[INCR-07]] nicht klein. Ob ein Aufruf von `paper-grain` in einem GPU-Körper schon unter einen Satz von [[66-gpu]] fällt, prüft der Bau; sonst wird es eine Frage (NR-120).

| Programm | ergibt |
| --- | --- |
| `(use core) (smoothstep 0.0 1.0 0.5)` | 0.5 |
| `(defisland a :tick 120 :out [(n Float :init (noise2 (vec2 0.5 0.5)))] (send 1.0 -> n))` | kein Fehler; `n` beginnt bei 0.25 |
| `(generate (rel 1.0) (fn [p] (noise2 p.uv)))` | ein Raster, je Texel bestimmt |

**P2 `pi` und `tau`.** Empfehlung: die nächste `Float` zu π und zu 2π (N6, N7). `pi` hat die Bits 0x40490FDB und ist 3.1415927410125732, also etwas größer als π; `tau` ist 0x40C90FDB, 6.2831854820251465, genau das Doppelte. 18-klang schreibt `(* pi (/ fc tick-rate))`. Keine andere Antwort ist denkbar, außer sie ganz wegzulassen; dann bekäme 18-klang einen Fehler, und das will kein Text.

**P3 Typen der Funktionen.** Empfehlung: `sin` bis `pow` nehmen `Float`; ein Zahlliteral ohne Punkt ist dort eine `Float` ([[NUM-08]]), ein gebundener `Int` ist `E-TYP-09` ([[NUM-05]]). Über Vektoren rechnen sie nicht: Kein Programm in `korpus/neu/` schreibt `(sin (vec2 …))`, und ein Satz wie [[LIB-33]] kann kommen, wenn eins es braucht. Beispiele unter W1.

**P4 Bereich und NaN.** Empfehlung: `asin` und `acos` außerhalb von −1 bis 1, `log` unter 0 und `pow` mit negativer Basis und einem Exponenten, der keine ganze Zahl ist, geben NaN (N14), wie jede Mathematikbibliothek. Das Modell rechnet kein NaN und hält am Kasten `non-finite` an. Die Formen mit Ersatzwert, die `kern.md` 10.3 für `log`, `pow` und `acos` will, kommen später (siehe „Die Grenze“).

**P5 `atan2` und `angle-of`.** Empfehlung: `(atan2 y x)` nimmt erst y, dann x, wie C, WGSL und GLSL, und gibt den Winkel von −π bis π (N10). `(angle-of v)` ist `(atan2 v.y v.x)` (N16) und für den Nullvektor 0.0 (N17). 26-schwarm dreht jeden Vogel in die Richtung seiner Geschwindigkeit, `(rotate v.pos (angle-of b.vel))`; ein Vogel, der steht, schaut nach rechts, und dieser eine Wert ist ohne [[NR-77]] bestimmt. N17 gilt auch für `(vec2 -0.0 0.0)`, das nach [[LIB-35]] und [[NUM-17]] gleich `(vec2 0.0 0.0)` ist; atan2 gäbe dort π.

| Programm | ergibt |
| --- | --- |
| `(angle-of (vec2 0.0 0.0))` | 0.0 |
| `(angle-of (vec2 0.0 1.0))` | 1.5707964 (unter [[NR-77]] Antwort 1) |
| `(atan2 1.0 1.0)` | 0.78539819 (unter [[NR-77]] Antwort 1) |
| `(atan2 0.0 -1.0)` | 3.1415927 (unter [[NR-77]] Antwort 1) |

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
| `(let [n 1] (smoothstep 0.0 1.0 n))` | `E-TYP-09` |

**P10 Wie `noise2` rechnet** (unter Karte 2 A). Empfehlung, in Schritten (N25 bis N30, N32): Die vier Ecken der Gitterzelle um `p` sind `(floor p.x)` oder eins mehr mal `(floor p.y)` oder eins mehr, als `Float`, damit kein Umwandeln in `Int` an seine Grenze stößt ([[LIB-25]]); `f` ist `(fract p)`. Jede Ecke bekommt aus `(hash seed X Y)` eine von vier Richtungen (±1, ±1): Bit 31 gibt das Vorzeichen von x, Bit 30 das von y. Ihr Wert ist die Richtung mal dem Abstand von `p` zur Ecke, ±dx ± dy, eine Summe, einmal gerundet (das Vorzeichen zu wechseln ist genau). Die vier Werte werden nach [[FADE-18]] gemischt, erst in x, dann in y, mit dem Gewicht s(t) = t³(t(6t − 15) + 10), von links gerechnet (die Glättung fünften Grades von Perlin, glatt bis zur zweiten Ableitung). Mit diesen vier Richtungen liegt der Wert genau zwischen −1 und 1 und erreicht 1 in der Mitte einer Zelle, deren vier Ecken alle zu ihr zeigen; `clamp` fängt die Rundung am Rand. Ohne `:seed` ist der Seed 0. Bis auf `hash` sind es Grundrechenarten, also ohne [[NR-77]] bestimmt, auf der CPU auf das Bit. Ein Ort, der als `(seconds now)` wächst, wird mit der Dauer der Show grober, wie jede `Float` (ADR-0017, „Zeit“): Nach einem Tag liegen benachbarte Werte von `t` 0,0078 auseinander, und das Zittern in SZ-16 springt dann in Stufen; wer lange spielt, nimmt `(cycle now d)`.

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

**P12 `fbm`.** Empfehlung: fünf Oktaven ohne Angabe, jede doppelt so fein und halb so stark wie die vorige, jede mit dem nächsten Seed, damit die Oktaven nicht am Ursprung übereinander liegen; die Summe geteilt durch die Summe der Stärken (bei fünf 1.9375), damit der Wert wie `noise2` von −1 bis 1 reicht (N33). `:octaves` zählt unter 1 als 1 und über 12 als 12 (N34): So hat `fbm` auch in einem GPU-Körper eine feste Grenze ([[GPU-43]]) und bleibt klein (P1), ohne dass `:octaves` im Text stehen muss. SZ-05 rechnet `(fbm (vec3 (* 3.0 p.uv) (* 0.1 t)))` im Delegate von `generate` (Wolken, die mit der Timeline ziehen).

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

**P14 `luma`.** Empfehlung: die Leuchtdichte linearer Farben mit den Primärfarben von sRGB und Rec. 709, 0.2126 r + 0.7152 g + 0.0722 b, von links (N41), auf den gespeicherten Kanälen: Eine halb durchsichtige Farbe hat die halbe Leuchtdichte, was sie zum Bild beiträgt. Über ein Raster geliftet ([[RASTER-31]]): `(luma bild)` in SZ-04 ist eine `(Texture Float)`, über die `mean` mittelt.

| Programm | ergibt |
| --- | --- |
| `(luma (rgb 1 1 1))` | 1.0 |
| `(luma (rgb 1 0 0))` | 0.21259999 |
| `(luma (rgba 1.0 1.0 1.0 0.5))` | 0.5 |

**P15 Die Farben der Verläufe** (unter Karte 4 B). Empfehlung: vier Verläufe in linearen Farben, ihre Farben in gleichen Abständen (N43); `x` wird auf 0 bis 1 begrenzt, ein NaN also zur ersten Farbe ([[LIB-16]]); zwischen zwei Farben mischt `lerp` nach [[LIB-40]] (N44). Die Farben sind mein Vorschlag; sie sind Geschmack, und du kannst sie beim Merge ändern, ohne dass ein Satz anders wird.

| Name | Farben, von 0 bis 1 |
| --- | --- |
| `:fire` | (0, 0, 0), (0.5, 0, 0), (1, 0.35, 0), (1, 0.9, 0.2), (1, 1, 1) |
| `:ocean` | (0, 0, 0.05), (0, 0.15, 0.35), (0, 0.5, 0.6), (0.7, 0.95, 1) |
| `:sunset` | (0.05, 0.02, 0.2), (0.4, 0.05, 0.35), (1, 0.4, 0.1), (1, 0.85, 0.4) |
| `:coral` | (0, 0.1, 0.15), (1, 0.35, 0.3), (1, 0.85, 0.75) |

Alle deckend (a = 1). Ein anderes Keyword oder ein Name, der nicht als Keyword im Text steht, ist `E-TYP-09` (N42); so fällt ein vergessenes Argument auf, wie die Vorgabe an NM unter K1 es will. Das Paket „Zeichnen und Raster“ (Pull Request 337, Frage [[NR-05]]) schlägt für ein unbekanntes `:blend` einen eigenen Code vor; ein gemeinsamer Code für „ein Keyword außerhalb seiner Menge“ wäre schöner und kann eine Folgerung jenes Pakets werden.

| Programm | ergibt |
| --- | --- |
| `(gradient-map 0.75 :coral)` | (1.0, 0.60000002, 0.52499998, 1.0) |
| `(gradient-map (/ 0.0 0.0) :fire)`, von Hand | (0, 0, 0, 1), die erste Farbe |
| `(gradient-map 0.5 :korall)` | `E-TYP-09` |
| `(let [g :fire] (gradient-map 0.5 g))` | `E-TYP-09`: der Name steht nicht im Text |

**P16 `paper-grain`.** Empfehlung: `(paper-grain img k)` dunkelt jeden Texel eines Bilds je nach einem feinen Rauschen ab, wie Papier, das die Farbe in seinen Tälern dünner annimmt (N45 bis N47). Der Faktor ist 1 − k·(1 − g)/2 mit g aus `noise2` an der Mitte des Texels, gemessen in Höhen des Bilds mal `:scale`: Auf den Höhen des Rauschens (g = 1) bleibt die Farbe, in den Tälern (g = −1) wird sie um den Anteil k dunkler. `a` bleibt, damit ein durchsichtiger Grund durchsichtig bleibt. In Höhen gemessen, ist das Korn auf einem Bild 16:9 rund und auf jeder Auflösung gleich grob; `:scale` 400 gibt auf 1080 Zeilen Zellen von rund 2,7 Pixeln. `k` zählt nur von 0 bis 1. Der Ort des Korns rundet einmal aus dem genauen Bruch, wie `p.uv` ([[RASTER-11]]). SZ-16 und 15-strich-leben schreiben `(paper-grain 0.15)` als letzten Schritt einer Kette: Die Täler werden um 15 % dunkler.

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

## Folgerungen aus entschiedenem Text und den Empfehlungen

Sie brauchen keine Antwort, nur deine Bestätigung beim Merge.

- **Z1 Der Kasten `library` gibt 25 Halte in `korpus/neu/` frei.** An 8 kommt das Modell vorbei: `fade` und `paper-grain` in 15, `smoothstep` in 17 und 26, `limit-length` in 26, `luma` in SZ-04, `fbm` in SZ-05, `paper-grain` in SZ-16. An 14 hält es an [[NR-77]] an: `exp` in 04, 17 (zweimal), SZ-01 und SZ-02, `tan` in 18, `sin` und `cos` in 31 und SZ-12, `pow` in SZ-04-modul und SZ-05, `unit-circle` in 26 und SZ-03-modul. An 3 meldet es einen Fehler (siehe „Der Korpus unter den Empfehlungen“). Für jeden Namen, den kein Satz nennt, bleibt der Kasten.
- **Z2 Die Beispiele von [[NR-77]] halten an [[NR-77]] an.** `(sin 25.486645)` und die Zelle mit `(exp -0.1)` stehen dort heute mit `open=library`; mit diesem Paket hält das Modell an der Frage selbst an, und der Absatz „Das Modell kennt keine Funktion der Bibliothek …“ sagt das. Die Frage bleibt offen.
- **Z3 Drei Beispiele nehmen einen anderen unbekannten Namen.** [[20-expressions]] zeigt mit `(fbm p)` im Delegate von `generate` und [[INCR-18]] mit `(for-each [x [1 2] :key x] (noise2 x))`, dass das Modell an einem Namen anhält, den es nicht kennt. Mit diesem Paket kennt es sie, und beide wären `E-TYP-09` (`p` ist dort der Texel, kein `Vec2`; `x` ist ein `Int`). Der Bau gibt ihnen einen Namen, den kein Paket bringt, etwa `curl`, damit sie weiter zeigen, was sie zeigen. [[COLL-03]] zeigt mit `(sin (list 0.0 1.0))` den Fehler `E-TYP-06`, den die Regel selbst nennt; das Beispiel steht heute mit `open=library` und bekommt diesen Fehler.
- **Z4 Die drei Programme mit `smooth` in [[IFACE-03]] halten an [[NR-77]] an** statt am Kasten `library`, weil sie `exp` rufen. [[ADR-0088]] Z7 hat das so vorhergesagt.
- **Z5 [[CAM-06]] und [[DRAW-46]] bleiben, wie sie sind.** Ihr `tan` steht im Satz, nicht im Programm; das Modell hält dort weiter an [[NR-77]] an.
- **Z6 Die Texel-Operatoren dieses Pakets werden über Raster geliftet** ([[RASTER-30]], [[RASTER-31]]): `smoothstep`, `step`, `fade`, `shift-hue`, `luma`, `gradient-map`, `not=` und die Funktionen rechnen Texel für Texel, wenn sie Raster bekommen. Das Rauschen nimmt einen `Vec2` oder `Vec3`, und Vektoren sind Texel-Typen; `(noise2 raster)` über ein Raster aus `Vec2` geht also auch.
- **Z7 Die Seite von SZ-16 nennt für J2 dieses Paket und Geräte und Ausgänge** (W3). Was [[ADR-0094]] unter „Folgen“ sagt, bleibt als Text, wie er ist.
- **Z8 Ein Ort für die Kurzschrift `wrap01`.** 26-schwarm schreibt `(wrap01 (+ b.pos (* dt vel)))`; das ist `(fract …)` je Komponente ([[LIB-23]], [[LIB-33]]). Der Name bleibt am Kasten `library` (siehe „Die Grenze“), bis das Paket entscheidet, das die Welt umbrechen lässt.

## Der Korpus unter den Empfehlungen

Was sich an den Dateien in `korpus/neu/` ändert, wenn alle Empfehlungen gelten (Karten 1, 2, 3, 5 jeweils A, Karte 4 B). Ein Programm, das heute an einer Stelle anhält, kommt an ihr vorbei und hält an der nächsten an; das zählt hier nicht. Gezählt sind die neuen Fehler.

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/SZ-12-garten.fuga` | Zeile 50 `(pow 0.45 n)`, `n` ein `Int` | `E-TYP-09` (Karte 5 A) | `(pow 0.45 (float n))` |
| `neu/SZ-09-gpu-simulation.fuga` | Zeile 39 `(gradient-map … :korall)` | `E-TYP-09` (Karte 4 B) | `:coral` |
| `neu/24-delegates.fuga` | Zeile 52 `(noise2 :scale (+ 2.0 x) :seed y)` | `E-AUFRUF-01` (Karte 2 A) | den Ort ausschreiben: `(generate (rel 1.0) (fn [p] (gradient-map (* 0.5 (+ 1.0 (noise2 (* (+ 2.0 x) p.uv) :seed y))) :sunset)))`, mit `(* 0.5 (+ 1.0 …))`, weil `noise2` von −1 bis 1 reicht |

Unter Karte 4 A oder C kommen SZ-03-modul Zeile 54 und 24 Zeile 52 mit `E-TYP-09` an ihrem Keyword dazu, und SZ-09 schreibt statt `:coral` die Farben aus; unter Karte 5 B fällt die Zeile von SZ-12 weg; unter Karte 2 C fällt die Zeile von 24 weg, und SZ-16 bekommt `E-AUFRUF-01` in Zeile 59; unter Karte 1 B, C oder D kommt kein Fehler dazu, aber die Programme der Karte sehen und klingen anders.

Ich empfehle, dass der Bau die drei Zeilen so umschreibt, wie die Antworten es sagen. Im alten Korpus, der bleibt, wie er ist: `(gradient-map :fire x)` in 02 und 20b steht in der anderen Reihenfolge und wird `E-TYP-09`, sobald das Modell bis dorthin liest (die Einträge unter `expects`, [[ADR-0037]]).

Was in `korpus/neu/` an Namen der Nähe danach noch anhält, liegt außerhalb dieses Pakets: `rotate-uv` und `scale-uv` (SZ-04-modul), `wrap01` (26), `tonemap` (SZ-04), `pen-overlay` (SZ-16), die Operatoren mit Zustand (`smooth` in fünf Dateien, `rising` und `age` in SZ-05).

## Neue Codes

Keine. Ein falscher Typ ist `E-TYP-09`, ein falsches Argument `E-AUFRUF-01` ([[DEFOP-34]]), eine Sammlung, wo ein Element erwartet wird, `E-TYP-06` ([[COLL-03]]).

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
| die Funktionen je Komponente über Vektoren, `Vec4`, `.xy` | wenn ein Programm sie braucht | P3 |
| `curl`, `hsv`, OKLCh | wenn ein Programm sie braucht | Karte 3 nennt OKLCh als Gegenantwort. |
| die Namen der Operatoren, die umlaufen sollen | später | ADR-0017; kein Programm schreibt einen. |
| `saw`, `svf-lowpass`, `midi->hz` und die anderen Namen des Klangs | Paket Klang | 18-klang und SZ-02 brauchen sie neben `tan` und `exp`. |
| `cross`, Quaternionen, `turn`, `Pose`, `ease` | Paket „Gemälde und Animation“ (ADR-0105) | Dort beantwortet es [[NR-101]] und [[NR-102]] und nimmt `sin` und `cos` von hier. |
| Interfaces mit mehreren Typparametern | Paket Interfaces ([[NR-41]]) | W2 |
| welches Bit `sin`, `exp`, `pow` geben | [[NR-77]], nach Neujahr | W1 |

## Überschneidungen mit offenen Pull Requests

- Pull Request 337 (Zeichnen und Raster) bringt keinen Namen dieses Pakets. Sein Bau ändert [[67-rasters]] und [[77-draw]]; das Lifting der Texel-Operatoren (Z6) liegt in [[67-rasters]]. Für ein unbekanntes Keyword schlägt es einen eigenen Code vor (P15).
- Pull Request 343 (Kern-Rest) gibt `kern.md` 4.4 Nr. 6 an Paket 3, nicht an dieses.
- Das Paket „Gemälde und Animation“ (noch ohne Pull Request) braucht `sin` und `cos` und lädt nach 78-math. Sein Bau kommt nach diesem oder nimmt dessen Kapitel beim einzigen Mal, an dem er `main` hereinholt (AGENTS.md Regel 32).
- Pull Requests 316, 321, 333, 334, 335 und 339 ändern Werkzeuge oder Beispiele, nicht die Namen hier.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung ADR-0107 mit den Sätzen N1 bis N47 und jedem Punkt ohne Karte; ein neues Kapitel `78-math` mit den Regeln dieses Pakets (Präfix `MATH`); im Modell die Signaturen im Prüfer, die Tabelle aus W2 für `fbm` und `limit-length`, die Werte von `smoothstep`, `step`, `limit-length`, `not=`, dem Rauschen über `hash` aus [[75-identity]] und den Farboperatoren, das Anhalten an [[NR-77]] für die Funktionen wie in [[CAM-06]]; die Folgerungen Z1 bis Z8 in den Kapiteln, die sie nennen; die drei Zeilen in `korpus/neu/`. Eine Frage, die der Bau trifft, wird NR-120 und folgende, bis NR-129.

## Belege

- Halte je Datei: `python model/spec.py run` über jede Datei in `korpus/neu/`, an `main` c2fef68 am 22.12.2026, 28 Sekunden; die Zuordnung zu diesem Paket von Hand nach Namen. Das Skript liegt nicht im Repository.
- Zählungen der Aufrufe mit einem kleinen Leser für Klammern über `korpus/neu/*.fuga`, ohne Kommentare: `exp` 5 in 4 Dateien, `pow` 3 in 3, `smoothstep` 3 in 3, `gradient-map` 3 in 3, `sin` und `cos` je 2 in 2, `unit-circle` 2 in 2, `noise2` 2 in 2, `fade` 2 in 2, `paper-grain` 2 in 2, `tan`, `rotate`, `angle-of`, `limit-length`, `fbm`, `shift-hue`, `luma` je 1. `gradient-map` mit Keyword im ganzen Korpus: 14 Stellen, alle mit einem Namen.
- Zahlen in binary32: nachgerechnet mit `struct` in Python (Runden auf binary32 nach jeder Rechnung), `hash` nach [[RAND-06]] (geprüft an dessen Beispielen `(hash 7 1)`, `(hash 1 7)`, `(hash 0.0)`). Korrekt gerundete Werte von `sin`, `cos`, `tan`, `atan2`, `exp`, `pow` mit `mpmath` auf 200 Bit, dann auf 24 Bit gerundet; das ist der Wert unter Antwort 1 von [[NR-77]], kein Code des Modells. Die Gegenantworten von Karte 3 (B und C) mit 64 Bit.
- Dass `noise2` in [−1, 1] und `noise3` in [−1.5, 1.5] liegt: Die Schranke jeder Ecke ist ihr Gewicht mal der Summe der Beträge ihres Abstands; ihre Summe ist in der Mitte der Zelle am größten, 1 und 1.5, und wird dort erreicht, wenn alle Ecken zur Mitte zeigen. Nachgeprüft auf einem Gitter von 201 × 201 Punkten einer Zelle.
- Mittel und Streuung des Rauschens über 20 000 zufällige Orte zwischen −50 und 50: unter Karte 2 A −0.0016 (Streuung 0.31), unter B 0.498.

## Was danach passiert

Vor der ersten Karte hält eine frische Durchsicht jeden Punkt gegen den entschiedenen Text; was sie findet, kommt hierher, die Liste in den Pull Request. Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“. Was an [[NR-77]] hängt, rechnet das Modell erst, wenn [[NR-77]] beantwortet ist; der Bau muss darauf nicht warten.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Namen und Eigenschaften** (P1)

- N1: Die Namen, die dieser Teil der Bibliothek gibt, liegen in `core`.
- N2: Die Operatoren dieses Teils sind umgebungsfrei.
- N3: Kein Operator dieses Teils scheitert.
- N4: Die Operatoren dieses Teils außer `paper-grain` gehen auch in einem GPU-Körper.
- N5: Die Operatoren dieses Teils außer `paper-grain` weisen sich als klein aus.

**Zahlen und Winkel** (W1, Karte 1, Karte 5, P2 bis P5)

- N6: `pi` ist die `Float`, die π am nächsten liegt.
- N7: `tau` ist die `Float`, die 2π am nächsten liegt.
- N8 (Karte 1 A): `(sin x)`, `(cos x)` und `(tan x)` sind Sinus, Kosinus und Tangens der `Float` `x` im Bogenmaß, als `Float`. Unter C „in Umdrehungen“, unter D „in Grad“.
- N9 (Karte 1 A): `(asin x)`, `(acos x)` und `(atan x)` sind der Winkel im Bogenmaß, dessen Sinus, Kosinus und Tangens die `Float` `x` ist, bei `asin` und `atan` von −π/2 bis π/2, bei `acos` von 0 bis π. Unter C und D in deren Einheit.
- N10 (Karte 1 A): `(atan2 y x)` ist der Winkel im Bogenmaß von −π bis π von der positiven x-Achse zum Punkt (x, y). Unter C und D in deren Einheit.
- N11: `(exp x)` ist e hoch `x`, für eine `Float` `x`, als `Float`.
- N12: `(log x)` ist der natürliche Logarithmus der `Float` `x`, als `Float`.
- N13 (Karte 5 A): `(pow x y)` ist `x` hoch `y`, für zwei `Float`, als `Float`. Unter B kommt der Satz aus Karte 5 dazu.
- N14: Außerhalb ihres Bereichs ist das Ergebnis NaN: bei `asin` und `acos` außerhalb von −1 bis 1, bei `log` unter 0 und bei `pow` mit einer negativen Basis und einem Exponenten, der keine ganze Zahl ist.

**Vektoren** (Karte 1, W2, P5 bis P8)

- N15 (Karte 1 A): `(unit-circle u)` ist der `Vec2` aus Kosinus und Sinus des Winkels 2πu, für eine `Float` `u` als Anteil einer Umdrehung, ohne dass 2πu gerundet wird. Unter B „des Winkels u im Bogenmaß“, unter D „in Grad“.
- N16: `(angle-of v)` ist `(atan2 v.y v.x)` des `Vec2` `v`.
- N17: `(angle-of v)` ist 0.0, wenn `v` gleich `(vec2 0.0 0.0)` ist.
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
- N31: `noise3` teilt das Ergebnis durch 1.5.
- N32 (Karte 2 A): `noise2` und `noise3` begrenzen das Ergebnis mit `(clamp r -1.0 1.0)`. Unter B mit `(clamp r 0.0 1.0)`.
- N33: `(fbm p)` ist mit `noise2` über einen `Vec2` und mit `noise3` über einen `Vec3` die Summe von 0.5^k mal dem Rauschen an `p`·2^k mit dem Seed seed + k für k von 0 bis n − 1, von k = 0 an addiert, geteilt durch die Summe der 0.5^k und begrenzt wie in N32.
- N34: Ohne `:octaves` ist n 5; ein `:octaves` unter 1 zählt als 1, eines über 12 als 12.

**Farbe** (Karte 3, Karte 4, P13 bis P17)

- N35: `(fade c k)` ist `(* (clamp k 0.0 1.0) c)`.
- N36 (Karte 3 A): `(shift-hue c k)` dreht den Farbton der gespeicherten Kanäle r, g, b der Farbe `c` um k Umdrehungen im Sechseck des Modells HSV und lässt `a`. Unter Karte 1 B „um den Winkel k im Bogenmaß“; unter Karte 3 B und C nach deren Satz.
- N37 (Karte 3 A): Mit M = `(max (max r g) b)`, m = `(min (min r g) b)` und C = M − m ist `(shift-hue c k)` gleich `c`, wenn C 0 ist.
- N38 (Karte 3 A): Der Farbton H ist (g − b)/C, plus 6, wenn das kleiner als 0 ist, wenn M gleich r ist; sonst (b − r)/C + 2, wenn M gleich g ist; sonst (r − g)/C + 4.
- N39 (Karte 3 A): Der neue Farbton H′ ist H + 6·`(fract k)`, weniger 6, wenn das 6 oder mehr ist.
- N40 (Karte 3 A): Der Kanal mit der Zahl n, 5 für r, 3 für g und 1 für b, ist M − C·`(clamp (min q (- 4.0 q)) 0.0 1.0)`, mit q = n + H′, weniger 6, wenn das 6 oder mehr ist.
- N41: `(luma c)` ist 0.2126·r + 0.7152·g + 0.0722·b der gespeicherten Kanäle, von links addiert, jedes Produkt und jede Summe einzeln gerundet.
- N42 (Karte 4 B): `(gradient-map x name)` nimmt eine `Float` und eines der Keywords `:fire`, `:ocean`, `:sunset` und `:coral`, als Keyword im Text geschrieben; ein anderes Argument dort ist `E-TYP-09`. Unter A: „`(gradient-map x c₀ c₁ …)` nimmt eine `Float` und zwei oder mehr Farben.“ Unter C: „… eine `Float` und eine `(List Color)` mit zwei oder mehr Farben.“
- N43 (Karte 4 B): Die Verläufe `:fire`, `:ocean`, `:sunset` und `:coral` haben die deckenden Farben aus P15 in ihrer Folge. Unter A und C fällt der Satz weg.
- N44: Mit den n Farben c₀ bis cₙ₋₁ und s = `(* (clamp x 0.0 1.0) (float (- n 1)))` ist `(gradient-map x …)` gleich `(lerp cᵢ cᵢ₊₁ (- s (float i)))`, mit i der größten ganzen Zahl nicht über s, höchstens n − 2.
- N45: `(paper-grain img k)` nimmt eine `(Texture Color)` und eine `Float` und gibt eine `(Texture Color)` derselben Größe.
- N46: In jedem Texel bleibt `a`, und r, g und b werden mit `(- 1.0 (* k (* 0.5 (- 1.0 g))))` multipliziert, mit `k` auf 0 bis 1 begrenzt und g gleich `(noise2 q)`.
- N47: q ist je Komponente (p.px + 0.5)·s/H, aus dem genauen Bruch einmal gerundet, mit H der Höhe des Rasters in Texeln und s dem Wert von `:scale`, ohne Angabe 400.
