# Raster und GPU: Fragen zum Entscheiden

Paket Raster und GPU, [Issue #178](https://github.com/fugator/fugator/issues/178). Stand vor der ersten Karte: 13.12.2026, geprüft an `main` bei 6e3ba5e. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket fragt, was `kern.md` 6.1 (Ort), 6.2 (Raster), 6.3 (Schleifen, Bedingungen, Readback) und 6.4 (Zeichnen) offenlassen, dazu die Tabelle in 9.2 (was auf der GPU nicht geht) und die Zeilen „GPU-fähig“ und „darf in `:exact` laufen“ in 9.4. Wo `kern.md` anders formuliert als `korpus/befunde.md`, gilt der Wortlaut dort; so sagt es die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“ Das betrifft E9, E10, E12, W7 und den Teil von E11, der die GPU betrifft. Dazu kommt, was das Paket Sammlungen hierher gegeben hat (sein Abschnitt „Nicht in diesem Paket“, vier Zeilen: was auf der GPU nicht geht; wie eine Warnung aus einem GPU-Körper ankommt und `:max` im Shader; Aggregate über Raster, `Seq` mit Grenze und `(range n :max m)`; `(Array T n)` als Typ eines `readback`), die offenen Punkte R2, R3, NR2, NR12 und NR13 aus `formal.md` Abschnitt 9 und die Annahme AN3 aus `formal.md` Abschnitt 3.

Aus dem Nachdenken über die Daten der Engine vom 13.12.2026 (Claude Doc „Was die Engine schon jetzt tragen sollte“) kommen drei Vorgaben: Wie ein Raster im Speicher liegt, ist nie sichtbar. Aggregate rechnen auf der GPU mit demselben festen Baum wie auf der CPU. Und jeder neue Satz wird darauf geprüft, ob er eine Speicherform oder eine Reihenfolge festlegt, die die Engine sonst frei wählen dürfte; dafür hat der Wortlaut am Ende eine eigene Spalte.

**Stand.** Auf `main` bei 6e3ba5e kennt das Modell kein Raster. Zu `(generate (rel 1.0) (fn [p] 0.25))` sagt `spec.py run` `not determined  library: Operator generate in Zeile 1`, ebenso zu `readback`, `select` und `texel`. An einem Pool ohne `:domain :cpu` hält es am Kasten `gpu-pools`, und wo ein Aggregat ein Raster bekommen könnte, am Kasten `rasters` (beide in 64-collections). Von den 19 nummerierten Sätzen in 6.1 bis 6.4 hat keiner eine Regel (`spec.py sources`: 34 von 110 Sätzen des Kerns haben eine). Entschieden sind schon COLL-15 (Werte fester Größe im GPU-Pool), COLL-38 (`fold` über einen Pool nur auf der CPU), COLL-44 (`:max` an `iterate` auf der CPU freiwillig), COLL-46 und COLL-52 (fester Baum der Aggregate), COLL-07 (Zustand über einer `Seq` nur auf der CPU), LET-03 (Vorwärtsverweise nur in `prev`), CYCLE-01 (ein Kreis läuft durch ein `prev`), PURE-03 (`readback` zählt als Zustand), ZS-10 und AN-02. Als `proposed` stehen NUM-01 und NUM-02 („auf der CPU wie auf der GPU“), NUM-11 (Rundung auf der CPU) und ENTER-05 (`(entered?)` im eigenen Zweig eines Texel-Operators).

**So liest du es.** F1 bis F5 sind Wurzelfragen: Ihre Antwort trägt viele Regeln. Die kleinen Fragen P1 bis P14, die Folgerungen Z1 bis Z13 und der Wortlaut N1 bis N34 bekommen nur dann eine eigene Karte, wenn die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht, wenn entschiedene Texte einander widersprechen, oder wenn das zweifelhaft ist (ADR-0047 Satz 1 und 2). Welche das sind, sagt der nächste Abschnitt: acht Karten, je eine Frage. Was keine Karte bekommt, entscheidest du mit dem Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden dieser Punkte einzeln.

Beispiele mit Rastern nennen ihre Bezugsgröße, etwa „bei 4 × 2“: vier Texel breit, zwei hoch. Ein Raster schreibe ich Zeile für Zeile, mit `|` zwischen den Zeilen: `[1.0 2.0 | 3.0 4.0]` ist ein Raster 2 × 2 mit der ersten Zeile 1.0, 2.0. Zahlen sind `Float` in binary32 (ADR-0017) und so geschrieben, wie das Modell sie zeigt. Gerechnet habe ich sie mit dem Modell auf `main`, wo es das schon kann (Listen, Summen), sonst mit Pythons `struct` (Format `f` für binary32, `e` für binary16).

**Zusagen.** ZS-10 sagt: „auf der CPU auf das Bit, auf der GPU so genau, wie zwei Rechner übereinstimmen“. Mit F1 A rechnet die Referenz auf der CPU jeden Wert auf das Bit; die GPU darf so weit abweichen, wie WGSL es erlaubt und, beim Filtern von `sample`, wie die GPU filtert, und die neue Annahme AN-03 nennt das. F3 legt die Reihenfolge der Aggregate fest; damit gibt ein Aggregat auf der CPU auf jedem Rechner dasselbe Bit, und die GPU wird an diesem Wert gemessen. Was ein Compiler für die GPU nach WGSL noch umordnen darf, deckt AN-03. Ausgenommen bleibt, was ZS-10 selbst ausnimmt: auf der GPU, „was an der Reihenfolge gleichzeitiger Schreiber hängt“, etwa additives Zeichnen in ein Float-Format. ZS-19 (Nie im selben Tick) berührt das Paket nicht. Die fünf Gesetze ZS-20 bis ZS-24 (ADR-0049, `proposed`) sprechen über Formen, deren Bedeutung das Paket nicht ändert; `(if true p p)` ist auch dann `p`, wenn `p` ein Raster ist, weil die Bedingung eines `if` ein Wert der CPU ist. Keine Antwort ändert eine versiegelte Entscheidung. Antwort A von P5 ändert die entschiedene Regel LET-03; deshalb hat P5 eine Karte, und das Paket bleibt Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen und die Konflikte: Punkte, an denen entschiedene Texte einander widersprechen, ohne dass entschiedener Text sagt, welcher gilt, oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht. Im Zweifel bekommt ein Punkt eine Karte, ebenso, wenn du es verlangst (ADR-0047 Satz 1 und 2). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Was das Modell für einen Wert auf der GPU rechnet | Wurzel: trägt P2, P3, P12 und N1, N2, N10 bis N12 | E12: „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ ADR-0017: „Auf der GPU gilt für die Genauigkeit der Rechnungen, was WGSL zusagt; Satz 11 legt nur die CPU fest.“ ZS-10 |
| 2 | F2 Was in einem GPU-Körper stehen darf | Wurzel: trägt N3, N4, P10, P11 und jede Form späterer Pakete | kern 6.1 Nr. 2: „Die Liste steht in Abschnitt 9.2.“ kern 9.4, Zeile „GPU-fähig“: „Körper in der Teilmenge für WGSL (W7)“ |
| 3 | F3 Reihenfolge der Aggregate über einem Raster | Wurzel; legt mit Absicht eine Reihenfolge fest | E2: „Parallel sind nur benannte Aggregate mit fester Baum-Reihenfolge“; COLL-52; E9 Regel 1: „Aggregate liefern das Raster mit null Dimensionen.“ |
| 4 | F4 Was „oberste Ebene“ heißt | Wurzel und Zweifel: Die Probe liest es enger als die Empfehlung | kern 6.3 Nr. 2 bis 4; E12: „Nur auf oberster Ebene.“; Fehlerkorpus W03 (eine Textur je Element ist erlaubt, mit Warnung) |
| 5 | F5 Koordinatenraum in 2D | offen als eigene Entscheidung | E12: „Offen als eigene Entscheidung: Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit).“ kern 6.4 Nr. 4: „Offen: der Koordinatenraum für 2D (E12).“ |
| 6 | P4 Woher eine Island ihre Bezugsgröße nimmt | Zweifel: was „Ausgang“ und „sonst“ heißen; dazu ein Konflikt mit ISLAND-12 im Paket Islands (PR 165), das `:size` nicht unter den Wörtern im Kopf einer Island führt | E9 Regel 12: „Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`).“ |
| 7 | P5 Ein Kreis, der nur durch `readback` läuft (Probe NR2) | Konflikt: Antwort A ändert die entschiedene Regel LET-03 | kern 4.1 Nr. 4 (LET-03): „Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ kern 4.1 Nr. 5: „`readback` zählt für die Kausalität wie `prev` (E10).“ |
| 8 | P6 Was `readback` ohne Echtzeit liefert | Zweifel: Welche „Soll-Verzögerung“ `:latest` hat, sagt kein Text | E10: „`:latest` (Standard) oder `:delay k` (genau k Ticks; …)“, „Beim Rechnen ohne Echtzeit wartet Readback auf seine Soll-Verzögerung.“ |

Ohne Karte bleiben P1 bis P3 und P7 bis P14, die Folgerungen und der übrige Wortlaut: Sie folgen entschiedenem Text, oder sie ergänzen ihn, wo keiner spricht, ohne etwas Entschiedenes zu ändern. Zweifel hatte ich bei P2 (Format auch an einem Zwischenwert), P8 (wann zwei Größen beim Übersetzen ungleich sind) und P11 (Grenzen von Schleifen im GPU-Körper); jede folgt dem Wortlaut der Befunde, deshalb keine Karte. Siehst du das anders, bekommt der Punkt eine.

## Was schon gilt

| Satz | Quelle | im Korpus |
| --- | --- | --- |
| Den Ort eines Werts bestimmt sein Typ, den Ort einer Rechnung die Stelle. GPU-Werte sind Raster und Pools ohne `:domain :cpu`; GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit `:gpu`. Der Compiler verlegt nichts auf die CPU und fügt keinen `readback` ein; Übergänge sind sichtbar; Optimierungen verschieben nur, was keinen Zustand trägt | kern 6.1, W7 | `02`, `05`, `06`, `17` |
| Ein Raster hat null, zwei oder drei Dimensionen, je nach Typ der Größe; kein `for-each` über Pixel; `generate` ist die Grundform; Lifting über `texel` nur für Texel-Operatoren; `if` und `match` werden nicht geliftet, pro Pixel wählt `select`; Größen müssen gleich sein; jede Island hat eine Bezugsgröße; jeder Ausdruck ist ein fertiges Raster; Zustand pro Pixel ist `prev` auf dem ganzen Raster; Records als Texel, Randregel, Formate, `sample` | kern 6.2, E9 | `05`, `06`, `17`, `24`, `27` |
| Zahl und Reihenfolge der Passes, Größen und Formate liegen auf der CPU; `iterate`, `iterate-until` und `fold` sind im Delegate eine Schleife im Shader, auf oberster Ebene über Raster eine Folge von Passes; ohne Literal ist `:max` Pflicht; Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler; `readback` mit Startwert, `:latest` oder `:delay k`, nicht in `:exact`; `readback` ist Zustand und läuft mit seinem Kontext | kern 6.3, E10, Nachtrag NE Schritt 3 | `27`, `32`, `02` |
| Ein Pool liegt auf der GPU, außer er trägt `:domain :cpu`; er trägt Werte fester Größe; `for-each` über belegte Plätze ohne `:key`; `fold` nur auf der CPU; kein `for-each` über zwei Pools; Ereignisse aus dem Pool nur als Zahl über `readback` | E11, W7, COLL-15, COLL-38 | `02`, `17`, `26` |
| Geometrie ist unveränderlich und in Delegates nie lesbar; `draw` ist ein eingebauter Operator mit Slots auf Ebenen, `:into` und vier Arten zu mischen; `Color` ist linear und vormultipliziert; für `draw` prüft lavapipe mit Golden Images, „CPU gegen GPU“ gilt für `generate`, Lifting und Pools | kern 6.4, E12 | `02`, `07`, `15` |
| Was auf der GPU nicht geht, ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung: 16 Zeilen | kern 9.2 | Fehlerkorpus F07, F09, F11, F14, F16 bis F18; Probe F37 bis F39, F52, F57 bis F61, F64 bis F66, F75, F77 bis F81 |
| Im GPU-Körper scheitert nichts: `!` und `raise` sind dort ein Fehler, Zugriffe außerhalb folgen `:edge`; von `catch` heißt es „in einem GPU-Körper steht es nicht“ | NE 5.2b Folge 3, NE3 Nr. 3 (`ne-abschluss.md` Block 1) | Probe F37 |
| Was ein `fn` einfängt, wird auf der GPU ein Uniform (fester Größe) oder eine gebundene Textur (Raster); was in einem GPU-Körper nicht lesbar ist, ist auch eingefangen ein Fehler. Derselbe `fn` läuft auf CPU und GPU | NF Schritt 1 Nr. 8 und 12 | `24` |
| `Int` in 32 Bit und `Float` in binary32 auf CPU und GPU; ein Literal hat auf beiden dieselben Bits; ein Raster speichert seine Texel im Format von kern 6.2 Nr. 7 | ADR-0017 | |
| Der Delegate von `generate` und Texel-Operatoren sind rein (Meldung `E-LIFT-02`), Slots von `draw` rein wie Delegates; ein Code je Stelle | kern 9.1, PURE-35 | Fehlerkorpus F11 |
| Die Zahlen von `explain` gehören nicht zur Bedeutung des Programms | kern 6.5, E10 | |
| Die Engine gibt dieselben Werte wie das Modell, „auf der CPU auf das Bit“ | ADR-0054 Satz 2, auf der Karte entschieden am 13.12.2026, Eintrag folgt | |

## Wurzelfragen

### F1 Was das Modell für einen Wert auf der GPU rechnet

**Empfehlung.** A: Für jeden Wert auf der GPU rechnet das Modell, was die Referenz auf der CPU rechnet: nach den Sätzen der Zahlen, die für die CPU gelten (ADR-0017 mit NUM-11, ADR-0020 bis ADR-0022), mit den Bits der Bibliothek, die die offene Frage NR-77 für die CPU klärt, und mit jedem Raster im Format seines Texel-Typs (P2). Die GPU darf davon so weit abweichen, wie WGSL es erlaubt: jeder Schritt mit seiner Genauigkeit, dazu umgeordnete und zusammengefasste Schritte, und beim Filtern von `sample`, für das WGSL keine Genauigkeit nennt, so weit, wie die GPU filtert. Die neue Annahme AN-03 nennt das. `draw` rechnet das Modell nicht.

**Warum es offen ist.** Dass es eine Referenz auf der CPU gibt, ist entschieden: E12 sagt „"CPU gegen GPU" gilt für `generate`, Lifting und Pools“, und NE9 Punkt 5 sagt für den Debugger: „Die Werte rechnet der Referenz-Interpreter auf der CPU, den es als Orakel für `generate`, Lifting und Pools gibt (E12, Prüfung); daneben steht der Wert der GPU. Ein Unterschied zeigt einen Fehler in der Übersetzung oder die Grenze der Genauigkeit.“ NE 8.1 Punkt 8 ergänzt dazu: „Die CPU-Referenz für einen Texel oder ein Element sieht nicht, was andere Elemente im selben Pass schreiben“. Welche Zahlen diese Referenz gibt, sagt kein Text. ADR-0017 legt die Formate für beide Seiten fest, die Rundung aber nur für die CPU: „Auf der GPU gilt für die Genauigkeit der Rechnungen, was WGSL zusagt; Satz 11 legt nur die CPU fest.“ WGSL lässt bei `+`, `-` und `*` jede der beiden Nachbarzahlen zu („No rounding mode is specified. An implementation may round an intermediate result up or down.“), bei `/` 2,5 ULP, bei `sin` einen absoluten Fehler bis 2⁻¹¹, und beim Umwandeln in ein Format mit weniger Bits wieder beide Nachbarn („different instances of such a conversion may choose differently“). Es darf Schritte außerdem umordnen („An implementation may reassociate operations.“) und zusammenfassen, wenn das Ergebnis mindestens so genau bleibt („An implementation may fuse operations if the transformed expression is at least as accurate as the original formulation.“); für das Filtern von Texturen nennt es keine Genauigkeit. ADR-0054 Satz 2 verlangt von der Engine denselben Wert „auf der CPU auf das Bit“ und schweigt zur GPU.

**Antworten.**

- **A** (Empfehlung) Referenz nach den Sätzen der CPU; die GPU weicht höchstens so weit ab, wie WGSL es erlaubt (AN-03).
- **B** Das Modell gibt einem Wert auf der GPU keine Zahl. Es prüft nur, was wo stehen darf, und hält an jedem Wert auf der GPU an einem Kasten. Ihre Referenz schreibt die Engine selbst, neben dem Modell.
- **C** Das Modell rechnet für jeden Wert auf der GPU ein Intervall: die kleinste und die größte Zahl, die WGSL zulässt. Ein Wert der GPU ist richtig, wenn er darin liegt.

**Beispiele.** Bei 2 × 1 liegt `p.uv.x` bei 0.25 und 0.75 (P1). Für C nehme ich `p.uv` als genau an; rechnet die Engine es auf der GPU mit `/`, ist auch `p.uv` ein Intervall.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(generate (rel 1.0) (fn [p] (* 0.1 (+ p.uv.x 2.75))))` | `[0.30000001192092896 0.3499999940395355]`; eine GPU darf je Texel auch die andere Nachbarzahl geben, 0.29999998211860657 oder 0.3500000238418579 | nicht bestimmt (Kasten) | Texel 1: 0.29999998211860657 bis 0.30000001192092896; Texel 2: 0.3499999940395355 bis 0.3500000238418579 |
| `(generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))`, Texel-Typ `Color`, gespeichert in 16 Bit | jeder Kanal 0.0999755859375, die nächste Zahl in binary16; eine GPU darf auch 0.10003662109375 geben | nicht bestimmt | 0.0999755859375 bis 0.10003662109375 |
| `(mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)` bei 4 × 1 | 0.5: (0.125 + 0.375) + (0.625 + 0.875) = 2.0, geteilt durch 4 | nicht bestimmt | 0.4999999403953552 bis 0.5000000596046448: die Summe ist genau, aber `/` darf auf der GPU 2,5 ULP abweichen |
| `05-raymarch`: 96 Schritte `iterate-until` je Pixel | jeder Pixel ein Wert auf das Bit | nicht bestimmt | ein Intervall, das mit jedem der 96 Schritte wächst |

Die Zahlen der ersten Zeile: 0.1 ist in binary32 0.10000000149011612. Mal 3.0 ergibt genau 0.30000000447034836; das liegt zwischen den Nachbarn 0.29999998211860657 und 0.30000001192092896, und die nächste ist die obere. Mal 3.5 ergibt genau 0.3500000052154064, zwischen 0.3499999940395355 und 0.3500000238418579; die nächste ist die untere.

**Gründe.** Die Referenz ist entschieden (E12, NE9); offen ist nur ihre Zahl, und das Modell ist der Ort, an dem steht, was herauskommen muss (`AGENTS.md` Regel 11). Mit A ist der Code des Modells für einen Körper auf der GPU derselbe wie auf der CPU, je Texel ausgeführt; dasselbe gilt für die Engine, deren erster Schritt eine Referenz auf der CPU ist (ADR-0053, „A auf dem Rückgrat“). Eine zweite Referenz in der Engine wäre die zweite Liste erwarteter Werte, die ADR-0054 zu Satz 1 ausschließt („Es gibt keine zweite Liste erwarteter Werte, die neben dem Modell gepflegt wird“). Literale und Werte, die von der CPU zur GPU gehen, haben schon heute auf beiden Seiten dieselben Bits (ADR-0017); nur die Schritte runden verschieden.

**Gegenposition.** B: Es ist heute weniger zu bauen, und die GPU trifft die Bits ohnehin nie ganz; eine Referenz, die genauer aussieht als jede GPU, kann täuschen, etwa beim Filtern von `sample`, das die Hardware mit wenigen Bits rechnet. C sagt genau, was erlaubt ist, braucht aber für jede Funktion der Bibliothek und jedes Format eine Schranke, müsste jede Reihenfolge abdecken, in die WGSL die Schritte umordnen darf, und die Intervalle werden über Schleifen so breit, dass sie nichts mehr prüfen.

**Folgen.** Unter A: N1, N2 (die Annahme AN-03), P2 (Format an jedem Raster), P3 (Referenz von `sample`), P12 (Warnungen). Wie die Engine ihre Werte von der GPU gegen das Modell misst, kommt mit dem Schritt der Engine, der die GPU bringt (ADR-0053, Schnitt C oder B), nicht in dieses Paket. Ruft ein Körper auf der GPU eine Funktion der Bibliothek, hält das Modell, bis NR-77 beantwortet ist, wie auf der CPU am Kasten `library`. Unter B: kein N1 und N2, die Kästen bleiben, und P2, P3 und F3 betreffen nur noch die Engine. Unter C: ein Intervall für jeden Operator der Bibliothek und für jedes Format, bevor das Modell rechnet.

### F2 Was in einem GPU-Körper stehen darf

**Empfehlung.** A: Die Liste in kern 9.2 ist abgeschlossen. Was sie nicht nennt und was kein anderer entschiedener Text dort verbietet, darf in einem GPU-Körper stehen, und die Engine übersetzt es. Ergänzt wird nur, was entschiedene Texte außerhalb von 9.2 für den GPU-Körper schon sagen (`!`, `raise`, `catch` und `try` nach NE 5.2b, N4). Bringt ein späteres Paket eine neue Form, sagt es in einem eigenen Satz, ob sie in einem GPU-Körper stehen darf.

**Warum es offen ist.** kern 6.1 Nr. 2 sagt „Die Liste steht in Abschnitt 9.2.“, und W7 hat „die Liste dessen, was auf der GPU nicht geht“ vorgemerkt: eine Liste der Verbote. kern 9.4 nennt „GPU-fähig“ dagegen „Körper in der Teilmenge für WGSL (W7)“, und `formal.md` vermerkt: „die Teilmenge für WGSL ist nicht bestimmt“. Eine Teilmenge ist eher eine Liste dessen, was geht. Was keine der 16 Zeilen nennt, etwa ein Enum mit Payload als Zwischenwert, ist unter der einen Lesart erlaubt, unter der anderen nicht.

**Antworten.**

- **A** (Empfehlung) Liste der Verbote, abgeschlossen; jede neue Form bringt ihre Zeile mit.
- **B** Liste des Erlaubten: In einem GPU-Körper stehen nur Werte der Texel-Typen (Zahlen, Vektoren, Farben, `Bool`, Enums ohne Payload, Records daraus), `let`, `if`, `match`, `select`, Feldzugriffe, Aufrufe GPU-fähiger Operatoren, `texel`, `sample`, Schleifen mit Grenze über einer `Seq` und Gelesenes fester Größe. Alles andere ist ein Fehler, bis eine Regel es erlaubt.

**Beispiele.** Bei 2 × 1.

| Programm | A | B |
| --- | --- | --- |
| `(defenum Form (Kreis (r Float)) (Punkt))` und `(generate (rel 1.0) (fn [p] (match (if (< p.uv.x 0.5) (Kreis 0.25) (Punkt)) ((Kreis r) r) ((Punkt) 0.0))))` | `[0.25 0.0]`: Ein Enum mit Payload darf im Körper entstehen und zerlegt werden; Texel wird es nie, weil es kein Texel-Typ ist (E9 Regel 7) | Fehler: ein Enum mit Payload ist kein Texel-Typ |
| eine Form, die ein späteres Paket bringt, etwa ein Übergang aus kern 8, in einem `generate` | erlaubt, außer ihr Paket sagt es anders | ein Fehler, bis eine Regel sie erlaubt |
| `(generate (rel 1.0) (fn [p] (count (format "{}" p.uv.x))))` (Probe F77) | `E-GPU-04`: Strings stehen in 9.2 | `E-GPU-04` |
| `(generate (rel 1.0) (fn [p] (div! 1.0 p.uv.x)))` (Probe F37) | `E-GPU-05` nach NE 5.2b (N4) | `E-GPU-05` |

**Gründe.** Die entschiedenen Texte richten eine Liste der Verbote ein: Jede Zeile ist ein Fehler „an der Stelle, die es verlangt, mit dem Ausweg in der Meldung“ (kern 9.2, W7 Regel 2), und W7 Regel 4 prüft die Zusage `:gpu` gegen „etwas, das auf der GPU nicht geht“. Die Reinheit schließt in jedem Delegate schon Zustand und Wirkungen aus (kern 9.1); was dann noch übrig ist, sind Werte und reine Rechnung, und dafür ist die Engine da. Das hält die Sprache offen: Wer etwas Neues ausprobiert, stößt nur auf ein Verbot, das einen Grund hat und einen Ausweg nennt.

**Gegenposition.** B ist sicherer: Eine neue Form ist auf der GPU verboten, bis jemand sie prüft, und der Node-Browser zeigt nur, was sicher übersetzt wird (W7, Werkzeuge). Der Preis: Jede Form und jeder Operator der Bibliothek braucht eine Freigabe, und eine vergessene Freigabe bricht Programme, die auf der GPU gut liefen.

**Folgen.** Unter A: N3 und N4; jedes spätere Paket hat eine Zeile „auf der GPU“. Unter B: eine Liste des Erlaubten als eigene Regel, und jede Zeile von 9.2 bleibt als Meldung mit Ausweg für die häufigsten Fehler.

### F3 Reihenfolge der Aggregate über einem Raster

**Empfehlung.** A: Ein Aggregat über einem Raster nimmt die Texel nach steigendem `x`, dann `y`, dann `z`, also Zeile für Zeile, und rechnet über diese Folge wie über eine Liste, mit dem Baum von COLL-52. Das ist die Bedeutung auf CPU und GPU; die GPU weicht davon wie bei jeder Rechnung nur so weit ab, wie AN-03 es zulässt (F1).

**Warum es offen ist.** E2: „Parallel sind nur benannte Aggregate mit fester Baum-Reihenfolge“. Für Listen und Pools auf der CPU ist der Baum entschieden (COLL-52: „`sum` und `mean` addieren Nachbarn paarweise, Stufe für Stufe, und ein übriges letztes Element geht unverändert eine Stufe höher.“). Ein Raster ist aber keine Folge, sondern ein Wert in zwei oder drei Dimensionen (E9: „Eine Textur ist ein Wert auf einem Raster, keine Sammlung.“); welche Texel „Nachbarn“ sind, sagt kein Text. Die Reihenfolge ändert die Bits, und ZS-10 verlangt auf der CPU dasselbe Bit.

**Antworten.**

- **A** (Empfehlung) Zeile für Zeile, dann der Baum von COLL-52, auf CPU und GPU dieselbe Bedeutung.
- **B** Auf der GPU ist der Baum frei: Die Engine wählt ihn, und was er ändert, zählt zur Ungenauigkeit der GPU. Nur die Referenz rechnet Zeile für Zeile.
- **C** Ein Baum in zwei Dimensionen, wie bei einer Mip-Kette: Je 2 × 2 Texel werden ein Texel der nächsten Stufe (`(a + b) + (c + d)`, erst die obere Zeile), ein übriger Rand geht unverändert höher.

**Beispiel.** Ein Raster 3 × 2, `[100000000.0 1.0 -100000000.0 | 1.0 1.0 1.0]`, etwa bei 3 × 2 aus `(generate (rel 1.0) (fn [p] (if (= p.px.y 1) 1.0 (if (= p.px.x 0) 100000000.0 (if (= p.px.x 2) -100000000.0 1.0)))))`, und darüber `sum`.

| Antwort | Folge der Summanden | Ergebnis |
| --- | --- | --- |
| A | 100000000.0, 1.0, -100000000.0, 1.0, 1.0, 1.0 | 2.0 |
| B | in der Referenz wie A; auf der GPU je nach Baum der Engine, Spalte für Spalte etwa 100000000.0, 1.0, 1.0, 1.0, -100000000.0, 1.0 | Referenz 2.0, GPU 2.0 oder 0.0 |
| C | Stufe 1: (100000000.0 + 1.0) + (1.0 + 1.0) und, als Rand, -100000000.0 + 1.0; Stufe 2: die beiden | 0.0 |

Die beiden Folgen aus A und B hat das Modell auf `main` gerechnet: `(sum [100000000.0 1.0 -100000000.0 1.0 1.0 1.0])` ergibt 2.0, `(sum [100000000.0 1.0 1.0 1.0 -100000000.0 1.0])` ergibt 0.0. Ein Float in binary32 hat bei 10⁸ einen Abstand von 8 zur nächsten Zahl; 100000000.0 + 1.0 ist deshalb wieder 100000000.0, und das zeigt, warum die Reihenfolge zählt.

**Gründe.** Mit A gilt für Listen und Raster derselbe Baum, und die Engine braucht eine Reduktion, nicht zwei. Er lässt sich auf der GPU in Blöcken rechnen: Jeder Block aus 2^k benachbarten Elementen in Zeilenfolge ist ein Teilbaum; das ist am 13.12. für 3000 Längen und jede Blockgröße von 2 bis 256 ohne einen abweichenden Bit nachgerechnet (Claude Doc „Was die Engine schon jetzt tragen sollte“, Punkt 3). Auf der CPU gibt dann jeder Rechner dasselbe Bit, und die Referenz zeigt den Wert, den die GPU treffen soll. Die Engine schreibt die Reduktion in dieser Reihenfolge; dass ein Compiler für die GPU Schritte noch umordnen darf, deckt AN-03 wie bei jeder anderen Rechnung.

**Gegenposition.** B lässt der Engine die schnellste Reduktion der jeweiligen GPU (Untergruppen von 32 oder 64, Atomics). C passt zu Kacheln im Speicher und zu Mip-Ketten. A legt eine Reihenfolge fest, die die Engine sonst frei wählen könnte; das ist Absicht, weil an ihr die Bits hängen, und es legt keinen Speicher fest: Die Engine darf Texel in Kacheln halten und trotzdem in Zeilenfolge reduzieren.

**Folgen.** N5 (Reihenfolge über Rastern), Z5 (Platzordnung über GPU-Pools). Unter B bleibt die Reihenfolge eine Sache der Engine und ZS-10 braucht auf der GPU die Ausnahme der Reihenfolge; unter C ein eigener Baum für Raster neben COLL-52.

### F4 Was „oberste Ebene“ heißt

**Empfehlung.** A: „Oberste Ebene“ ist jede Stelle außerhalb eines GPU-Körpers, also die CPU (W7 Regel 1: „Alles andere liegt auf der CPU.“). Ein `readback` oder ein `draw` darf deshalb auch im Körper eines `defop`, in einem Zweig, in einem `every-when` und im Körper eines `for-each` über eine Sammlung der CPU stehen; in einem `fn` verbietet ein `readback` schon die Reinheit, weil es Zustand ist (PURE-03, `E-REIN-01`).

**Warum es offen ist.** Sechs entschiedene Stellen benutzen das Wort, keine erklärt es: kern 6.3 Nr. 2 („im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes“, „Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler“), Nr. 3 („auf oberster Ebene ein CPU-Wert, im Körper eines `for-each` über einen GPU-Pool der Wert des Elements“; „Ein `if` auf oberster Ebene spart den Pass“), Nr. 4 („`(readback g start)` steht nur auf oberster Ebene“), E12 („Nur auf oberster Ebene.“ beim Mischen von `draw`) und kern 9.2 (`E-GPU-02`). Die Probe liest es enger: Bei ihr ist im Körper jedes `fn` und jedes `for-each` nicht mehr oberste Ebene (`fuga_check.py`, `top=False`).

**Antworten.**

- **A** (Empfehlung) Oberste Ebene ist die CPU: jede Stelle außerhalb eines GPU-Körpers.
- **B** Oberste Ebene ist, was einmal je Tick seines Kontexts läuft: außerhalb jedes GPU-Körpers, jedes `fn` und jedes `for-each`-Körpers, wie in der Probe.
- **C** Oberste Ebene ist wörtlich der Körper einer Island, außerhalb jedes Operators.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(defop pegel [(bild (Texture Float))] -> Float (readback (mean bild :else 0.0) 0.0))` | erlaubt | erlaubt (der Körper eines `defop` zählt in der Probe als oberste Ebene) | `E-GPU-13` |
| `(for-each [k kameras] (readback (mean (texture k) :else 0.0) 0.0))`, `kameras` eine Liste | erlaubt: ein `readback` je Element, mit Zustand je Element wie jeder Zustand im Körper | `E-GPU-13` | `E-GPU-13` |
| Fehlerkorpus W03: `(for-each [s (port world strokes)] (|> (draw-stroke s) (blur 2.0)))` | erlaubt, mit der Warnung `W-KOSTEN-01`, wie W03 es erwartet | ein Fehler, sobald `draw-stroke` über `draw` zeichnet; widerspricht W03 | wie B |
| `(iterate a n (fn [t i] (blur t 1.0)))` in einem `every-when`-Körper, `a` eine Textur | eine Folge von Passes, die nur läuft, wenn der Körper läuft | ebenso | ein Fehler oder eine Schleife im Shader; der Text sagt nicht, was |

**Gründe.** Die Stellen stellen „oberste Ebene“ jedes Mal einem GPU-Körper gegenüber: dem Delegate (Schleife im Shader), dem Körper eines `for-each` über einen GPU-Pool (der Wert des Elements). E12 kennt „Ebenen“ als Orte: „Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel“; die oberste davon ist die CPU. Und der Fehlerkorpus erlaubt mit W03 eine Textur je Element im `for-each` über eine Liste, mit Warnung; unter B wäre das ein Fehler.

**Gegenposition.** B hält teure Dinge aus Schleifen heraus: Ein `readback` je Element einer langen Liste kostet je Element einen Weg zurück. Dafür gibt es unter A die Warnung `W-KOSTEN-01` und `explain`.

**Folgen.** N6, und mit ihm die Regeln aus kern 6.3 Nr. 2 bis 4 und E12 wortgleich (Z1). Unter B: eine Regel, die `readback` und `draw` in `fn` und `for-each` verbietet, und W03 wird ein Fehler. Unter C: `readback` nur im Körper einer Island; Operatoren wie `pegel` gehen nicht.

### F5 Koordinatenraum in 2D

**Empfehlung.** A: Ein Raum für `generate`, `sample` und `draw`: `(0, 0)` liegt an der äußeren Ecke des ersten Texels (`p.px` gleich `(0, 0)`), `(1, 1)` an der gegenüberliegenden Ecke; `x` wächst mit `p.px.x`, `y` mit `p.px.y`, und die erste Zeile liegt oben, wie bei Texturen und Bildern in WebGPU. Beide Richtungen gehen von 0 bis 1.

**Warum es offen ist.** E12: „Offen als eigene Entscheidung: Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit).“ Wo die erste Zeile liegt und wohin `y` wächst, sagt auch kein Text. Der Korpus ist sich nicht einig: `12-kunde` setzt das Logo bei `(vec2 0.5 0.3)` über die Begrüßung bei `(vec2 0.5 0.7)`, `36-bedienung` einen Gruß bei `(vec2 0.5 0.1)`, beides liest sich als 0 bis 1 mit `y` nach unten. `02-partikel` lässt Partikel bei `(vec2 0 0)` entstehen und in alle Richtungen fliegen, mit der Schwerkraft `(vec2 0 -0.3)`: Ursprung in der Mitte, `y` nach oben.

**Antworten.**

- **A** (Empfehlung) 0 bis 1 in beiden Richtungen, Ursprung an der Ecke der ersten Zeile, `y` nach unten; derselbe Raum wie `p.uv`.
- **B** Höhe als Einheit, Ursprung an derselben Ecke, `y` nach unten: `x` geht von 0 bis Breite durch Höhe, `y` von 0 bis 1. `p.uv` bleibt 0 bis 1.
- **C** Höhe als Einheit, Ursprung in der Mitte, `y` nach oben, wie in vvvv und in vielen Shadern nach dem Umrechnen: `y` von −1 bis 1 hat die Höhe 2, `x` geht entsprechend weiter. `p.uv` bleibt 0 bis 1 an der Ecke.

**Beispiele.** Ein Ziel 1920 × 1080, also Seitenverhältnis 16:9.

| Was | A | B | C |
| --- | --- | --- | --- |
| ein Punkt bei `(vec2 0.5 0.5)` | Pixel (960, 540), die Mitte | Pixel (540, 540), links der Mitte | Pixel (1230, 270), rechts oben von der Mitte |
| ein Kreis mit Radius 0.1 | eine Ellipse, 192 Pixel breit und 108 hoch (Radius) | rund, Radius 108 Pixel | rund, Radius 54 Pixel |
| `p.uv` des Texels (3, 1) bei 4 × 2, und ein Punkt, der bei dieser Lage gezeichnet wird | (0.875, 0.75); der Punkt trifft genau diesen Texel | (0.875, 0.75); der Punkt trifft Texel (1, 1) | (0.875, 0.75); der Punkt trifft Texel (2, 0) |
| `02-partikel`, Partikel bei `(vec2 0 0)` | entstehen in der Ecke links oben; die Schwerkraft `(vec2 0 -0.3)` zieht nach oben, der Korpus wird nachgezogen | wie A | entstehen in der Mitte, fallen nach unten, wie geschrieben |

**Gründe.** `p.uv` ist schon entschieden (E9 Regel 6) und heißt überall 0 bis 1; mit A treffen sich `generate` und `draw` Texel für Texel, ohne Umrechnung. Die Ecke der ersten Zeile oben ist die Lage von Texturen, Bildern und dem Ergebnis eines `readback` in WebGPU, also kehrt sich zwischen Raster, Bild und Bildschirm nichts um. Seitenverhältnis und Mitte sind ausdrücklich: über `:fit` am Ausgang (E9 Regel 12) und eine Umrechnung in der Bibliothek.

**Gegenposition.** C ist das, was Leute aus vvvv und aus Shadern kennen, und runde Formen bleiben auf jeder Wand rund, auch auf einer LED-Wand im Verhältnis 32:9; `02-partikel` liest sich so. B hält Formen rund und den Ursprung dort, wo Bilder ihn haben. Unter B und C gibt es zwei Räume, `p.uv` für Raster und einen für `draw`, und jede Verbindung braucht eine Umrechnung.

**Folgen.** N9 (die Mitte des Texels) und N7 (der Raum). Unter A werden `02-partikel` und andere Programme mit Mitte nachgezogen. Unter B oder C bekommt `draw` einen eigenen Raum, und P1 sagt, wie `p.uv` dorthin kommt.

## Kleine Fragen

| Nr. | Frage | Empfehlung, kurz | Karte |
| --- | --- | --- | --- |
| P1 | Was `p` trägt | `.px` und `.size` ganzzahlig, `.px` ab 0; `.uv` und `.uvw` sind die Mitte des Texels | nein |
| P2 | Format auch an einem Zwischenwert | ja, an jedem Raster; die Referenz rundet zur nächsten, bei Gleichstand zur geraden Zahl | nein |
| P3 | Referenz von `sample` mit Filter | bilinear zwischen den vier nächsten Texelmitten, Gewichte in binary32 | nein |
| P4 | Woher eine Island ihre Bezugsgröße nimmt | `:size`, sonst der erste Ausgang, an den sie mit `output` ein Raster schreibt, sonst `E-GROESSE-02` | 6 |
| P5 | Ein Kreis, der nur durch `readback` läuft (Probe NR2) | Vorwärtsverweise auch in `readback` | 7 |
| P6 | Was `readback` ohne Echtzeit liefert | `:delay k` genau k Ticks; `:latest` ohne Echtzeit den Wert des Ticks davor | 8 |
| P7 | Größen und ihre Rundung | `(rel k)` mal k, abgerundet, mindestens 1; eine feste Größe in 2D bleibt offen (NR-79) | nein |
| P8 | Wann zwei Größen beim Übersetzen verschieden sind (Probe R3) | bei anderer Dimension oder verschiedenen Zahlen im Text, dann `E-GROESSE-01`; sonst prüft die Laufzeit | nein |
| P9 | Was die Randregeln außerhalb geben | `:zero` der neutrale Wert, `:wrap` modulo, `:mirror` mit doppeltem Randtexel; ein Enum bei `:zero` bleibt offen (NR-80) | nein |
| P10 | Wie eine Liste in einen GPU-Körper kommt (Probe NR12, NR13) | nur über `(bounded liste n)` | nein |
| P11 | Grenzen von Schleifen im GPU-Körper | jede Schleife braucht eine Grenze, die beim Übersetzen feststeht; `range` bekommt `:max` | nein |
| P12 | Wie eine Warnung aus einem GPU-Körper ankommt | eine Meldung je Ausdruck und Tick, mit der Zahl der Texel | nein |
| P13 | Was `readback` von einem Volumen oder einem Pool liefert | bleibt offen (NR-78) | nein |
| P14 | Ein Wert der GPU, wo die CPU einen braucht | als Bedingung `E-LIFT-01`, als Schrittzahl, Abbruch oder Größe `E-GPU-02`; Ausweg `readback` | nein |

### P1 Was `p` trägt

**Empfehlung.** `p.px` ist die Lage des Texels, ganzzahlig und ab 0 gezählt: `IVec2` in einer Textur, `IVec3` in einem Volumen, wie `17-rauch` es vermerkt („`v.px` ist IVec3, `v.uvw` ist Vec3“). `p.size` ist die Größe des Rasters im selben Typ. `p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, in `Float`.

**Warum.** E9 Regel 6 nennt nur die Namen: „`p` mit `.px`, `.uv`/`.uvw`, `.size`“. Die Mitte ist die Stelle, an der `sample` den Texel ohne Mischen liest (P3), und an ihr treffen sich `generate` und `draw` (F5).

**Beispiel.** Bei 4 × 2: Texel (0, 0) hat `p.px` (0, 0) und `p.uv` (0.125, 0.25); Texel (3, 1) hat `p.px` (3, 1) und `p.uv` (0.875, 0.75); `p.size` ist (4, 2). In einer Textur gibt es kein `p.uvw`, in einem Volumen kein `p.uv`.

### P2 Format auch an einem Zwischenwert

**Empfehlung.** Jedes Raster hält seine Texel im Format ihres Typs (E9 Regel 15), auch ein Zwischenwert, den keine Zelle und kein Ausgang hält. In ein Format mit weniger Bits rundet die Referenz zur nächsten Zahl, bei Gleichstand zu der mit gerader letzter Stelle, wie NUM-11 auf der CPU.

**Warum.** E9 Regel 10: „Jeder Ausdruck bedeutet ein fertiges Raster; Verschmelzen ist Optimierung“, und eine Optimierung ändert das Ergebnis nur „im zugesagten Rahmen“ (W7 Regel 6). Hinge das Format daran, was die Engine verschmilzt, hinge der Wert an einer Optimierung. Das Format ist eine Sache des Typs, nicht des Speichers: Es legt fest, welche Zahlen ein Texel haben kann, nicht, wo er liegt. Ein verschmolzener Shader hält es billig ein (WGSL hat dafür `quantizeToF16`).

**Beispiel.** `c` ist `(generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))` mit dem Texel-Typ `Color`, also 16 Bit je Kanal. Ein Kanal von `c` ist 0.0999755859375. `(* c 3.0)` ergibt genau 0.2999267578125; das liegt genau zwischen den Nachbarn 0.2998046875 und 0.300048828125 in binary16, und die gerade ist die untere: 0.2998046875. Ohne Format am Zwischenwert, in einem Shader verschmolzen, wäre es 0.1 mal 3.0 in binary32, 0.30000001192092896, und erst am Ende in 16 Bit: 0.300048828125.

**Gegenposition.** Nur Raster, die etwas hält (eine Zelle, ein Ausgang, ein `readback`), haben ihr Format; dazwischen wird in binary32 gerechnet. Das ist genauer und auf der GPU der übliche Weg, macht aber den Wert davon abhängig, was die Engine zu einem Pass verschmilzt.

### P3 Referenz von `sample` mit Filter

**Empfehlung.** Die Referenz mischt die vier nächsten Texelmitten bilinear, im Volumen die acht nächsten trilinear, mit Gewichten in binary32 aus der Lage nach F5. Nachbarn außerhalb folgen `:edge` (P9). GPUs rechnen die Gewichte beim Filtern oft mit wenigen Bits, und WGSL nennt dafür keine Genauigkeit; was das ausmacht, fällt unter AN-03.

**Beispiel.** Raster 2 × 1 `[0.0 1.0]`, die Mitten liegen bei `x` 0.25 und 0.75. `(sample r (vec2 0.5 0.5))` ergibt 0.5; `(sample r (vec2 0.25 0.5))` genau 0.0; `(sample r (vec2 0.375 0.5))` 0.25; `(sample r (vec2 0.1 0.5))` mit `:clamp` 0.0, weil der linke Nachbar außerhalb der Randtexel ist.

### P4 Woher eine Island ihre Bezugsgröße nimmt (Karte 6)

**Empfehlung.** A: Steht `:size` im Kopf der Island, ist es ihre Bezugsgröße; sonst die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt. Hat sie keinen, ist ein `(rel k)` in ihr `E-GROESSE-02`. Damit gehört `:size` zu den Wörtern im Kopf einer Island.

**Warum es offen ist.** E9 Regel 12: „Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`).“ Das „sonst“ kann heißen „wenn es keinen Ausgang gibt“ oder „wenn `:size` dasteht“. Und ein Port einer Island (`:out [(bild (Texture Color))]`) hat keine Größe; die hat erst das Gerät, auf das `output` schreibt. Im Paket Islands (PR 165, noch nicht gemergt) zählt ISLAND-12 die Wörter im Kopf einer Island auf, ohne `:size`, und ISLAND-14 macht ein Wort, das es nicht kennt, zu `E-FORM-03`. Für einen `Test` ist es entschieden: „`:size` die Bezugsgröße“ (NF Schritt 2 Nr. 12).

**Antworten.**

- **A** (Empfehlung) `:size` geht vor; sonst der erste Ausgang mit `output`; sonst `E-GROESSE-02`.
- **B** Der erste Ausgang geht vor; `:size` gilt nur für eine Island ohne Ausgang, wörtlich „Standard … sonst“.
- **C** Nur `:size`: Jede Island, die `(rel k)` benutzt, schreibt ihre Bezugsgröße hin.

**Beispiele.**

| Island | A | B | C |
| --- | --- | --- | --- |
| `main` schreibt mit `(output main bild)` auf einen Bildschirm mit 1920 × 1080 | 1920 × 1080 | 1920 × 1080 | `E-GROESSE-02` |
| eine Island mit `:size [640 360]`, die auf denselben Bildschirm schreibt | 640 × 360, am Ausgang mit `:fit` umgerechnet | 1920 × 1080; `:size` gilt nicht | 640 × 360 |
| eine Island ohne `:size`, die nur in einen Port `(bild (Texture Color))` sendet und `(rel 0.5)` benutzt | `E-GROESSE-02` | `E-GROESSE-02` | `E-GROESSE-02` |
| `Test … :size [640 360]` (`projekt/tests/szenen.fuga`) | 640 × 360 | 640 × 360 | 640 × 360 |

**Gründe.** Wer `:size` schreibt, will diese Größe, wie im `Test`. Eine Show, die mit fester innerer Auflösung rechnet und am Ausgang umrechnet, braucht das, wenn ein Beamer getauscht wird. Unter B würde ein geschriebenes `:size` still übergangen, sobald die Island einen Ausgang hat.

**Gegenposition.** B folgt dem Wortlaut enger. C ist am deutlichsten: Dasselbe Programm hat überall dieselben Größen, unabhängig vom Ort; dafür schreibt jede Island mit Rastern eine Größe hin, auch `main`.

**Folgen.** N13 und N14. Unter A und B muss ISLAND-12 `:size` nennen; das klärt der Thread des Pakets Islands, bevor er versiegelt. Das Modell bekommt die Bezugsgröße von `main` aus dem Beispiel (siehe „Was danach passiert“).

### P5 Ein Kreis, der nur durch `readback` läuft (Karte 7)

**Empfehlung.** A: Vorwärtsverweise gibt es auch in `readback`. LET-03 bekommt den Wortlaut: „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“

**Warum es offen ist.** Die Probe hat es gefunden (NR2): „Ein Kreis darf durch `readback` laufen, Vorwärtsverweise gibt es aber nur in `prev`. Ein Kreis nur durch `readback` lässt sich so im `let` nicht schreiben.“ kern 4.1 Nr. 5 sagt „`readback` zählt für die Kausalität wie `prev` (E10)“, aber ohne Vorwärtsverweis gibt es kein Programm, in dem der Satz etwas bewirkt. LET-03 ist entschieden; A ändert es, deshalb Klasse C.

**Antworten.**

- **A** (Empfehlung) Vorwärtsverweise auch in `readback`; LET-03 bekommt den neuen Wortlaut.
- **B** LET-03 bleibt. Ein Kreis durch `readback` braucht zusätzlich ein `prev`, und der Satz aus kern 4.1 Nr. 5 sagt nur, dass `readback` wie `prev` verzögert.

**Beispiele.** Bei 2 × 1, ohne Echtzeit, `:latest` wie P6 A (der Wert des Ticks davor):

```
(let [hell (readback m 0.5)
      bild (generate (rel 1.0) (fn [p] (* hell p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

| Tick | A: `hell` | A: `bild` | B |
| --- | --- | --- | --- |
| 1 | 0.5 | `[0.125 0.375]`, `m` 0.25 | `E-NAME-01` an `m` (Vorwärtsverweis außerhalb von `prev`, F02) |
| 2 | 0.25 | `[0.0625 0.1875]`, `m` 0.125 | |
| 3 | 0.125 | `[0.03125 0.09375]` | |

Unter B schreibt man `hell (readback (prev m 0.0) 0.5)`. Dann verzögern `prev` und `readback` je einen Tick, und `hell` ist 0.5, 0.0, 0.25, 0.0, 0.125: Jeder zweite Tick sieht den Startwert des `prev` oder ein Bild, das mit 0.0 gerechnet wurde.

**Gründe.** E10 und kern 4.1 Nr. 5 haben entschieden, dass `readback` für die Kausalität wie `prev` zählt; ein Regelkreis über die GPU ist der Fall, für den es das gibt (E10: „Muster: Schrittzahl im `prev`, nachregeln über Readback“). Mit A bewirkt der Satz etwas, und der Kreis braucht keinen zweiten Tick Verzögerung.

**Gegenposition.** B hält LET-03, wie es entschieden ist: eine Form für Vorwärtsverweise, leicht zu lernen. Ein zusätzliches `prev` kostet einen Tick und einen Puffer.

### P6 Was `readback` ohne Echtzeit liefert (Karte 8)

**Empfehlung.** A: `(readback g start :delay k)` liefert den Wert von `g` von genau k Ticks davor, in den ersten k Ticks `start`; k ist mindestens 1, und `:delay 0` ist `E-GPU-13`. Mit `:latest`, dem Standard, liefert `readback` ohne Echtzeit (im Modell, im Debugger, in einem `Test`) den Wert des Ticks davor, wie `:delay 1`; in Echtzeit den neuesten, der angekommen ist, mindestens einen Tick alt, als Eingang des Ticks.

**Warum es offen ist.** E10: „`:latest` (Standard) oder `:delay k` (genau k Ticks; verfehlte Fristen: voriger Wert, Fehlerstatus, Protokoll)“ und „Beim Rechnen ohne Echtzeit wartet Readback auf seine Soll-Verzögerung.“ Für `:delay k` ist die Soll-Verzögerung k; für `:latest` nennt kein Text eine. N32.3 beschreibt es wie ein `prev` mit unbekannter Verzögerung von mindestens einem Tick, NE9 Punkt 1 macht ein spät angekommenes `readback` zum Eingang des Ticks, und NE9 Punkt 5 sagt: „Ohne Echtzeit zählen weder die Bildzeit noch die Verzögerung eines Readback.“

**Antworten.**

- **A** (Empfehlung) `:delay k` genau k Ticks, k mindestens 1; `:latest` ohne Echtzeit wie `:delay 1`.
- **B** `:delay k` wie A; `:latest` hat ohne Echtzeit keinen festen Wert: Das Modell hält an, und wer ohne Echtzeit rechnet, schreibt `:delay k`.

**Beispiele.**

```
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (readback g 0.0 :delay 2))
```

`t` und `g` sind in den Ticks 1 bis 5 gleich 1.0 bis 5.0.

| Form | A | B |
| --- | --- | --- |
| `(readback g 0.0 :delay 2)` | 0.0, 0.0, 1.0, 2.0, 3.0 | 0.0, 0.0, 1.0, 2.0, 3.0 |
| `(readback g 0.0)` | 0.0, 1.0, 2.0, 3.0, 4.0 | nicht bestimmt |
| `(readback g 0.0 :delay 0)` | `E-GPU-13` | `E-GPU-13` |
| `02-partikel`, `32-scopes` (`readback` ohne `:delay`) | rechnen ohne Echtzeit, einen Tick verzögert | halten im Modell und in Tests |

**Gründe.** `:latest` ist der Standard; unter B hielte jedes Programm mit einem schlichten `readback` im Modell und in jedem Test. Ein Tick ist die kleinste Verzögerung, die ein `readback` haben kann, weil es für die Kausalität wie `prev` zählt, und auf einer schnellen GPU ist der neueste Wert oft genau der des Ticks davor. In Echtzeit steht, was ankam, im Journal; die Wiederholung bleibt genau.

**Gegenposition.** B ist ehrlich: In Echtzeit hängt `:latest` an der Zeit, und ein fester Wert im Modell verspricht mehr, als die Show hält.

### P7 Größen und ihre Rundung

**Empfehlung.** `(rel k)` ist die Bezugsgröße mal k in jeder Richtung, in binary32 gerechnet, abgerundet, mindestens 1; seine Dimension ist 2. `(vox x y z)` ist eine feste Größe in drei Dimensionen aus ganzen Zahlen; eine Seite unter 1 zählt wie 1, wie eine Schrittzahl unter null nach COLL-11 wie null zählt, und so hat jedes Raster mindestens einen Texel. `(size-of r)` ist die Größe von `r`. Eine feste Größe in zwei Dimensionen kennt kein entschiedener Text; die Frage NR-79 hält das fest, und das Modell hält dort.

**Warum.** E9 Regel 4 sagt für das Halbieren „rundet ab, mindestens eins“, N27.5 verlangte eine Regel für ungerade Größen, und für `(rel k)` sagt kein Text, wie gerundet wird. Dieselbe Regel für jede relative Größe macht `(rel 0.5)` gleich dem Halbieren.

**Beispiel.** Bezugsgröße 1921 × 1081: `(rel 0.5)` ist 960 × 540 (960.5 und 540.5, abgerundet). Bezugsgröße 1920 × 1080: `(rel 0.0001)` ist 1 × 1 (0.192 und 0.108 wären 0); `(rel 2.0)` bei 640 × 360 ist 1280 × 720.

### P8 Wann zwei Größen beim Übersetzen verschieden sind

**Empfehlung.** Zwei Größen stehen beim Übersetzen als verschieden fest, wenn ihre Dimension verschieden ist (null Dimensionen ausgenommen, die passen zu allem), wenn beide `(rel k)` mit verschiedenen Zahlen im Text sind oder beide `(vox …)` mit verschiedenen Zahlen. Dann ist es `E-GROESSE-01`. „Derselbe Ausdruck“ gilt durch Namen und `size-of` hindurch. Alles andere prüft die Laufzeit; sind die Größen dann verschieden, scheitert der Ausdruck in diesem Tick (E9 Regel 5: „Fehlerstatus“), und nach NE 5.2b setzt aus, was seinen Wert braucht.

**Warum.** Die Probe fragt es (R3), und F06 erwartet einen Fehler beim Übersetzen. E9 Regel 5 sagt „Wo das erst zur Laufzeit feststeht, prüft die Laufzeit (Fehlerstatus)“; was früher feststeht, ist also ein Fehler beim Übersetzen. kern 6.2 Nr. 4 („sonst prüft die Laufzeit“) ist kürzer, und bei Abweichung gilt der Wortlaut der Befunde.

**Beispiele.** F06, `(+ (fill (rel 1.0) 0.5) (fill (rel 0.5) 0.5))`: `E-GROESSE-01`. `(let [a (generate (rel 1.0) f)] (+ a (generate (size-of a) g)))`: gleich. `(+ a b)` mit `a` aus `(rel (control zoom))` und `b` aus `(rel 1.0)`: geprüft zur Laufzeit; solange `zoom` 1.0 ist, gleich, sonst ohne Wert in diesem Tick. Eine Textur plus ein Volumen: `E-GROESSE-01`. Bei einer Bezugsgröße von 1 × 1 wären `(rel 1.0)` und `(rel 0.5)` gleich; der Fehler gilt trotzdem, weil er am Text hängt.

### P9 Was die Randregeln außerhalb geben

**Empfehlung.** Außerhalb des Rasters gibt `:clamp` den nächsten Texel am Rand; `:zero` den neutralen Wert des Texel-Typs (NE1 Punkt 2: 0 bei Zahlen, Vektoren und Farben, also durchsichtiges Schwarz bei `Color`; `false` bei `Bool`; ein Record feldweise); `:wrap` den Texel beim Index modulo der Größe; `:mirror` den gespiegelten, wobei der Randtexel zweimal vorkommt, wie `mirror-repeat` in WebGPU. Was `:zero` bei einem Enum gibt, sagt kein Text; die Frage NR-80 hält das fest.

**Beispiel.** Raster 3 × 1 `[10 20 30]` mit dem Texel-Typ `Int`, gelesen mit `texel` bei verschiedenen `x`:

| `x` | `:clamp` | `:zero` | `:wrap` | `:mirror` |
| --- | --- | --- | --- | --- |
| −2 | 10 | 0 | 20 | 20 |
| −1 | 10 | 0 | 30 | 10 |
| 3 | 30 | 0 | 10 | 30 |
| 4 | 30 | 0 | 20 | 20 |

### P10 Wie eine Liste in einen GPU-Körper kommt

**Empfehlung.** Eine Liste der CPU ist in einem GPU-Körper nur über `(bounded liste n)` lesbar, als `Seq` mit höchstens n Elementen (E11: „schneidet ab, Fehlerstatus“). Ohne `bounded` ist sie dort `E-GPU-04` (Probe F79), eingefangen ebenso (NF Schritt 1 Nr. 8). Eine Grenze im Typ wie `(List Emitter :max 8)` in `17-rauch` gibt es nicht; `17-rauch` wird nachgezogen.

**Warum.** E11 hat `bounded` als Quelle einer `Seq` entschieden. Die Grenze im Typ stand im Befund V4, der in E11 aufging; die Probe liest es so (NR13), und NR12 fragt, ob es die Grenze im Typ noch gibt.

**Beispiel.** `quellen` ist eine Liste von drei Records mit `kraft` 0.5, 0.25 und 1.0. `(generate (rel 1.0) (fn [p] (fold 0.0 (bounded quellen 8) (fn [a q] (+ a q.kraft)))))` gibt jedem Texel 1.75. Ohne `bounded`: `E-GPU-04`. Hat `quellen` zehn Elemente, zählen die ersten acht, dazu ein Fehlerstatus.

### P11 Grenzen von Schleifen im GPU-Körper

**Empfehlung.** In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht. `iterate` und `iterate-until` brauchen eine Zahl im Text als Schrittzahl oder `:max` (E10). `fold`, `for-each`, `filter` und Aggregate über einer `Seq` brauchen eine Quelle mit Grenze: `(range n)` mit einer Zahl im Text oder mit `:max`, wie `(range n :max 4096)` in `02-partikel`, `(bounded xs n)` mit einer Zahl im Text, `neighbours` mit `:max`. Fehlt die Grenze, ist es `E-SCHLEIFE-02`. „Zahl im Text“ heißt Literal; ein Name ist keins, auch wenn er an eines gebunden ist. `range` bekommt dafür `:max`: Ist n größer, liefert es `:max` Elemente, und die Runtime warnt, wie bei `iterate`. Auf der CPU bleibt `:max` freiwillig (COLL-44). Ein `defop`, den CPU und GPU aufrufen, braucht die Grenze nur, wo er in einem GPU-Körper läuft; der Fehler steht dort am Aufruf, weil „GPU-fähig“ je Ausprägung gilt (kern 9.4).

**Warum.** kern 6.3 Nr. 2 macht `:max` im Delegate und über Rastern zur Pflicht, wenn die Schrittzahl kein Literal ist, nennt aber nur `iterate`, `iterate-until` und `fold`. Eine `Seq` wechselnder Länge ist im GPU-Körper auch eine Schleife (N26.2: „Sie existiert nie als Speicher, nur als Schleife“). Das Paket Sammlungen hat beides hierher gegeben.

**Beispiele.** `n` ist ein Wert der CPU, im Tick 5. `(generate (rel 1.0) (fn [p] (fold 0.0 (range n) (fn [a i] (+ a 1.0)))))`: `E-SCHLEIFE-02`. Mit `(range n :max 64)`: jeder Texel 5.0. Mit `(range 8)`: 8.0. `(let [k 8] (generate (rel 1.0) (fn [p] (iterate p.uv.x k (fn [x i] (* x 0.5))))))`: `E-SCHLEIFE-02`, weil `k` ein Name ist.

### P12 Wie eine Warnung aus einem GPU-Körper ankommt

**Empfehlung.** Eine Warnung, die in einem GPU-Körper entsteht (Überlauf nach NUM-04, Teilen durch null nach NUM-16, `iterate` und `range` über `:max`), zählt wie auf der CPU, kommt aber als eine Meldung je Ausdruck und Tick mit der Zahl der Texel oder Elemente, nicht als eine je Texel. Sie kommt später an, auf dem Weg, den auch der Zähler des NaN-Schutzes nimmt (NE 6.5 Punkt 4 und 8). Das Modell zeigt Warnungen nicht, wie schon bei NUM-16.

**Warum.** Für Werte, die eine Zelle nicht annimmt, gibt es nach NE 6.5 Punkt 4 je Zelle eine Meldung („N19.8: eine Ursache, eine Meldung“), nicht eine je Texel. ADR-0017 nennt den Preis von Satz 4 auf der GPU: „die Fälle werden gezählt und zurückgelesen“. Das Paket Sammlungen hat die Frage hierher gegeben.

**Beispiel.** `(generate (rel 1.0) (fn [p] (/ 7 (- p.px.x 1))))` bei 4 × 1 ergibt `[-7 0 7 3]` (`Int` teilt zur Null hin, ADR-0020; durch null ergibt 0, ADR-0021) und eine Warnung „Teilen durch null in 1 Texel“.

### P13 Was `readback` von einem Volumen oder einem Pool liefert

**Empfehlung.** Offen lassen, als Frage NR-78; das Modell hält dort. E10 nennt nur „0 Dimensionen → Wert, 1 → `Array`, Textur → `Image`“, für ein Volumen und einen Pool keinen Typ, und der Korpus liest keines von beiden zurück. Ereignisse aus einem Pool kommen „nur als Zahl über `readback`“ (E11); das bleibt so.

### P14 Ein Wert der GPU, wo die CPU einen braucht

**Empfehlung.** Ein Wert auf der GPU, auch ein `GpuValue` (ein Raster mit null Dimensionen), ist als Bedingung einer Form auf der CPU (`if`, `match`, `when`, `every-when`, `reset-when`) `E-LIFT-01`. Als Schrittzahl oder Abbruch einer Schleife auf der CPU ist er `E-GPU-02`, auch bei `range` und bei Schleifen über Werte der CPU; als Größe, etwa in `(rel k)`, ebenfalls `E-GPU-02`, weil Größen auf der CPU liegen (kern 6.3 Nr. 1). Der Ausweg ist jedes Mal `readback`.

**Warum.** E9 vermerkt aus E7 und E8: „Bedingungen auf oberster Ebene sind CPU-Werte“, und ein `GpuValue` ist ein Raster (E9 Regel 1). kern 9.2 nennt `E-GPU-02` für „Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert“.

**Beispiele.** `a` ist eine Textur. `(if (> (mean a :else 0.0) 0.5) x y)`: `E-LIFT-01`. Fehlerkorpus F16, `(iterate a (round (* 8.0 (mean a))) (fn [t i] (blur t 1.0)))`: `E-GPU-02`. `(generate (rel (mean a :else 0.0)) f)`: `E-GPU-02`. `(let [h (readback (mean a :else 0.0) 0.0)] (if (> h 0.5) x y))`: erlaubt, einen Tick später.

## Folgerungen zum Bestätigen

Diese Sätze folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde; wo es eine Lesart ist, steht es dabei. Sie werden Regeln mit Beispielen; die Beispiele stehen unter den Tabellen. Keine bekommt eine eigene Karte; du entscheidest sie mit dem Merge. Lesarten sind Z2, Z10, Z11 und Z12; siehst du bei einer einen Zweifel, bekommt sie eine Karte.

| Nr | Satz | Grund |
| --- | --- | --- |
| Z1 | Wortgleich werden Regeln, je Satz eine, mit Beispielen: kern 6.1 Nr. 1 bis 4, 6.2 Nr. 1 bis 7, 6.3 Nr. 1 bis 4 und 6.4 Nr. 1 bis 3; die 16 Zeilen von 9.2, jede mit ihrem Code und dem Ausweg in der Meldung (Tabelle darunter); aus 9.4 die Zeilen „GPU-fähig“ und „darf in `:exact` laufen“, soweit sie die GPU betreffen, und der Satz „in einer `:exact`-Island gilt 9.2 durch Operatoren hindurch“; NE 5.2b Folge 3 („In einem GPU-Körper kann nichts scheitern: `!` und `raise` sind dort ein Übersetzungsfehler, Zugriffe außerhalb folgen `:edge`“); aus NE 6.1a F2 „Im GPU-Körper gilt eine Baustelle für den ganzen Aufruf des Kernels, weil dort nichts einzeln scheitern kann“; aus NE 6.6 Punkt 7 „Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze; hängt ihre Länge an Daten, wird sie darauf begrenzt“; aus NF Schritt 1 Nr. 8 „Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.“ Wo kern anders lautet als `befunde.md`, wird der Wortlaut dort die Regel: bei 6.1 W7 Regel 1, 2, 5 und 6, dazu W7 Regel 3 (ein Pool liegt auf der GPU, außer er trägt `:domain :cpu`) und Regel 4 (`:gpu` am `defop` ist eine geprüfte Zusage, der Fehler steht an der Definition); bei 6.2 E9 mit seinem Vorsatz und den Regeln 1 bis 16, also auch Regel 4 („Halbieren rundet ab, mindestens eins.“), Regel 11 mit „bei Größenänderung wird umgerechnet“, Regel 12 mit `:fit :stretch\|:contain\|:cover`, Regel 14 mit „liest die Grundstufe; Mips nur mit `(mips a)`“ und Regel 16 (die Namen der Aggregate); bei 6.3 die Punkte von E10, also auch „Schrittzahl darf ein CPU-Wert sein“, die Typen von `readback` und „verfehlte Fristen: voriger Wert, Fehlerstatus, Protokoll“; bei 6.4 die Punkte von E12 zu Geometrie, `draw`, `Color` und Prüfung. In der ersten Zeile von 9.2 nennt der Ausweg nur noch Platz und Generation, wie ADR-0052 es festhält (an einem Pool mit `:domain :cpu` ist `:key` seither auch ein Fehler, COLL-19). Vom Satz aus E7 und E8 unter E9 ist der Teil zu `(entered?)` schon ENTER-05, die Bedingungen auf oberster Ebene nimmt P14 auf, und `random` mit der Position als Salz kommt mit kern 4.6. Was schon eine Regel ist, kommt nicht doppelt: COLL-15, COLL-16, COLL-38, COLL-46, COLL-48, COLL-52, ENTER-05 und PURE-03 bleiben, wie sie sind. | kern, Vorrede: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“ AGENTS.md Regeln 8 bis 10; wie Z15 bei Sammlungen |
| Z2 | Ein Texel-Operator, der Raster bekommt, bedeutet `generate` über ihre gemeinsame Größe, mit dem Operator auf den Texeln an derselben Stelle; ein Wert der CPU und ein Raster mit null Dimensionen gelten dabei für jeden Texel. | E9 Regel 7 („definiert über `texel`“) und Regel 13, kern 6.1 Nr. 3 (Uniform); die Form des Satzes ist Lesart |
| Z3 | `(select c a b)` ist je Texel der Texel von `a`, wo `c` wahr ist, sonst der von `b`; beide Seiten werden gerechnet. | E9 Regel 8, E10 („`select` rechnet beide Seiten“); die Folge der Argumente steht so in F09 („Nimm (select maske a b)“), F11 und `19-fehler` |
| Z4 | Ein Aggregat über ein Raster liefert das Raster mit null Dimensionen; `mean`, `min-of` und `max-of` brauchen auch dort `:else` (`E-SAMMLUNG-01`), obwohl es nie gilt, weil ein Raster mindestens einen Texel hat. `32-scopes` (Zeile 16), `projekt/tests/szenen.fuga` (Zeile 18) und F16 (Zeile 8) schreiben `mean` ohne `:else`; die Entscheidung führt dort `E-SAMMLUNG-01` als erwartet (ADR-0037). | E9 Regel 1 und 16, COLL-48 und COLL-49 (entschieden, ohne Ausnahme für Raster); Probe R2 |
| Z5 | Ein Aggregat über einen GPU-Pool nimmt die belegten Plätze in Platzordnung und rechnet über sie wie über eine Liste. | E11 („Reihenfolge ist Platzordnung. Gleiche Bedeutung auf CPU und GPU.“), COLL-46, COLL-52 |
| Z6 | Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld. | E9 Regel 2, 3 und 15 |
| Z7 | `readback` liefert bei null Dimensionen den Wert und bei einer Textur ein `Image`; bei einer Textur gibt `check` den Hinweis `W-HINWEIS-11` auf die Kosten, mit `:scale` als Ausweg. Was `:scale` rechnet, sagt kein Text; die Frage NR-81 hält es fest, und das Modell hält dort. Wie `readback` mit einer Dimension (`Array`) aussieht, kommt mit den Typen mit Größe. | E10 („Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image` (Hinweis auf Kosten, `:scale`)“) |
| Z8 | In einer `:exact`-Island ist ein Aufruf, der GPU-Zustand, einen GPU-Pool oder `readback` erreicht, `E-EXAKT-01`; der Fehler steht am Aufruf und nennt den Weg. Eine Rechnung auf der GPU ohne Zustand bleibt dort erlaubt. | kern 9.2 Zeile 7 und 9.4 („gilt 9.2 durch Operatoren hindurch“), N23.5, N23.6, ADR-0042 P2; Probe F45 |
| Z9 | Zustand im Körper eines `for-each` über eine `Seq` ist in einem GPU-Körper `E-GPU-15`. | COLL-07 (entschieden: „geht nur auf der CPU“); der Code ist neu |
| Z10 | Gemischt wird je Kanal, mit `q` dem neuen Texel und `z` dem des Ziels: `:over` ergibt q + z · (1 − q.a), `:add` q + z, `:max` das Größere, `:replace` q. | E12 („Mischen `:over`, `:add`, `:max`, `:replace`“; „`Color` ist linear und vormultipliziert“); die Formeln sind Lesart, die übliche für vormultiplizierte Farben |
| Z11 | Zustand oder eine Wirkung im Delegate von `generate` ist `E-LIFT-02`, und weil der Delegate ein `fn` ist, kommt dessen Code dazu, `E-REIN-01` oder `E-REIN-02`. Ein Texel-Operator mit Zustand ist beim Lifting `E-LIFT-02` am Aufruf. In den Slots von `draw` gelten die Codes des `fn`. | kern 9.1 (Zeile „Delegate von `generate`; Texel-Operatoren beim Lifting“: `E-LIFT-02`; Zeile „Slots von `draw`“: „wie Delegates“), PURE-35 (ein Code je Stelle), ADR-0042 P1; dass ein Körper, der zwei Stellen zugleich ist, beide Befunde bekommt, sagt PURE-56 im Pull Request 166 als Auslegung |
| Z12 | Ändert sich die Größe eines Rasters in einer Zelle, liest jeder Texel der neuen Größe den alten Wert an seiner Lage `p.uv` mit `sample`, bei Typen, die nicht gemischt werden, mit `:filter :nearest`. | E9 Regel 11 („bei Größenänderung wird umgerechnet“); wie umgerechnet wird, ist Lesart, nach `:fit :stretch` am Ausgang (E9 Regel 12) |
| Z13 | Wie ein Raster im Speicher liegt (Kanäle, Texturen, Kacheln, Puffer), ändert keinen Wert; `explain` zeigt es. | E9 Regel 2, E10 und kern 6.5 („Die Zahlen gehören nicht zur Bedeutung des Programms“); Vorgabe aus dem Nachdenken über die Daten der Engine |

### Die Zeilen von 9.2

Jede Zeile wird eine Regel mit ihrem Code. Wo 9.2 „fehlt“ sagt, nehme ich den Code der Probe (`fuga_check.py`); `E-GPU-14` ist neu, `E-GPU-11` hat die Probe nie vergeben. Die Fälle stehen im Fehlerkorpus (`korpus/fehler`) oder in der Probe (`probe/v2/neu/fehler`).

| Zeile von 9.2 | Code | Ausweg in der Meldung | Fall | Beispiel |
| --- | --- | --- | --- | --- |
| `:key` am `for-each` über einen GPU-Pool | `E-GPU-01` | Platz und Generation | F14 | `(for-each [t ps :key t.nr] t)` mit `ps` ohne `:domain :cpu` |
| Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert | `E-GPU-02` | `readback` oder feste Zahl | F16, F75 | `(iterate a (round (* 8.0 (mean a :else 0.0))) (fn [t i] (blur t 1.0)) :max 8)`; mit `(readback (mean a :else 0.0) 0.0)` statt `(mean …)` erlaubt, einen Tick später |
| Feld wechselnder Größe im GPU-Delegate lesen | `E-GPU-03` | nur Felder fester Größe | F17 | `:color (fn [s] (if (> (length-of s.curve) 100.0) (rgb 1 0 0) s.color))` an `draw-strokes` |
| etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld) | `E-GPU-04` | `fold` oder Aggregat | F18, F81 | `(generate (rel 1.0) (fn [p] (sum (list p.uv.x p.uv.y))))`; `(+ p.uv.x p.uv.y)` geht |
| `if` oder `match` über ein Raster | `E-LIFT-01` | `select` oder `generate` | F09, F78 | `(if (> a 0.5) b c)` mit `a` einer Textur; `(select (> a 0.5) b c)` geht |
| Operator mit Zustand geliftet | `E-LIFT-02` | `prev` auf dem Raster | F11 | `(hysterese (noise2 :scale 3.0) 0.4 0.6)` |
| GPU-Zustand, GPU-Pool oder `readback` in einer `:exact`-Island | `E-EXAKT-01` | `:visual`, `:domain :cpu` | F07, F45, F64 bis F66 | F07: `(prev fb (fill (rel 1.0) (rgb 0 0 0)))` in einer Island mit `:replicate :exact` |
| Feld vom Typ `Id` im Element eines GPU-Pools | `E-GPU-08` | `:domain :cpu` | F57 | `(pool Teilchen :capacity 1000)` mit `(defrecord Teilchen (id Id) (pos Vec2))` |
| `fold` über einen GPU-Pool | `E-GPU-09` | Aggregat, oder `:domain :cpu` | F58 | `(fold 0.0 ps (fn [acc p] (+ acc p.pos.x)))`; `(sum (for-each [p ps] p.pos.x))` geht |
| nativer Operator pro Element | `E-GPU-07` | Operator über die ganze Sammlung | F39 | `(Teilchen :pos (schubse t.pos))` im Körper eines `for-each` über einen GPU-Pool |
| `send` pro Element im GPU-Körper | `E-GPU-12` | Zahl über `readback` | F60 | `(for-each [p ps] (send p.pos.x -> treffer))` |
| Rekursion im GPU-Körper | `E-GPU-06` | `iterate` | F38 | `(generate (rel 1.0) (fn [p] (potenz p.uv.x 3.0)))` mit dem rekursiven `potenz` |
| `for-each` über zwei Pools | `E-GPU-10` | `(prev p.feld start)` | F59 | `(for-each [p a q b] …)` mit zwei GPU-Pools; über zwei CPU-Pools `E-SAMMLUNG-04` (COLL-20) |
| Geometrie im Delegate lesen | `E-GPU-03` | Slots von `draw` | wie F17 | `(generate (rel 1.0) (fn [p] (length-of linie)))` mit `linie` einer Kurve |
| `sample` mit Filter auf `Int`, `Bool`, Enum | `E-GPU-14` | `texel` oder `:filter :nearest` | neu | `(sample maske (vec2 0.5 0.5))` mit dem Texel-Typ `Bool`; mit `:filter :nearest` geht es |
| Strings, Maps, Listen wechselnder Länge im GPU-Körper | `E-GPU-04` | CPU | F77, F79, F80 | F79, die Liste `quellen` in `generate`; mit `(bounded quellen 8)` geht es (P10) |

### Beispiele zu den Folgerungen

Von Hand aus den Sätzen gerechnet, wie die übrigen Werte. `a` ist das Raster `[1.0 2.0 | 3.0 4.0]` bei 2 × 2.

| Nr | Programm | Ergebnis |
| --- | --- | --- |
| Z2 | `(+ a 1.0)`; `(* a (mean a :else 0.0))` | `[2.0 3.0 \| 4.0 5.0]`; der Mittelwert ist (1.0 + 2.0) + (3.0 + 4.0) = 10.0 durch 4, also 2.5, und das Ergebnis `[2.5 5.0 \| 7.5 10.0]` |
| Z3 | `(select (> a 2.5) a 0.0)` | `[0.0 0.0 \| 3.0 4.0]` |
| Z4 | `(mean a)`; `(mean a :else 0.0)`; `(max-of a :else 0.0)`; `(count a)` | `E-SAMMLUNG-01`; 2.5; 4.0; 4, jedes ein Raster mit null Dimensionen |
| Z5 | GPU-Pool mit vier Plätzen, belegt 0 (`x` 1.0) und 2 (`x` 2.5): `(sum (for-each [p ps] p.x))` | 3.5 |
| Z6 | `(defrecord Punkt (pos Vec2) (hell Float))`, `t` aus `(generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))` bei 2 × 1: `t.hell`; `t` links außerhalb gelesen, mit `:edge :zero` | `[0.5 0.5]`; ein `Punkt` mit `pos` (0, 0) und `hell` 0.0 |
| Z7 | `(readback (mean a :else 0.0) 0.0)`; `(readback a start)`; `(readback a start :scale 0.25)` | ein `Float`, im ersten Tick 0.0; ein `Image` mit `W-HINWEIS-11`; das Modell hält an NR-81 |
| Z8 | `(defop pegel [(b (Texture Float))] -> Float (readback (mean b :else 0.0) 0.0))`, aufgerufen in einer Island mit `:replicate :exact` | `E-EXAKT-01` am Aufruf, der Satz nennt `pegel` und `readback` (F45) |
| Z8 | `(fill (rel 1.0) 0.5)` an einen Ausgang derselben Island | erlaubt |
| Z9 | `(for-each [t ps] (fold 0 (for-each [i (range 4)] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x))))` mit `ps` einem GPU-Pool | `E-GPU-15`; über einen Pool mit `:domain :cpu` erlaubt (COLL-07) |
| Z10 | Ziel (0.5, 0.0, 0.0, 0.5), halb durchsichtiges Rot; neu (0.0, 0.25, 0.0, 0.25), zu einem Viertel deckendes Grün | `:over` (0.375, 0.25, 0.0, 0.625); `:add` (0.5, 0.25, 0.0, 0.75); `:max` (0.5, 0.25, 0.0, 0.5); `:replace` (0.0, 0.25, 0.0, 0.25) |
| Z11 | `(generate (rel 1.0) (fn [p] (let [n (+ (prev n 0.0) 1.0)] n)))`; `abdunkeln` aus ENTER-05 auf ein Raster; ein `prev` auf einen eigenen Namen im Slot `:fragment` eines `draw` | `E-LIFT-02` und `E-REIN-01`, beide an der Zelle; `E-LIFT-02` am Aufruf; `E-REIN-01` |
| Z12 | eine Zelle mit `[0.0 1.0]` bei 2 × 1, die Bezugsgröße wird 4 × 1 | der alte Wert wird `[0.0 0.25 0.75 1.0]`: die Mitten 0.125, 0.375, 0.625, 0.875 lesen mit `sample` und `:clamp` |
| Z13 | dasselbe Raster von `Punkt`, einmal in einer Textur mit vier Kanälen, einmal in zweien | dieselben Werte; `explain` zeigt den Unterschied |

## Neue Codes und Fragen

Von der Probe übernehme ich `E-GPU-01` bis `E-GPU-10`, `E-GPU-12`, `E-GPU-13`, `E-LIFT-01`, `E-LIFT-02`, `E-GROESSE-01`, `E-EXAKT-01`, `E-SCHLEIFE-02` und `W-KOSTEN-01` mit der Bedeutung, die sie dort haben. Neu oder weiter gefasst:

| Code | Wann | zu |
| --- | --- | --- |
| `E-GPU-14` | `sample` mit Filter auf `Int`, `Bool` oder einem Enum | 9.2, Z1 |
| `E-GPU-15` | Zustand im Körper eines `for-each` über eine `Seq` in einem GPU-Körper | Z9 |
| `E-GROESSE-02` | `(rel k)` in einer Island ohne Bezugsgröße | P4, N14 |
| `W-HINWEIS-11` | `readback` einer Textur: Hinweis auf die Kosten, mit `:scale` als Ausweg | Z7 |
| `W-HINWEIS-12` | `sample` mit Filter auf einem Typ mit eigener `Lerp`-Instanz; dass die „Meldung“ aus E9 Regel 14 ein Hinweis ist und kein Fehler, ist Lesart, weil 9.2 nur `Int`, `Bool` und Enums nennt | Z1 |
| `E-GPU-05` | auch `catch` und `try` in einem GPU-Körper | N4 |
| `E-GPU-13` | `readback` ohne Startwert, nicht auf oberster Ebene, und neu mit `:delay` unter 1 oder ohne Zahl im Text | Z1, N17 |
| `E-LIFT-01` | auch ein Raster als Bedingung von `when`, `every-when` und `reset-when` | N33 |
| `E-GPU-02` | auch ein Wert auf der GPU als Größe | N34 |
| `E-SCHLEIFE-02` | über Raster wie in der Probe, und neu jede Schleife in einem GPU-Körper ohne feste Grenze | Z1, N29 |

Neue Fragen, an denen das Modell hält; NR-82 bis NR-85 gehen zurück:

| Frage | Kapitel | Inhalt | zu |
| --- | --- | --- | --- |
| NR-78 | 66-gpu | Was `readback` von einem Volumen oder einem Pool liefert | P13 |
| NR-79 | 67-rasters | Wie man eine feste Größe in zwei Dimensionen schreibt; `[640 360]` ist in einem Ausdruck eine Liste (COLL-05) | P7 |
| NR-80 | 67-rasters | Was `:zero` bei einem Enum liest | P9 |
| NR-81 | 66-gpu | Was `:scale` an `readback` rechnet | Z7 |

## Nicht in diesem Paket

| Punkt | wohin |
| --- | --- |
| Kurven und Bézier (Nachdenken über die Daten der Engine, 13.12.2026), „S10, Zeichen-Operator verlangt "Record mit Feld `curve`"“ (E12, offen), Geometrie in einem Delegate auf der CPU | geparkt, wie Johannes es am 13.12.2026 gesagt hat |
| der NaN-Schutz je Texel („endlich im Format der Zelle“, NE 6.5) und `:nan-guard` | ein Paket zu Werten, die nicht endlich sind (Kasten `non-finite`) |
| späte Fehler der GPU, Verlust des Geräts, Defekte (NE 6.4, 6.6 Punkt 7) | Laufzeit und Blueprint |
| Bildtakt, wann ein `readback` in Echtzeit ankommt, die Bildraten mehrerer Ausgänge | NI, NL |
| `readback … :latest` in einer replizierten `:visual`-Island und die zwei Hinweise dazu (`nd-abschluss.md` N19 (b)) | NL (mehrere Rechner), Kasten `cluster` |
| nativer Code: `defnative` mit `:domain :gpu`, nativer Code in `:exact` (`E-EXAKT-02`), handgeschriebene Kernel mit Slots, Operatoren mit versteckten Passes, Schreiben in Volumen und in fremde Plätze (E10) | NJ |
| die Domäne eines Pools beim Hot-Swap (W7, „Folge für den Hot-Swap“) | ND |
| ob ein `generate` mit fester Arbeit je Texel klein ist (Probe NR4), und die Hinweise aus NF Schritt 3 | ein Paket zu kern 7 Nr. 13 bis 20 (Kasten `smallness`) |
| die Operatoren der Bibliothek: `fill`, `blur`, `noise2`, `resize`, `upsample`, `mips`, `size-of` als Operator, `draw-points` und die anderen Zeichen-Operatoren, der Treffertest (E12), die Werte von `:format`, „`length` doppelt belegt“, „Filtern von 32-Bit-Float ist in wgpu optional“ (E9, vorgemerkt) | NM |
| wie die Engine die Werte der GPU gegen das Modell misst (Toleranz, Golden Images auf lavapipe) | der Schritt der Engine, der die GPU bringt (ADR-0053, Schnitt C oder B) |
| `(Array T n)` und Typen mit Größe, `readback` mit einer Dimension (`32-scopes` Zeile 42, `28-ledraum` Zeile 44) | Typen (K20) |
| die Bits eines NaN auf CPU und GPU | eine eigene Frage, wie im Nachdenken über die Daten der Engine vermerkt |
| die Bits von `sin`, `exp`, `pow` auf der CPU | NR-77; auf der GPU gilt AN-03 |
| `random` im Pixel-Delegate mit der Position als Salz (E9, aus E7 und E8) | kern 4.6 (Identität und Zufall) |

## Belege

- Gelesen: `kern.md` 6, 9.1, 9.2, 9.4 und die Vorrede; `korpus/befunde.md` E9 bis E12, W7, V4, K15, N26.2, N27.3, N27.5, N32.3; `formal.md` Abschnitt 3 (AN2, AN3) und 9 (R2, R3, NR2, NR4, NR12, NR13); `ne-abschluss.md` 5.2b, 6.1a, 6.5, 6.6 und NE9; `nd-abschluss.md` N19 und die Absätze zu Journal und Trockenlauf; `nf-abschluss.md` Schritt 1 Nr. 8 und 12 und Schritt 2; die Probe (`probe/v2/fuga_check.py`) mit ihren Fällen und der Fehlerkorpus.
- WGSL, Text der Spezifikation in gpuweb/gpuweb, Zweig `main` bei e868a14 (`wgsl/index.bs`), gelesen am 13.12.2026: `x + y`, `x - y`, `x * y` „Correctly rounded“, was nach der Definition dort jede der beiden Nachbarzahlen erlaubt, und „No rounding mode is specified. An implementation may round an intermediate result up or down.“; „An implementation may reassociate operations.“ und „An implementation may fuse operations if the transformed expression is at least as accurate as the original formulation.“; „Implementations may ignore the sign field of a floating point zero value.“; der Abschnitt „Floating Point Accuracy“ nennt nichts zum Filtern von Texturen; `x / y` „2.5 ULP for `|y|` in the range [2^-126, 2^126]“; `exp(x)` „`3 + 2 * |x|` ULP“; `sin(x)` „Absolute error at most 2^-11 when `x` is in the interval [-π, π]“; `pow(x, y)` „Inherited from `exp2(y * log2(x))`“; „Implementations may assume that overflow, infinities, and NaNs are not present during shader execution“; Subnormale „may be flushed to zero“; beim Umwandeln in ein Format, in dem die Zahl nicht genau liegt: „WGSL does not specify whether the higher or lower representable value is chosen, and different instances of such a conversion may choose differently“; `mix` „`e1 * (T(1) - e3) + e2 * e3`“.
- Zahlen in binary32 und binary16 mit Pythons `struct` nachgerechnet (Formate `f` und `e`). Mit `spec.py run` auf `main` bei 6e3ba5e: `(sum [100000000.0 1.0 -100000000.0 1.0 1.0 1.0])` ergibt 2.0, `(sum [100000000.0 1.0 1.0 1.0 -100000000.0 1.0])` 0.0, `(* 0.1 3.0)` 0.30000001192092896, `(/ 7 0)` 0; `(generate (rel 1.0) (fn [p] 0.25))`, `readback`, `select` und `texel` halten am Kasten `library`, `(count (pool Float :capacity 8))` am Kasten `gpu-pools`.
- Summenbaum in Blöcken: im Nachdenken über die Daten der Engine am 13.12.2026 nachgerechnet, 3000 Längen, jede Blockgröße von 2 bis 256, kein abweichendes Bit (Claude Doc „Was die Engine schon jetzt tragen sollte“, Punkt 3).
- Korpus: `mean` ohne `:else` über ein Raster dreimal (`32-scopes` Zeile 16, `projekt/tests/szenen.fuga` Zeile 18, F16 Zeile 8); `select` in F11 und `19-fehler`; `readback` ohne `:delay` in `02-partikel` (dort auch ohne Startwert) und `32-scopes`; Koordinaten in `02-partikel`, `12-kunde` und `36-bedienung` wie unter F5; `(List Emitter :max 8)` in `17-rauch`; `:size [640 360]` an einem `Test` in `projekt/tests/szenen.fuga`.
- Die Reservierung der Nummern steht in der Planung des Projekts: ADR-0058, die Kapitel 66-gpu, 67-rasters und 68-draw, AN-03, NR-78 bis NR-85, die Codes der Probe und die neuen ab `E-GPU-14` und `W-HINWEIS-11`; dazu jetzt `E-GPU-15`, `E-GROESSE-02` und `W-HINWEIS-12`. ZS-26 brauche ich nicht.

## Was danach passiert

Die Karten kommen erst, wenn du sagst, dass du bereit bist, eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich an diesem Dokument nur noch sein Ende: Was eine Wahl anders macht als hier, steht in einem Nachtrag mit Datum und Uhrzeit.

Danach bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0058 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; die Kapitel 66-gpu (Ort, GPU-Körper, die Zeilen von 9.2, Schleifen, `readback`), 67-rasters (Raster, `generate`, Lifting, Größen, Randregeln, Formate, `sample`, Aggregate) und 68-draw (Geometrie, `draw`, Mischen) mit ihren Regeln und Beispielen; die Annahme AN-03; den Code im Modell. Das Modell rechnet ein Raster dann als Folge seiner Texel in Zeilenfolge, bei einer Bezugsgröße, die das Beispiel nennt. Dafür braucht ein Beispiel eine Angabe seiner Bezugsgröße, so wie ADR-0057 die Angabe `effects=` gebracht hat; das ist eine Änderung an den Werkzeugen und kommt als eigener Vorschlag mit eigener Karte, wenn der Bau so weit ist. `draw` rechnet das Modell nicht und hält an einem Kasten. Was Typen braucht, die das Modell noch nicht rechnet (Vektoren, `Color`, binary16, Records als Texel, Enums mit Payload), hält ebenfalls an einem Kasten; wo dieses Dokument für ein solches Beispiel ein Ergebnis nennt, nennen die Entscheidung und „For Johannes“ es als Abweichung.

Auf `main` ändert sich dadurch: Die Kästen `gpu-pools` und `rasters` in 64-collections gehen in die neuen Kapitel über; der Kasten `texel-entry` in 46-entered wird eine Regel mit Befund, und `abdunkeln` aus ENTER-05 ergibt `E-LIFT-02`. Unter P5 A bekommt LET-03 seinen neuen Wortlaut. Die Beispiele mit `(output main (fill (rel 1.0) …))` halten weiter an `fill`, das zur Bibliothek gehört. Das Paket hängt an zwei offenen Pull Requests: an Islands (PR 165) für den Kopf einer Island und `:size` (P4) und an Reinheit (PR 166) für die Codes in GPU-Körpern (Z11, PURE-56). Der Pull Request ist Klasse C. Mit deinem „merge PR n“ für ihn ist das Paket entschieden, und seine Regeln sind `decided` (ADR-0043 Satz 8 und 9).

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2), außer N13 bis N18, die an den Karten 6 bis 8 hängen. Wählst du auf einer Karte eine andere Antwort, steht der neue Wortlaut in einem Nachtrag am Ende, bevor gebaut wird. Die Spalte „mehr als in der Empfehlung“ nennt, was ein Satz darüber hinaus festlegt oder was neben ihm gilt; die Spalte „Speicher oder Reihenfolge“ sagt, ob der Satz eine Speicherform oder eine Reihenfolge festlegt, die die Engine sonst frei wählen dürfte. Die Folgerungen Z1 bis Z13 stehen schon als Sätze in ihrer Tabelle.

| Nr | zu | Satz | mehr als in der Empfehlung | Beispiel | Speicher oder Reihenfolge |
| --- | --- | --- | --- | --- | --- |
| N1 | F1 | Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element. | gilt für `generate`, Lifting und Pools; `draw` prüft lavapipe (E12) | `(generate (rel 1.0) (fn [p] (* 0.1 (+ p.uv.x 2.75))))` bei 2 × 1 ergibt `[0.30000001192092896 0.3499999940395355]` | nein |
| N2 | F1 | Auf der GPU weicht eine Rechnung höchstens so weit von ihrer Bedeutung ab, wie WGSL es zulässt, auch mit umgeordneten und zusammengefassten Schritten, und `sample` mit Filter so weit, wie die GPU filtert; zwei Läufe desselben Kernels stimmen deshalb nur ungefähr überein. | eine Annahme, AN-03, wie AN-02 für die CPU, mit dem Satz von AN3 aus `formal.md`; WGSL lässt bei Überlauf, Unendlich und NaN jedes Ergebnis zu, darf Subnormale zu null machen und das Vorzeichen einer Null übergehen | dasselbe auf einer GPU: je Texel die Zahl aus N1 oder ihr anderer Nachbar, 0.29999998211860657 oder 0.3500000238418579 | nein |
| N3 | F2 | Was keine Regel in einem GPU-Körper verbietet, darf dort stehen. | eine neue Form sagt in ihrem Paket, ob sie auf der GPU geht | das Enum mit Payload unter F2 ergibt `[0.25 0.0]` | nein |
| N4 | F2 | `!`, `raise`, `catch` und `try` in einem GPU-Körper sind `E-GPU-05`. | für `catch` sagt NE3 Nr. 3 nur „in einem GPU-Körper steht es nicht“; der Code für `catch` und `try` ist neu | F37, `(div! 1.0 p.uv.x)` in `generate`, ist `E-GPU-05` | nein |
| N5 | F3 | Ein Aggregat über ein Raster nimmt die Texel nach steigendem `x`, dann `y`, dann `z` und rechnet über diese Folge wie über eine Liste. | mit dem Baum von COLL-52 und dem Vergleich von COLL-59; die Engine darf in Blöcken von 2^k Texeln rechnen | `(sum r)` mit `r` = `[100000000.0 1.0 -100000000.0 \| 1.0 1.0 1.0]` ergibt 2.0 | Reihenfolge ja, mit Absicht; Speicher nein |
| N6 | F4 | Oberste Ebene ist jede Stelle außerhalb eines GPU-Körpers. |  | `pegel` aus F4, ein `readback` im Körper eines `defop`, ist erlaubt | nein |
| N7 | F5 | In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`. | die erste Zeile liegt oben, wie bei Texturen und Bildern in WebGPU | `(vec2 0.5 0.5)` ist bei 1920 × 1080 der Pixel (960, 540) | nein; eine Lage, kein Speicher |
| N8 | P1 | `p.px` ist die Lage des Texels, ab 0 gezählt, und `p.size` die Größe des Rasters, in einer Textur als `IVec2`, in einem Volumen als `IVec3`. |  | bei 4 × 2 hat der letzte Texel `p.px` (3, 1), und `p.size` ist (4, 2) | nein |
| N9 | P1 | `p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, auf die nächste Zahl in binary32 gerundet. |  | Texel (3, 1) bei 4 × 2 hat `p.uv` (0.875, 0.75) | nein |
| N10 | P2 | Jedes Raster hält seine Texel im Format seines Texel-Typs, auch eines, das nur zwischen zwei Rechnungen steht. |  | `(* c 3.0)` mit `c` aus `(rgb 0.1 0.1 0.1)` ergibt je Kanal 0.2998046875 | Speicher nein: das Format sagt, welche Zahlen ein Texel haben kann, nicht wo er liegt; ein verschmolzener Shader rundet an jedem Raster |
| N11 | P2 | Wird eine Zahl in ein Format mit weniger Bits gebracht, ist sie die nächste Zahl dieses Formats, bei Gleichstand die mit gerader letzter Stelle. | eine Zahl ab 65520 wird in 16 Bit unendlich | 0.1 ist in 16 Bit 0.0999755859375 | nein |
| N12 | P3 | `sample` mit Filter mischt in einer Textur die vier nächsten Texelmitten bilinear, in einem Volumen die acht nächsten trilinear, erst in `x`, dann in `y`, dann in `z`, jeweils als `a · (1 − f) + b · f` in binary32. | die Nachbarn außerhalb nach `:edge`; `f` aus der Lage nach N7 | `(sample r (vec2 0.375 0.5))` mit `r` = `[0.0 1.0]` bei 2 × 1 ergibt 0.25 | Reihenfolge der Schritte ja; Speicher nein |
| N13 | P4 | Die Bezugsgröße einer Island ist ihr `:size`; ohne `:size` die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt. | „erster“ im Text; Karte 6 | `main` mit `(output main bild)` auf einem Bildschirm mit 1920 × 1080: 1920 × 1080 | nein |
| N14 | P4 | Hat eine Island keine Bezugsgröße, ist ein `(rel k)` in ihr `E-GROESSE-02`. | Karte 6 | eine Island ohne `:size`, die nur sendet und `(rel 0.5)` benutzt | nein |
| N15 | P5 | Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`. | ersetzt den Wortlaut von LET-03; Karte 7 | `hell (readback m 0.5)` vor `m` unter P5: 0.5, 0.25, 0.125 | nein |
| N16 | P6 | `(readback g start :delay k)` liefert den Wert von `g` von genau k Ticks davor, in den ersten k Ticks `start`. | Karte 8 | `(readback g 0.0 :delay 2)` unter P6: 0.0, 0.0, 1.0, 2.0, 3.0 | nein |
| N17 | P6 | Die Zahl k hinter `:delay` ist eine ganze Zahl im Text, mindestens 1; sonst ist es `E-GPU-13`. | die Zahl im Text; Karte 8 | `:delay 0` ist `E-GPU-13` | nein |
| N18 | P6 | Mit `:latest` liefert `readback` beim Rechnen ohne Echtzeit den Wert aus dem Tick davor, im ersten Tick `start`; in Echtzeit den neuesten, der angekommen ist und mindestens einen Tick alt ist, und welcher das war, ist ein Eingang des Ticks. | Karte 8 | `(readback g 0.0)` unter P6: 0.0, 1.0, 2.0, 3.0, 4.0 | nein |
| N19 | P6 | Der Startwert eines `readback` gilt wie der Startwert eines `prev`: rein, Lesen erlaubt. | sein Code ist damit `E-REIN-05`, wie PORT-31 im Paket Islands es für `:init` an einem Leser sagt | `(readback g (zaehler))` mit einem Operator `zaehler`, der Zustand hat, ist `E-REIN-05` | nein |
| N20 | P7 | `(rel k)` ist die Bezugsgröße mal k in jeder Richtung, in binary32 gerechnet und abgerundet, mindestens 1. |  | `(rel 0.5)` ist bei 1921 × 1081 genau 960 × 540, `(rel 0.0001)` bei 1920 × 1080 genau 1 × 1 | nein |
| N21 | P7 | In `(vox x y z)` zählt eine Seite unter 1 wie 1. | wie eine Schrittzahl unter null nach COLL-11; damit hat jedes Raster mindestens einen Texel (Z4) | `(vox 0 4 4)` ist 1 × 4 × 4 | nein |
| N22 | P8 | Zwei Größen stehen beim Übersetzen als verschieden fest, wenn ihre Dimensionen verschieden sind und keine null ist, oder wenn beide `(rel …)` oder beide `(vox …)` mit verschiedenen Zahlen im Text sind; dann ist es `E-GROESSE-01`. | „derselbe Ausdruck“ gilt durch Namen und `size-of` hindurch | F06, `(+ (fill (rel 1.0) 0.5) (fill (rel 0.5) 0.5))`, ist `E-GROESSE-01` | nein |
| N23 | P8 | Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck in diesem Tick. | „Fehlerstatus“ aus E9 Regel 5 | `(+ a b)` mit `a` aus `(rel (control zoom))` und `b` aus `(rel 1.0)`: bei zoom 0.5 kein Wert | nein |
| N24 | P9 | Außerhalb des Rasters liest `:clamp` den nächsten Texel am Rand. |  | `[10 20 30]` bei `x` −1: 10 | nein |
| N25 | P9 | Mit `:zero` ist es der neutrale Wert des Texel-Typs: 0 bei Zahlen, Vektoren und Farben, `false` bei `Bool`, bei einem Record jedes Feld so. | `false` bei `Bool` ist Lesart; ein Enum bleibt offen (NR-80) | bei −1: 0 | nein |
| N26 | P9 | Mit `:wrap` ist es der Texel beim Index modulo der Größe. | auch bei negativem Index ein Texel des Rasters | bei −1: 30 | nein |
| N27 | P9 | Mit `:mirror` ist es der gespiegelte Texel, und der Randtexel kommt dabei zweimal vor. | wie `mirror-repeat` in WebGPU | bei −1: 10, bei −2: 20 | nein |
| N28 | P10 | In einem GPU-Körper ist eine Liste der CPU nur über `(bounded liste n)` lesbar. | `n` als Zahl im Text (N29) | `(fold 0.0 (bounded quellen 8) (fn [a q] (+ a q.kraft)))` unter P10 ergibt 1.75 | nein |
| N29 | P11 | In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht: eine Zahl im Text als Schrittzahl oder als `:max`, bei einer `Seq` eine Quelle mit einer solchen Zahl; sonst ist es `E-SCHLEIFE-02`. | ein Name ist keine Zahl im Text, auch wenn er an eine gebunden ist | `(fold 0.0 (range n) (fn [a i] (+ a 1.0)))` in einem `generate` ist `E-SCHLEIFE-02` | nein |
| N30 | P11 | `(range n :max m)` liefert höchstens m Elemente; ist n größer, liefert es m, und die Runtime warnt. |  | `(range 10 :max 4)` ist `[0 1 2 3]`, mit Warnung | nein |
| N31 | P11 | Läuft ein `defop` in einem GPU-Körper, gelten diese Grenzen für seinen Körper, und der Fehler steht am Aufruf und nennt den Weg. | mit `:gpu` steht er an der Definition (W7 Regel 4) |  | nein |
| N32 | P12 | Eine Warnung aus einem GPU-Körper kommt als eine Meldung je Ausdruck und Tick, mit der Zahl der Texel oder Elemente, an denen sie entstand. |  | `(generate (rel 1.0) (fn [p] (/ 7 (- p.px.x 1))))` bei 4 × 1 ergibt `[-7 0 7 3]` und „Teilen durch null in 1 Texel“ | nein |
| N33 | P14 | Ein Raster als Bedingung von `when`, `every-when` oder `reset-when` ist `E-LIFT-01`, auch ein Raster mit null Dimensionen. | wie `if` und `match` in 9.2 | `(every-when (> (mean a :else 0.0) 0.5) …)` ist `E-LIFT-01` | nein |
| N34 | P14 | Ein Wert auf der GPU als Größe ist `E-GPU-02`. | Größen liegen auf der CPU (kern 6.3 Nr. 1) | `(generate (rel (mean a :else 0.0)) f)` ist `E-GPU-02` | nein |
