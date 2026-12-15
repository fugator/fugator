# Raster und GPU: Fragen zum Entscheiden

Paket Raster und GPU, [Issue #178](https://github.com/fugator/fugator/issues/178). Stand vor der ersten Karte: 13.12.2026, geprüft an `main` bei 63354b7, nach der Durchsicht mit frischem Kontext im Pull Request 181 (25 Einwände, eingearbeitet). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket fragt, was `kern.md` 6.1 (Ort), 6.2 (Raster), 6.3 (Schleifen, Bedingungen, Readback) und 6.4 (Zeichnen) offenlassen, dazu die Tabelle in 9.2 (was auf der GPU nicht geht) und die Zeilen „GPU-fähig“ und „darf in `:exact` laufen“ in 9.4. Wo `kern.md` anders formuliert als `korpus/befunde.md`, gilt der Wortlaut dort; so sagt es die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“ Das betrifft E9, E10, E12, W7 und den Teil von E11, der die GPU betrifft. Dazu kommt, was das Paket Sammlungen hierher gegeben hat (sein Abschnitt „Nicht in diesem Paket“, vier Zeilen: was auf der GPU nicht geht; wie eine Warnung aus einem GPU-Körper ankommt und `:max` im Shader; Aggregate über Raster, `Seq` mit Grenze, `(range n :max m)` und eine `Seq` der CPU, die an einen GPU-Pool angehängt wird; `(Array T n)` als Typ eines `readback`), die offenen Punkte R2, R3, NR2, NR12 und NR13 aus `formal.md` Abschnitt 9 und die Annahme AN3 aus `formal.md` Abschnitt 3. Ob `draw` (6.4) in diesem Paket bleibt, fragt F6.

Aus dem Nachdenken über die Daten der Engine vom 13.12.2026 (Claude Doc „Was die Engine schon jetzt tragen sollte“) kommen drei Vorgaben: Wie ein Raster im Speicher liegt, ist nie sichtbar. Aggregate rechnen auf der GPU mit demselben festen Baum wie auf der CPU. Und jeder neue Satz wird darauf geprüft, ob er eine Speicherform oder eine Reihenfolge festlegt, die die Engine sonst frei wählen dürfte; dafür hat der Wortlaut am Ende eine eigene Spalte.

**Stand.** Auf `main` bei 63354b7 kennt das Modell kein Raster. Zu `(generate (rel 1.0) (fn [p] 0.25))` sagt `spec.py run` `not determined  library: Operator generate in Zeile 1`, ebenso zu `readback`, `select` und `texel`. An einem Pool ohne `:domain :cpu` hält es am Kasten `gpu-pools`, und wo ein Aggregat ein Raster bekommen könnte, am Kasten `rasters` (beide in 64-collections). Von den 19 nummerierten Sätzen in 6.1 bis 6.4 hat keiner eine Regel (`spec.py sources`: 34 von 110 Sätzen des Kerns haben eine). Entschieden sind schon COLL-15 (Werte fester Größe im GPU-Pool), COLL-38 (`fold` über einen Pool nur auf der CPU), COLL-44 (`:max` an `iterate` auf der CPU freiwillig), COLL-46 und COLL-52 (fester Baum der Aggregate), COLL-07 (Zustand über einer `Seq` nur auf der CPU), LET-03 (Vorwärtsverweise nur in `prev`), CYCLE-01 (ein Kreis läuft durch ein `prev`), ZS-10 und AN-02, und seit dem Merge von PR 176 am 13.12.2026 um 20:55 UTC ADR-0053 bis ADR-0055 (der erste Schritt der Engine; ADR-0054: Die Engine sagt zu jedem Programm dasselbe wie das Modell). Als `proposed` stehen NUM-01 und NUM-02 („auf der CPU wie auf der GPU“), NUM-11 (Rundung auf der CPU), NUM-15 (`Int` durch null ergibt 0), ENTER-05 (`(entered?)` im eigenen Zweig eines Texel-Operators), PURE-03 (`readback` zählt als Zustand) und PURE-35 (ein Code je Stelle); ihr Wortlaut steht in entschiedenem Text, und sie warten darauf, dass du sie mit ihren Beispielen siehst.

**So liest du es.** F1 bis F6 sind Wurzelfragen: Ihre Antwort trägt viele Regeln. Die kleinen Fragen P1 bis P15, die Folgerungen Z1 bis Z14 mit den wortgleichen Sätzen Z1.1 bis Z1.66 und der Wortlaut N1 bis N36 bekommen nur dann eine eigene Karte, wenn die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht, wenn entschiedene Texte einander widersprechen, oder wenn das zweifelhaft ist (ADR-0047 Satz 1 und 2). Dazu kommt T1, eine Änderung an den Werkzeugen, ohne die das Paket seine Beispiele nicht prüfen kann. Welche Punkte eine Karte bekommen, sagt der nächste Abschnitt: elf Karten, je eine Frage. Was keine Karte bekommt, entscheidest du mit dem Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden dieser Punkte einzeln.

Beispiele mit Rastern nennen ihre Bezugsgröße, etwa „bei 4 × 2“: vier Texel breit, zwei hoch. Ein Raster schreibe ich Zeile für Zeile, mit `|` zwischen den Zeilen: `[1.0 2.0 | 3.0 4.0]` ist ein Raster 2 × 2 mit der ersten Zeile 1.0, 2.0. Zahlen sind `Float` in binary32 (ADR-0017) und so geschrieben, wie das Modell sie zeigt. Gerechnet habe ich sie mit dem Modell auf `main`, wo es das schon kann (Listen, Summen), sonst mit Pythons `struct` (Format `f` für binary32, `e` für binary16).

**Zusagen.** ZS-10 sagt: „auf der CPU auf das Bit, auf der GPU so genau, wie zwei Rechner übereinstimmen“. Mit F1 A rechnet die Referenz auf der CPU jeden Wert auf das Bit; auf der GPU darf eine Rechnung mit `Float` so weit abweichen, wie WGSL es für ihre Genauigkeit erlaubt und, beim Filtern von `sample`, wie die GPU filtert, und die neue Annahme AN-03 nennt das. F3 legt die Reihenfolge der Aggregate fest; damit gibt ein Aggregat auf der CPU auf jedem Rechner dasselbe Bit, und die GPU wird an diesem Wert gemessen. Was ein Compiler für die GPU nach WGSL noch umordnen darf, deckt AN-03. Ausgenommen bleibt, was ZS-10 selbst ausnimmt: auf der GPU, „was an der Reihenfolge gleichzeitiger Schreiber hängt“, etwa additives Zeichnen in ein Float-Format. ZS-19 (Nie im selben Tick) berührt das Paket nicht. Die fünf Gesetze ZS-20 bis ZS-24 (ADR-0049, `proposed`) sprechen über Formen, deren Bedeutung das Paket nicht ändert; `(if true p p)` ist auch dann `p`, wenn `p` ein Raster ist, weil die Bedingung eines `if` ein Wert der CPU ist. Keine Empfehlung ändert eine versiegelte Entscheidung; N6 grenzt „oberste Ebene“ auf die Regeln über die GPU ein, damit ADR-0024 seinen Sinn behält (F4). Antwort B von F6 machte für `draw` eine Ausnahme von ADR-0043 Satz 6, Antwort C ginge gegen die Prüfung, die E12 für `draw` festlegt. Antwort A von P5 ändert die entschiedene Regel LET-03; deshalb hat P5 eine Karte, und das Paket bleibt Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen und die Konflikte: Punkte, an denen entschiedene Texte einander widersprechen, ohne dass entschiedener Text sagt, welcher gilt, oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht. Im Zweifel bekommt ein Punkt eine Karte, ebenso, wenn du es verlangst (ADR-0047 Satz 1 und 2). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Was das Modell für einen Wert auf der GPU rechnet | Wurzel: trägt P2, P3, P12 und N1, N2, N10 bis N12 | E12: „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ ADR-0017 Satz 2 und Satz 11 (Formate auf beiden Seiten, Rundung nur auf der CPU); ZS-10; ADR-0054 Satz 2, 4 und 7 (entschieden am 13.12.2026) |
| 2 | F2 Was in einem GPU-Körper stehen darf | Wurzel: trägt N3, N4, P10, P11 und jede Form späterer Pakete | kern 6.1 Nr. 2: „Die Liste steht in Abschnitt 9.2.“ kern 9.4, Zeile „GPU-fähig“: „Körper in der Teilmenge für WGSL (W7)“ |
| 3 | F3 Reihenfolge der Aggregate über einem Raster | Wurzel; legt mit Absicht eine Reihenfolge fest | E2: „Parallel sind nur benannte Aggregate mit fester Baum-Reihenfolge“; COLL-52; E9 Regel 1: „Aggregate liefern das Raster mit null Dimensionen.“ |
| 4 | F4 Was „oberste Ebene“ in den Regeln über die GPU heißt | Wurzel und Konflikt: ADR-0024 legt das Wort für den `defop` anders fest; NE liest es an einer Stelle vielleicht enger, die Probe sicher | kern 6.3 Nr. 2 bis 4; E8; E10; E12: „Nur auf oberster Ebene.“; ADR-0024 (versiegelt): „Auf oberster Ebene steht eine Form, die in keiner anderen Form steht, wie die Formen, die der Leser für ein Programm liefert.“; NE Schritt 3, Abschnitt 7 („Grenzen“); Fehlerkorpus W03 |
| 5 | F5 Koordinatenraum in 2D | offen als eigene Entscheidung | E12: „Offen als eigene Entscheidung: Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit).“ kern 6.4 Nr. 4: „Offen: der Koordinatenraum für 2D (E12).“ |
| 6 | F6 Ob `draw` zu diesem Paket gehört | Konflikt: Der Pull Request eines Pakets bringt den Code, mit dem das Modell seine Regeln rechnet; für `draw` ist die Referenz aber lavapipe | ADR-0043 Satz 6; E12 („Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe …“); kern 6.4 |
| 7 | P4 Woher eine Island ihre Bezugsgröße nimmt | Zweifel: was „Ausgang“ und „sonst“ heißen, und dass eine Island ohne beides keine Bezugsgröße hat | E9 Regel 12: „Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`).“ |
| 8 | P5 Ein Kreis, der nur durch `readback` läuft (Probe NR2) | Konflikt: Antwort A ändert die entschiedene Regel LET-03 | kern 4.1 Nr. 4 (LET-03): „Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ kern 4.1 Nr. 5: „`readback` zählt für die Kausalität wie `prev` (E10).“ |
| 9 | P6 Was `readback` ohne Echtzeit liefert | Zweifel: Welche „Soll-Verzögerung“ `:latest` hat, sagt kein Text | E10: „`:latest` (Standard) oder `:delay k` (genau k Ticks; …)“, „Beim Rechnen ohne Echtzeit wartet Readback auf seine Soll-Verzögerung.“ |
| 10 | P8 Wann zwei Größen beim Übersetzen verschieden sind (Probe R3) | Zweifel: zwei Lesarten von „derselbe Ausdruck“ | E9 Regel 5: „Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind. Wo das erst zur Laufzeit feststeht, prüft die Laufzeit (Fehlerstatus).“ |
| 11 | T1 Wie ein Beispiel seine Bezugsgröße nennt | Änderung an den Werkzeugen (`AGENTS.md` Regel 18), eine eigene Entscheidung (ADR-0062); das Paket wartet auf sie | ADR-0057 (die Angabe `effects=` als Vorbild); ADR-0043 Satz 4 und 6 |

Ohne Karte bleiben P1 bis P3, P7 und P9 bis P15, die Folgerungen und der übrige Wortlaut: Sie folgen entschiedenem Text, oder sie ergänzen ihn, wo keiner spricht, ohne etwas Entschiedenes zu ändern. Bei P2 und P11 hatte ich Zweifel und nehme sie zurück. P2 (Format auch an einem Zwischenwert): E9 Regel 10 („Jeder Ausdruck bedeutet ein fertiges Raster; Verschmelzen ist Optimierung“), Regel 15 (Formate nach Texel-Typ) und W7 Regel 6 (Optimierungen nur „im zugesagten Rahmen“) lassen nur eine Lesart zu; der Zweifel galt den Kosten, nicht dem Sinn. P11 (Grenzen von Schleifen im GPU-Körper): NE 6.6 Punkt 7 sagt es für jede Schleife („Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze; hängt ihre Länge an Daten, wird sie darauf begrenzt“), und für `iterate` hält die Karte 17 von ADR-0052 die Pflicht ausdrücklich fest („Pflicht bleibt :max im Shader und über Raster (E10, kern 6.3 Nr. 2)“). Siehst du das anders, bekommt der Punkt eine Karte.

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
| `Int` in 32 Bit und `Float` in binary32 auf CPU und GPU; ein Literal hat auf beiden dieselben Bits; die Rundung der Grundrechenarten legt Satz 11 nur für die CPU fest. Dass ein Raster seine Texel im Format von kern 6.2 Nr. 7 speichert, steht dort als Erläuterung unter „Vorschlag“ | ADR-0017 Satz 1, 2, 10 und 11 | |
| Der Delegate von `generate` und Texel-Operatoren sind rein (Meldung `E-LIFT-02`), Slots von `draw` rein wie Delegates; ein Code je Stelle | kern 9.1; ADR-0042 (PURE-35, `proposed`) | Fehlerkorpus F11 |
| Die Zahlen von `explain` gehören nicht zur Bedeutung des Programms | kern 6.5, E10 | |
| Die Größe eines Rasters wird umgerechnet, `Color` und Daten linear, `Int` und `Bool` nächster Nachbar, `:resize` an der Zelle ändert das; das gilt auch ohne Swap bei geänderter Bezugsgröße | E17 Regel 10 (ND, abgeschlossen am 01.12.2026; `nd-abschluss.md` ändert dort nur die Domäne eines Pools) | |
| Ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit; „Fehlerstatus“ heißt damit Fehler bei E9 Regel 5 (Größen) und Warnung bei E10 (verpasste Frist) und E11 (voller Pool, `bounded`) | NE1, „Die übrigen Folgen für Schritt 1“, Punkt 1 (bestätigt am 02.12.2026) | |
| Eine Meldung ist ein Zustand mit Ursache, drei Zuständen und Zählern; Instanzen eines Operators und Elemente eines `for-each` stehen in der Meldung und machen keine eigenen | NE 9 Punkt 2 (entschieden am 03.12.2026) | |
| „Gibt das Modell einem Programm Werte, gibt die Engine dieselben Befunde und in jedem Tick denselben Wert und dieselben Wirkungen, auf der CPU auf das Bit.“ Ist das Modell nicht bestimmt, gibt die Engine keinen Wert (Satz 4); jede andere Abweichung lässt ihre Prüfung scheitern (Satz 7). Die GPU gehört nicht zum ersten Schritt der Engine | ADR-0054 Satz 2, 4 und 7, ADR-0053 Satz 4, entschieden am 13.12.2026 (PR 176) | |

## Wurzelfragen

### F1 Was das Modell für einen Wert auf der GPU rechnet

**Empfehlung.** A: Für jeden Wert auf der GPU rechnet das Modell, was die Referenz auf der CPU rechnet: nach den Sätzen der Zahlen, die für die CPU gelten (ADR-0017 mit NUM-11, ADR-0020 bis ADR-0022), mit den Bits der Bibliothek, die die offene Frage NR-77 für die CPU klärt, und mit jedem Raster im Format seines Texel-Typs (P2). Eine Rechnung mit `Float` darf auf der GPU davon so weit abweichen, wie WGSL es für ihre Genauigkeit erlaubt: jeder Schritt mit seiner Genauigkeit, dazu umgeordnete und zusammengefasste Schritte, und beim Filtern von `sample`, für das WGSL keine Genauigkeit nennt, so weit, wie die GPU filtert. Ein Schritt mit `Int` oder `Bool` gibt aus denselben Argumenten dasselbe Ergebnis wie die Referenz. Die neue Annahme AN-03 nennt das. Ob das Modell auch `draw` rechnet, fragt F6.

**Warum es offen ist.** Dass es eine Referenz auf der CPU gibt, ist entschieden: E12 sagt „"CPU gegen GPU" gilt für `generate`, Lifting und Pools“, und NE9 Punkt 5 sagt für den Debugger: „Die Werte rechnet der Referenz-Interpreter auf der CPU, den es als Orakel für `generate`, Lifting und Pools gibt (E12, Prüfung); daneben steht der Wert der GPU. Ein Unterschied zeigt einen Fehler in der Übersetzung oder die Grenze der Genauigkeit.“ NE 8.1 Punkt 8 ergänzt dazu: „Die CPU-Referenz für einen Texel oder ein Element sieht nicht, was andere Elemente im selben Pass schreiben“. Welche Zahlen diese Referenz gibt, sagt kein Text. ADR-0017 legt die Formate für beide Seiten fest (Satz 1 und 2: „auf der CPU wie auf der GPU“), die Rundung aber nur für die CPU (Satz 11: „Auf der CPU rechnen die Grundrechenarten mit `Float` nach IEEE 754 in binary32, gerundet zur nächsten Zahl …“); seine Erläuterung dazu: „Auf der GPU gilt für die Genauigkeit der Rechnungen, was WGSL zusagt; Satz 11 legt nur die CPU fest.“ WGSL lässt bei `+`, `-` und `*` jede der beiden Nachbarzahlen zu („No rounding mode is specified. An implementation may round an intermediate result up or down.“), bei `/` 2,5 ULP, bei `sin` einen absoluten Fehler bis 2⁻¹¹, und beim Umwandeln in ein Format mit weniger Bits wieder beide Nachbarn („different instances of such a conversion may choose differently“). Es darf Schritte außerdem umordnen („An implementation may reassociate operations.“) und zusammenfassen, wenn das Ergebnis mindestens so genau bleibt („An implementation may fuse operations if the transformed expression is at least as accurate as the original formulation.“); für das Filtern von Texturen nennt es keine Genauigkeit.

Seit dem 13.12.2026 ist ADR-0054 entschieden. Satz 2: „Gibt das Modell einem Programm Werte, gibt die Engine dieselben Befunde und in jedem Tick denselben Wert und dieselben Wirkungen, auf der CPU auf das Bit.“ Satz 4: „Ist das Modell nicht bestimmt, gibt die Engine keinen Wert, keine Wirkung und keinen Befund, den das Modell nicht gibt.“ Satz 7: „Die Prüfung der Engine scheitert an jeder anderen Abweichung vom Modell, …“. „Auf das Bit“ verlangt Satz 2 nur auf der CPU; was „denselben Wert“ auf der GPU heißt, sagt er nicht. Unter A lese ich es mit ZS-10 („auf der GPU so genau, wie zwei Rechner übereinstimmen“) und AN-03: Ein Wert der GPU ist derselbe, wenn er höchstens so weit abweicht, wie AN-03 zulässt, und erst dann ist es eine Abweichung nach Satz 7. Wie die Prüfung der Engine das misst, legt der Schritt der Engine fest, der die GPU bringt; zum ersten gehört sie nicht (ADR-0053 Satz 4: „Die GPU gehört nicht zum ersten Schritt.“).

**Antworten.**

- **A** (Empfehlung) Referenz nach den Sätzen der CPU; eine Rechnung mit `Float` weicht auf der GPU höchstens so weit ab, wie WGSL es erlaubt (AN-03).
- **B** Das Modell gibt einem Wert auf der GPU keine Zahl. Es prüft nur, was wo stehen darf, und hält an jedem Wert auf der GPU an einem Kasten. Nach ADR-0054 Satz 4 gibt die Engine dann keinem Programm mit einem Wert der GPU einen Wert, bis eine neue Entscheidung das ändert.
- **C** Das Modell rechnet für jeden Wert auf der GPU ein Intervall: die kleinste und die größte Zahl, die bei der Genauigkeit, die WGSL je Schritt zusagt, aus den Sätzen der Zahlen herauskommen kann. Ein Wert der GPU ist richtig, wenn er darin liegt; „denselben Wert“ in ADR-0054 Satz 2 hieße auf der GPU „im Intervall“.

**Beispiele.** Bei 2 × 1 liegt `p.uv.x` bei 0.25 und 0.75 (P1). Rechnet die Engine `p.uv` auf der GPU mit `/`, darf schon `p.uv` 2,5 ULP abweichen: bei 0.25 sind das 0.2499999701976776 bis 0.2500000298023224.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(generate (rel 1.0) (fn [p] (* 0.1 (+ p.uv.x 2.75))))` | `[0.30000001192092896 0.3499999940395355]`; eine GPU darf je Texel abweichen: Texel 1 auch 0.2999999523162842, 0.29999998211860657 oder 0.30000004172325134, Texel 2 auch 0.34999996423721313, 0.3500000238418579 oder 0.3500000536441803 | nicht bestimmt (Kasten) | Texel 1: 0.2999999523162842 bis 0.30000004172325134; Texel 2: 0.34999996423721313 bis 0.3500000536441803 |
| `(generate (rel 1.0) (fn [p] (/ 7 (- p.px.x 1))))` bei 2 × 1 | `[-7 0]`: `Int` durch null ergibt 0 (NUM-15). WGSL selbst gäbe für 7 durch 0 die 7 (ADR-0054, „Beispiele“); die Engine muss auf der GPU 0 geben | nicht bestimmt | `[-7 0]`, ohne Intervall, weil `Int` genau rechnet |
| `(generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))`, Texel-Typ `Color`, gespeichert in 16 Bit | jeder Kanal 0.0999755859375, die nächste Zahl in binary16; eine GPU darf auch 0.10003662109375 geben | nicht bestimmt | 0.0999755859375 bis 0.10003662109375 |
| `(mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)` bei 4 × 1 | 0.5: (0.125 + 0.375) + (0.625 + 0.875) = 2.0, geteilt durch 4 | nicht bestimmt | ein Intervall um 0.5: Schon `/` allein darf auf der GPU 2,5 ULP abweichen, 0.4999999403953552 bis 0.5000000596046448; dazu kommen die Abweichungen von `p.uv` und der Summe |
| `05-raymarch`: 96 Schritte `iterate-until` je Pixel | jeder Pixel ein Wert auf das Bit | nicht bestimmt | ein Intervall, das mit jedem der 96 Schritte wächst |

Die Zahlen der ersten Zeile: 0.1 ist in binary32 0.10000000149011612. Mal 3.0 ergibt genau 0.30000000447034836; das liegt zwischen den Nachbarn 0.29999998211860657 und 0.30000001192092896, und die nächste ist die obere. Mal 3.5 ergibt genau 0.3500000052154064, zwischen 0.3499999940395355 und 0.3500000238418579; die nächste ist die untere. Die Mengen der GPU entstehen, wenn `p.uv` jede Zahl innerhalb von 2,5 ULP annimmt und `+` und `*` je eine der beiden Nachbarzahlen geben; nachgerechnet mit Pythons `fractions` und `struct`.

**Gründe.** Die Referenz ist entschieden (E12, NE9); offen ist nur ihre Zahl, und das Modell ist der Ort, an dem steht, was herauskommen muss (`AGENTS.md` Regel 11). Mit A ist der Code des Modells für einen Körper auf der GPU derselbe wie auf der CPU, je Texel ausgeführt; dasselbe gilt für die Engine, deren erster Schritt ein Programm in Rust ist, das auf der CPU rechnet (ADR-0053 Satz 1; Johannes wählte am 13.12.2026 „A auf dem Rückgrat“). Eine zweite Referenz in der Engine wäre die zweite Liste erwarteter Werte, die ADR-0054 zu Satz 1 ausschließt („Es gibt keine zweite Liste erwarteter Werte, die neben dem Modell gepflegt wird.“). Unter B gäbe die Engine nach Satz 4 keinem Programm mit Rastern einen Wert. Literale und Werte, die von der CPU zur GPU gehen, haben schon heute auf beiden Seiten dieselben Bits (ADR-0017 Satz 10); nur die Schritte mit `Float` runden verschieden.

**Gegenposition.** B: Es ist heute weniger zu bauen, und die GPU trifft die Bits ohnehin nie ganz; eine Referenz, die genauer aussieht als jede GPU, kann täuschen, etwa beim Filtern von `sample`, das die Hardware mit wenigen Bits rechnet. C sagt genau, was erlaubt ist, braucht aber für jede Funktion der Bibliothek und jedes Format eine Schranke, müsste jede Reihenfolge abdecken, in die WGSL die Schritte umordnen darf, und die Intervalle werden über Schleifen so breit, dass sie nichts mehr prüfen.

**Folgen.** Unter A: N1, N2 (die Annahme AN-03), P2 (Format an jedem Raster), P3 (Referenz von `sample`), P12 (Warnungen). Wie die Engine ihre Werte von der GPU gegen das Modell misst, kommt mit dem Schritt der Engine, der die GPU bringt, nicht in dieses Paket. Ruft ein Körper auf der GPU eine Funktion der Bibliothek, hält das Modell, bis NR-77 beantwortet ist, wie auf der CPU am Kasten `library`. Unter B: kein N1 und N2, die Kästen bleiben, P2, P3 und F3 betreffen nur noch die Engine, und für die Engine bräuchte es eine neue Entscheidung neben ADR-0054. Unter C: ein Intervall für jeden Operator der Bibliothek und für jedes Format, bevor das Modell rechnet.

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

**Empfehlung.** A: Ein Aggregat über einem Raster nimmt die Texel Zeile für Zeile: in einer Zeile nach steigendem `x`, die Zeilen nach steigendem `y`, in einem Volumen die Schichten nach steigendem `z`. Über diese Folge rechnet es wie über eine Liste, mit dem Baum von COLL-52. Das ist die Bedeutung auf CPU und GPU; die GPU weicht davon wie bei jeder Rechnung nur so weit ab, wie AN-03 es zulässt (F1).

**Warum es offen ist.** E2: „Parallel sind nur benannte Aggregate mit fester Baum-Reihenfolge“. Für Listen und Pools auf der CPU ist der Baum entschieden (COLL-52: „`sum` und `mean` addieren Nachbarn paarweise, Stufe für Stufe, und ein übriges letztes Element geht unverändert eine Stufe höher.“). Ein Raster ist aber keine Folge, sondern ein Wert in zwei oder drei Dimensionen (E9: „Eine Textur ist ein Wert auf einem Raster, keine Sammlung.“); welche Texel „Nachbarn“ sind, sagt kein Text. Die Reihenfolge ändert die Bits, und ZS-10 verlangt auf der CPU dasselbe Bit.

**Antworten.**

- **A** (Empfehlung) Zeile für Zeile, dann der Baum von COLL-52, auf CPU und GPU dieselbe Bedeutung.
- **B** Auf der GPU ist der Baum frei: Die Engine wählt ihn, und was er ändert, zählt zur Ungenauigkeit der GPU. Nur die Referenz rechnet Zeile für Zeile.
- **C** Ein Baum in zwei Dimensionen, wie bei einer Mip-Kette: Je 2 × 2 Texel werden ein Texel der nächsten Stufe (`(a + b) + (c + d)`, erst die obere Zeile). Am Rand werden die übrigen Texel ebenso zusammengefasst: eine übrige Spalte paarweise von oben nach unten, eine übrige Zeile paarweise von links nach rechts; ein einzelner Texel in der Ecke geht unverändert höher.

**Beispiel.** Ein Raster 3 × 2, `[100000000.0 1.0 -100000000.0 | 1.0 1.0 1.0]`, etwa bei 3 × 2 aus `(generate (rel 1.0) (fn [p] (if (= p.px.y 1) 1.0 (if (= p.px.x 0) 100000000.0 (if (= p.px.x 2) -100000000.0 1.0)))))`, und darüber `sum`.

| Antwort | Folge der Summanden | Ergebnis |
| --- | --- | --- |
| A | 100000000.0, 1.0, -100000000.0, 1.0, 1.0, 1.0 | 2.0 |
| B | in der Referenz wie A; auf der GPU je nach Baum der Engine, Spalte für Spalte etwa 100000000.0, 1.0, 1.0, 1.0, -100000000.0, 1.0 | Referenz 2.0, GPU 2.0 oder 0.0 |
| C | Stufe 1: (100000000.0 + 1.0) + (1.0 + 1.0) ergibt 100000000.0, die übrige Spalte -100000000.0 + 1.0 ergibt -100000000.0; Stufe 2: die beiden | 0.0 |

Die beiden Folgen aus A und B hat das Modell auf `main` gerechnet: `(sum [100000000.0 1.0 -100000000.0 1.0 1.0 1.0])` ergibt 2.0, `(sum [100000000.0 1.0 1.0 1.0 -100000000.0 1.0])` ergibt 0.0. Ein Float in binary32 hat bei 10⁸ einen Abstand von 8 zur nächsten Zahl; 100000000.0 + 1.0 ist deshalb wieder 100000000.0, und das zeigt, warum die Reihenfolge zählt.

**Gründe.** Mit A gilt für Listen und Raster derselbe Baum, und die Engine braucht eine Reduktion, nicht zwei. Er lässt sich auf der GPU in Blöcken rechnen: Jeder Block aus 2^k benachbarten Elementen in Zeilenfolge ist ein Teilbaum; das ist am 13.12. für 3000 Längen und jede Blockgröße von 2 bis 256 ohne einen abweichenden Bit nachgerechnet (Claude Doc „Was die Engine schon jetzt tragen sollte“, Punkt 3). Auf der CPU gibt dann jeder Rechner dasselbe Bit, und die Referenz zeigt den Wert, den die GPU treffen soll. Die Engine schreibt die Reduktion in dieser Reihenfolge; dass ein Compiler für die GPU Schritte noch umordnen darf, deckt AN-03 wie bei jeder anderen Rechnung.

**Gegenposition.** B lässt der Engine die schnellste Reduktion der jeweiligen GPU (Untergruppen von 32 oder 64, Atomics). C passt zu Kacheln im Speicher und zu Mip-Ketten. A legt eine Reihenfolge fest, die die Engine sonst frei wählen könnte; das ist Absicht, weil an ihr die Bits hängen, und es legt keinen Speicher fest: Die Engine darf Texel in Kacheln halten und trotzdem in Zeilenfolge reduzieren.

**Folgen.** N5 (Reihenfolge über Rastern), Z5 (Platzordnung über GPU-Pools). Unter B bleibt die Reihenfolge eine Sache der Engine und ZS-10 braucht auf der GPU die Ausnahme der Reihenfolge; unter C ein eigener Baum für Raster neben COLL-52, und N5 bekommt den Wortlaut von C.

### F4 Was „oberste Ebene“ in den Regeln über die GPU heißt

**Empfehlung.** A: Wo eine Regel über Raster und GPU „oberste Ebene“ sagt, ist jede Stelle außerhalb eines GPU-Körpers gemeint, also die CPU (W7 Regel 1: „Alles andere liegt auf der CPU.“). Ein `readback` oder ein `draw` darf deshalb auch im Körper eines `defop`, in einem Zweig, in einem `every-when` und im Körper eines `for-each` über eine Sammlung der CPU stehen; in einem `fn` verbietet ein `readback` schon die Reinheit, weil es Zustand ist (PURE-03, `E-REIN-01`). Wo andere Regeln das Wort benutzen, behalten sie ihren Sinn: ADR-0024 für den `defop`, TICK-01 für die Ausdrücke, die `main` bilden, kern 1.4 für eine Deklaration.

**Warum es offen ist.** Die Stellen über die GPU benutzen das Wort, ohne es zu erklären: kern 6.3 Nr. 2 („im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes“, „Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler“), Nr. 3 („auf oberster Ebene ein CPU-Wert, im Körper eines `for-each` über einen GPU-Pool der Wert des Elements“; „Ein `if` auf oberster Ebene spart den Pass“), Nr. 4 („`(readback g start)` steht nur auf oberster Ebene“), E8 („Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`).“), E12 („Nur auf oberster Ebene.“ beim Mischen von `draw`) und kern 9.2 (`E-GPU-02`). Festgelegt ist das Wort nur in ADR-0024, für den `defop`: „Auf oberster Ebene steht eine Form, die in keiner anderen Form steht, wie die Formen, die der Leser für ein Programm liefert.“ So lesen es die Stellen über die GPU nicht: `32-scopes` schreibt `dunkel (< (readback mittel 0.5) 0.05)` in einem `let`, `02-partikel` `(readback n)` im Argument eines `format`, und nach ADR-0024 stünde keines von beiden auf oberster Ebene. In noch einem Sinn benutzen das Wort kern 7 Nr. 3 („Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main`“, TICK-01), kern 1.4 und W6 (eine Deklaration ist „ein Ausdruck auf oberster Ebene“), kern 4.4 Nr. 4 (`(entered?)`), kern 7 Nr. 11 und W5 Regel 5 (Logik „auf oberster Ebene einer Island“, einem Zweig gegenübergestellt) und E14 („Auf oberster Ebene fallen in den übrigen Ticks die Passes weg“). Enger liest es vielleicht NE Schritt 3 (Abschnitt 7, „Grenzen“): „Ausleiten lässt sich nur, was auf oberster Ebene ein Wert ist. Wer einen Zwischenwert im Körper eines `for-each` oder eines Pixel-Delegates in der Show sehen will, muss das Programm dafür umschreiben.“ Unter A meint der Satz den Körper eines `for-each` über einen GPU-Pool, einen GPU-Körper wie den Pixel-Delegate daneben; für einen Wert der CPU ist `readback` ohnehin nicht der Weg (dort P19: „Für einen Wert der CPU, den sonst nichts braucht, fehlt das Gegenstück“). Der Satz lässt sich aber auch für jeden `for-each` lesen. Sicher enger liest es die Probe: Bei ihr ist im Körper jedes `fn` und jedes `for-each` nicht mehr oberste Ebene (`fuga_check.py`, `top=False`).

**Antworten.**

- **A** (Empfehlung) In den Regeln über die GPU heißt oberste Ebene die CPU: jede Stelle außerhalb eines GPU-Körpers. Die übrigen Stellen behalten ihren Sinn.
- **B** In den Regeln über die GPU heißt oberste Ebene, was einmal je Tick seines Kontexts läuft: außerhalb jedes GPU-Körpers, jedes `fn` und jedes `for-each`-Körpers, wie in der Probe.
- **C** Überall gilt der Sinn von ADR-0024: eine Form, die in keiner anderen Form steht.

**Beispiele.** `a` ist eine Textur.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(let [h (readback (mean a :else 0.0) 0.0)] h)` | erlaubt | erlaubt | `E-GPU-13`: das `readback` steht in einem `let` |
| `(defop pegel [(bild (Texture Float))] -> Float (readback (mean bild :else 0.0) 0.0))` | erlaubt | erlaubt (der Körper eines `defop` zählt in der Probe als oberste Ebene) | `E-GPU-13` |
| `(for-each [k kameras] (readback (mean (texture k) :else 0.0) 0.0))`, `kameras` eine Liste | erlaubt: ein `readback` je Element, mit Zustand je Element wie jeder Zustand im Körper | `E-GPU-13` | `E-GPU-13` |
| Fehlerkorpus W03: `(for-each [s (port world strokes)] (\|> (draw-stroke s) (blur 2.0)))` | erlaubt, mit der Warnung `W-KOSTEN-01`, wie W03 es erwartet | ein Fehler, sobald `draw-stroke` über `draw` zeichnet; widerspricht W03 | wie B |
| `(iterate a 4 (fn [t i] (blur t 1.0)))` in einem `every-when`-Körper | eine Folge von vier Passes, die nur läuft, wenn der Körper läuft | ebenso | weder im Delegate noch auf oberster Ebene: nicht bestimmt, eine neue Frage |
| `(let [a 1] (defop f [(x Int)] -> Int x) (f a))` | `E-FORM-04` nach ADR-0024, wie heute auf `main`; N6 gilt dafür nicht | ebenso | ebenso |

**Gründe.** Die Stellen über die GPU stellen „oberste Ebene“ jedes Mal einem GPU-Körper gegenüber: dem Delegate (Schleife im Shader), dem Körper eines `for-each` über einen GPU-Pool (der Wert des Elements), und E8 sagt es ausdrücklich: „Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`).“ E12 kennt „Ebenen“ als Orte: „Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel“; die oberste davon ist die CPU. Unter B bleibt eine Lücke: Ein `iterate` über Raster im Körper eines `for-each` über eine Liste ist dann weder im Delegate noch auf oberster Ebene, und die Bedingung eines `if` dort weder ein CPU-Wert noch der Wert eines Elements. Der Fehlerkorpus erlaubt mit W03 eine Textur je Element im `for-each` über eine Liste, mit Warnung; unter B wäre das ein Fehler. C nähme den einzigen festgelegten Sinn, aber dann wären die `readback` in `32-scopes` und `02-partikel` Fehler, und für ein `iterate` über Raster in einem `let` sagte kein Satz, was es wird.

**Gegenposition.** B hält teure Dinge aus Schleifen heraus: Ein `readback` je Element einer langen Liste kostet je Element einen Weg zurück, und der Satz aus NE Schritt 3 liest sich auch so. Dafür gibt es unter A die Warnung `W-KOSTEN-01` und `explain`. A gibt demselben Wort einen eigenen Sinn in den Regeln über die GPU, neben dem für Definitionen und `main`; das kostet beim Lesen, und N6 muss sagen, wo es gilt.

**Folgen.** N6 und die wortgleichen Sätze aus kern 6.3, E8 und E10, die das Wort benutzen (Z1); die aus E12 hängen an F6. Unter B: eine Regel, die `readback` und `draw` in `fn` und `for-each` verbietet, W03 wird ein Fehler, und ein `iterate` über Raster im Körper eines `for-each` über eine Liste braucht eine Frage. Unter C: `readback` nur als Form, die in keiner anderen steht; die Programme des Korpus werden umgeschrieben, und ein `iterate` über Raster, das nicht ganz oben steht, braucht eine Frage.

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

**Folgen.** N9 (die Mitte des Texels), N7 (der Raum) und N35 (die erste Zeile liegt oben). Der Raum gilt für `draw` auch dann, wenn `draw` erst mit einem späteren Paket kommt (F6 A). Unter A werden `02-partikel` und andere Programme mit Mitte nachgezogen. Unter B oder C bekommt `draw` einen eigenen Raum, und P1 sagt, wie `p.uv` dorthin kommt.

### F6 Ob `draw` zu diesem Paket gehört

**Empfehlung.** A: `draw` und mit ihm kern 6.4 Nr. 1 und 2 und die Punkte von E12 zu Geometrie, `draw`, Treffertest und Prüfung kommen in ein späteres Paket, zusammen mit den geparkten Kurven. In diesem Paket bleibt, was GPU-Körper und Orte betrifft: die GPU-Slots von `draw` in der Liste der GPU-Körper (W7 Regel 1), die Zeilen von 9.2 zu Geometrie (`E-GPU-03`), der Koordinatenraum (F5), „`Color` ist linear und vormultipliziert“ (kern 6.4 Nr. 3), weil Raster vom Typ `Color` daran hängen, und „Textur pro Element bleibt erlaubt, mit Warnung W03“. Beispiele mit `draw` halten dann wie heute an `draw`, einem Teil außerhalb des Pakets (Kasten `library`).

**Warum es offen ist.** ADR-0043 Satz 6: „Der Pull Request bringt die Entscheidung, die Regeln des Pakets mit ihren Beispielen und den Code, mit dem das Modell sie rechnet; was dafür einen Teil der Sprache außerhalb des Pakets braucht, den das Modell noch nicht enthält, steht als Kasten, und die Beispiele dazu nennen ihn.“ Nach kern 6.4 gehört `draw` zu diesem Paket. Für `draw` hat E12 aber eine andere Referenz entschieden als für den Rest: „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ Rechnete das Modell die Pixel von `draw`, wäre es eine zweite Referenz neben lavapipe; rechnet es sie nicht, bliebe ein Teil des Pakets an einem Kasten, gegen Satz 6. Dazu kommt: Wie `draw` Kurven und Striche zeichnet, hängt an Geometrie, und Kurven sind geparkt (Johannes, 13.12.2026); E12 nennt selbst „Offen: S10, Zeichen-Operator verlangt "Record mit Feld `curve`"“.

**Antworten.**

- **A** (Empfehlung) Später, mit den Kurven: `draw` geht mit kern 6.4 Nr. 1 und 2 und seinen Punkten aus E12 in ein eigenes Paket; hier bleiben die GPU-Slots als Ort, die Zeilen von 9.2 zu Geometrie, F5, der Satz über `Color` und W03.
- **B** Hier, ohne Pixel: Die Regeln über `draw` kommen in dieses Paket, und das Modell prüft, was wo stehen darf (Slots rein und GPU-fähig, `:into`, „Nur auf oberster Ebene“), rechnet aber keine Pixel; das Bild prüft lavapipe. Das ist eine Ausnahme von ADR-0043 Satz 6, die die Entscheidung nennt.
- **C** Hier, mit Pixeln: Das Modell rechnet auch `draw`, Pixel für Pixel nach den Formeln des Mischens (Z10), als Referenz neben lavapipe. Das geht gegen E12, das für `draw` lavapipe zur Referenz macht.

**Beispiele.** `ziel` ist eine Textur 2 × 1 vom Typ `Color`, links halb durchsichtiges Rot (0.5, 0.0, 0.0, 0.5), rechts durchsichtig (0.0, 0.0, 0.0, 0.0); `quad` ist ein Mesh, das genau den linken Texel deckt.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(draw quad :into ziel :fragment (fn [f i] (rgba 0.0 1.0 0.0 0.25)) :blend :over)` | nicht bestimmt: `draw` liegt dann außerhalb des Pakets, und das Modell hält wie heute an `draw` (Kasten `library`) | erlaubt, ohne Wert: Das Modell hält an einem Kasten für die Pixel, das Bild prüft lavapipe | links (0.375, 0.25, 0.0, 0.625), rechts unverändert (Z10) |
| ein `prev` auf einen eigenen Namen im Slot `:fragment` dieses `draw` | nicht bestimmt: Das Modell hält an `draw`, bevor es den Slot liest | `E-REIN-01`: Die Slots sind rein wie Delegates (kern 9.1), und ihr Code ist der des `fn` | `E-REIN-01` |
| `(generate (rel 1.0) (fn [p] (length-of linie)))` mit `linie` einer Kurve | `E-GPU-03` (die Zeile von 9.2 bleibt hier) | `E-GPU-03` | `E-GPU-03` |

`(rgba 0.0 1.0 0.0 0.25)` multipliziert selbst (E12) und ist (0.0, 0.25, 0.0, 0.25).

**Gründe.** Satz 6 verlangt ein Paket ohne Kasten in seinem eigenen Teil; mit A bleibt das wahr, weil `draw` dann außerhalb liegt, und E12 behält seine Prüfung. Was `draw` an Neuem braucht (Geometrie, Kurven, Mischen, Reihenfolge, Tiefe, Kamera), hängt an Teilen, die geparkt oder noch nicht da sind; ein Paket mit den Kurven kann es zusammen entscheiden. Was die GPU-Körper und die Orte betrifft, trägt dieses Paket schon jetzt, damit `generate`, Lifting und Pools vollständig sind.

**Gegenposition.** B hält kern 6 beisammen: Alles über die GPU steht an einer Stelle, und die Regeln über Slots und Mischen stehen fest, bevor jemand eine Engine dafür schreibt. C gibt auch `draw` eine Referenz im Modell; Golden Images mit Toleranz sagen weniger genau, was herauskommen muss. Unter A bleiben Beispiele mit `draw` (etwa in `02-partikel`, `07-szenen` und `15-strich-leben`) bis zum späteren Paket ohne Wert.

**Folgen.** Unter A: kern 6.4 Nr. 1 und 2, die Punkte von E12 zu Geometrie, `draw`, Treffertest und Prüfung, Z10 und die Codes in den Slots von `draw` gehen in das spätere Paket. Unter B werden die Sätze von E12 zu Geometrie, `draw`, Slots, `:into`, Mischen und Prüfung hier wortgleich Regeln, je Satz eine, Z10 kommt dazu, und die Entscheidung nennt die Ausnahme von Satz 6; ihre Beispiele stehen in einem Nachtrag, bevor gebaut wird. Unter C wie B, und das Modell rechnet die Pixel.

## Kleine Fragen

| Nr. | Frage | Empfehlung, kurz | Karte |
| --- | --- | --- | --- |
| P1 | Was `p` trägt | `.px` und `.size` ganzzahlig, `.px` ab 0; `.uv` und `.uvw` sind die Mitte des Texels | nein |
| P2 | Format auch an einem Zwischenwert | ja, an jedem Raster; die Referenz rundet zur nächsten, bei Gleichstand zur geraden Zahl | nein |
| P3 | Referenz von `sample` mit Filter | bilinear zwischen den vier nächsten Texelmitten, Gewichte in binary32 | nein |
| P4 | Woher eine Island ihre Bezugsgröße nimmt | `:size`, sonst der erste Ausgang, an den sie mit `output` ein Raster schreibt, sonst `E-GROESSE-02` | 7 |
| P5 | Ein Kreis, der nur durch `readback` läuft (Probe NR2) | Vorwärtsverweise auch in `readback` | 8 |
| P6 | Was `readback` ohne Echtzeit liefert | `:delay k` genau k Ticks; `:latest` ohne Echtzeit den Wert des Ticks davor | 9 |
| P7 | Größen und ihre Rundung | `(rel k)` mal k, abgerundet, mindestens 1; eine feste Größe in 2D bleibt offen (NR-79) | nein |
| P8 | Wann zwei Größen beim Übersetzen verschieden sind (Probe R3) | bei anderer Dimension oder wenn zwei Größen im Text als verschieden feststehen, dann `E-GROESSE-01`; sonst prüft die Laufzeit | 10 |
| P9 | Was die Randregeln außerhalb geben | `:zero` der neutrale Wert, `:wrap` modulo, `:mirror` mit doppeltem Randtexel; ein Enum bei `:zero` bleibt offen (NR-80) | nein |
| P10 | Wie eine Liste in einen GPU-Körper kommt (Probe NR12, NR13) | eine Liste wechselnder Länge nur über `(bounded liste n)`; eine Länge, die der Text zeigt, hält an NR-54 | nein |
| P11 | Grenzen von Schleifen im GPU-Körper | jede Schleife braucht eine Grenze, die beim Übersetzen feststeht; `range` bekommt `:max` | nein |
| P12 | Wie eine Warnung aus einem GPU-Körper ankommt | als Meldung ihres Ausdrucks; die Texel und Elemente stehen gezählt darin (NE 9 Punkt 2) | nein |
| P13 | Was `readback` von einem Volumen oder einem Pool liefert | bleibt offen (NR-78) | nein |
| P14 | Ein Wert der GPU, wo die CPU einen braucht | als Bedingung `E-LIFT-01`, als Schrittzahl, Abbruch oder Größe `E-GPU-02`; Ausweg `readback` | nein |
| P15 | Der Startwert eines `readback` | wie der Startwert eines `prev`: rein, Lesen erlaubt, sonst `E-REIN-05`; gerechnet im ersten Tick | nein |

### P1 Was `p` trägt

**Empfehlung.** `p.px` ist die Lage des Texels, ganzzahlig und ab 0 gezählt: `IVec2` in einer Textur, `IVec3` in einem Volumen, wie `17-rauch` es für ein Volumen vermerkt („v.px ist IVec3, v.uvw ist Vec3“). `p.size` ist die Größe des Rasters im selben Typ. `p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, in `Float`.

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

### P4 Woher eine Island ihre Bezugsgröße nimmt (Karte 7)

**Empfehlung.** A: Steht `:size` im Kopf der Island, ist es ihre Bezugsgröße; sonst die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt. Hat sie keinen, ist ein `(rel k)` in ihr `E-GROESSE-02`. Damit gehört `:size` zu den Wörtern im Kopf einer Island.

**Warum es offen ist.** E9 Regel 12: „Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`).“ Das „sonst“ kann heißen „wenn es keinen Ausgang gibt“ oder „wenn `:size` dasteht“. Und ein Port einer Island (`:out [(bild (Texture Color))]`) hat keine Größe; die hat erst das Gerät, auf das `output` schreibt. Für einen `Test` ist es entschieden: „`:size` die Bezugsgröße“ (NF Schritt 2 Nr. 12). Im Paket Islands (PR 165, noch nicht gemergt) zählt ISLAND-12 die Wörter im Kopf einer Island auf; der Thread des Pakets nimmt `:size` dort vor dem Siegel auf, mit E9 Regel 12 als Quelle, und lässt diesem Paket, was `:size` bewirkt (Nachricht an diesen Thread vom 13.12.2026, 21:08 UTC). Alle drei Antworten lesen „Jede Island hat eine Bezugsgröße“ als Pflicht: Wo keine feststeht, ist ein `(rel k)` ein Fehler (`E-GROESSE-02`). Läse man es als Zusage, bräuchte eine Island ohne Ausgang und ohne `:size` eine Vorgabe, etwa die Bezugsgröße von `main`; das schlägt keine Antwort vor, weil kein Text eine solche Vorgabe nennt.

**Antworten.**

- **A** (Empfehlung) `:size` geht vor; sonst der erste Ausgang mit `output`; sonst `E-GROESSE-02`.
- **B** Der erste Ausgang geht vor; `:size` gilt nur für eine Island ohne Ausgang, wörtlich „Standard … sonst“.
- **C** Nur `:size`: Jede Island, die `(rel k)` benutzt, schreibt ihre Bezugsgröße hin.

**Beispiele.**

| Island | A | B | C |
| --- | --- | --- | --- |
| `main` schreibt mit `(output main bild)` auf einen Bildschirm mit 1920 × 1080 | 1920 × 1080 | 1920 × 1080 | `E-GROESSE-02` |
| eine Island mit `:size` 640 × 360 (wie man das schreibt, fragt NR-79), die auf denselben Bildschirm schreibt | 640 × 360, am Ausgang mit `:fit` umgerechnet | 1920 × 1080; `:size` gilt nicht | 640 × 360 |
| eine Island ohne `:size`, die nur in einen Port `(bild (Texture Color))` sendet und `(rel 0.5)` benutzt | `E-GROESSE-02` | `E-GROESSE-02` | `E-GROESSE-02` |
| ein `Test` mit `:size [640 360]` (`projekt/tests/szenen.fuga`); ein `Test` ist eine Deklaration, und dort ist es entschieden | 640 × 360 | 640 × 360 | 640 × 360 |

**Gründe.** Wer `:size` schreibt, will diese Größe, wie im `Test`. Eine Show, die mit fester innerer Auflösung rechnet und am Ausgang umrechnet, braucht das, wenn ein Beamer getauscht wird. Unter B würde ein geschriebenes `:size` still übergangen, sobald die Island einen Ausgang hat.

**Gegenposition.** B folgt dem Wortlaut enger. C ist am deutlichsten: Dasselbe Programm hat überall dieselben Größen, unabhängig vom Ort; dafür schreibt jede Island mit Rastern eine Größe hin, auch `main`.

**Folgen.** N13 und N14. Unter A und B nennt ISLAND-12 `:size` (zugesagt vom Thread des Pakets Islands). Das Modell bekommt die Bezugsgröße von `main` aus dem Beispiel (T1).

### P5 Ein Kreis, der nur durch `readback` läuft (Karte 8)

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

### P6 Was `readback` ohne Echtzeit liefert (Karte 9)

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

**Empfehlung.** `(rel k)` ist die Bezugsgröße mal k in jeder Richtung, in binary32 gerechnet, abgerundet, mindestens 1; seine Dimension ist 2. `(vox x y z)` ist eine feste Größe in drei Dimensionen aus ganzen Zahlen; eine Seite unter 1 zählt wie 1, wie eine Schrittzahl unter null nach COLL-11 wie null zählt, und so hat jedes Raster mindestens einen Texel. `(size-of r)` ist die Größe von `r`. Eine feste Größe in zwei Dimensionen kennt kein entschiedener Text, weder in einem Ausdruck noch hinter `:size` im Kopf einer Island; die Frage NR-79 hält das fest, und das Modell hält dort.

**Warum.** E9 Regel 4 sagt für das Halbieren „rundet ab, mindestens eins“, N27.5 verlangte eine Regel für ungerade Größen, und für `(rel k)` sagt kein Text, wie gerundet wird. Dieselbe Regel für jede relative Größe macht `(rel 0.5)` gleich dem Halbieren.

**Beispiel.** Bezugsgröße 1921 × 1081: `(rel 0.5)` ist 960 × 540 (960.5 und 540.5, abgerundet). Bezugsgröße 1920 × 1080: `(rel 0.0001)` ist 1 × 1 (0.192 und 0.108 wären 0); `(rel 2.0)` bei 640 × 360 ist 1280 × 720.

### P8 Wann zwei Größen beim Übersetzen verschieden sind (Karte 10)

**Empfehlung.** A: Zwei Größen stehen beim Übersetzen als verschieden fest, wenn ihre Dimension verschieden ist (null Dimensionen ausgenommen, die passen zu allem) oder wenn beide im Text als `(rel k)` oder beide als `(vox x y z)` mit verschiedenen Zahlen stehen; dann ist es `E-GROESSE-01`. Verschiedene Zahlen sind nicht derselbe Ausdruck, auch wenn sie bei einer Bezugsgröße dieselbe Zahl Texel ergeben. „Derselbe Ausdruck“ gilt durch Namen und `size-of` hindurch. Alles andere prüft die Laufzeit; sind die Größen dann verschieden, scheitert der Ausdruck in diesem Tick (E9 Regel 5: „Fehlerstatus“), und nach NE 5.2b setzt aus, was seinen Wert braucht.

**Warum es offen ist.** E9 Regel 5: „Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind. Wo das erst zur Laufzeit feststeht, prüft die Laufzeit (Fehlerstatus).“ Der erste Satz macht die Gleichheit am Ausdruck fest; der zweite lässt die Laufzeit prüfen, „wo das erst zur Laufzeit feststeht“, und dort zählen die Texel. Daraus folgen zwei Lesarten: Was der Text als verschieden zeigt, ist ein Fehler beim Übersetzen, und nur der Rest wartet auf die Laufzeit (A); oder beim Übersetzen fällt nur auf, was bei jeder Bezugsgröße verschieden viele Texel ergibt, und sonst zählt die Laufzeit (B). kern 6.2 Nr. 4 („sonst prüft die Laufzeit“) ist kürzer, und bei Abweichung gilt der Wortlaut der Befunde. Die Probe fragt es (R3) und meldet `E-GROESSE-01`, wo alle verglichenen Größen `(rel …)` oder `(px …)` mit Zahlen im Text sind; F06 erwartet einen Fehler beim Übersetzen.

**Antworten.**

- **A** (Empfehlung) Was der Text als verschieden zeigt, ist `E-GROESSE-01`: eine andere Dimension, oder beide `(rel …)` oder beide `(vox …)` mit verschiedenen Zahlen; sonst prüft die Laufzeit.
- **B** Beim Übersetzen fällt nur auf, was bei jeder Bezugsgröße verschieden viele Texel ergibt: eine andere Dimension oder zwei `(vox …)` mit verschieden vielen Texeln. Alles andere prüft die Laufzeit an der Zahl der Texel.

**Beispiele.** Bezugsgröße 1920 × 1080; `f` ist `(fn [p] 0.5)`, `z` ein Wert der CPU.

| Programm | A | B |
| --- | --- | --- |
| F06, `(+ (fill (rel 1.0) 0.5) (fill (rel 0.5) 0.5))` | `E-GROESSE-01`, wie F06 es erwartet | zur Laufzeit verschieden, 1920 × 1080 und 960 × 540: ohne Wert in jedem Tick; widerspricht F06 |
| `(+ (generate (rel 0.0002) f) (generate (rel 0.0001) f))` | `E-GROESSE-01`, obwohl beide 1 × 1 ergeben (N20) | gleich: `[1.0]` |
| `(+ (generate (rel z) f) (generate (rel 0.0001) f))`, `z` gleich 0.0002 | zur Laufzeit gleich: `[1.0]` | zur Laufzeit gleich: `[1.0]` |
| `(+ (generate (vox 0 4 4) f) (generate (vox 1 4 4) f))` | `E-GROESSE-01`, obwohl beide 1 × 4 × 4 sind (N21) | gleich, jeder Texel 1.0 |
| `(let [a (generate (rel 1.0) f)] (+ a (generate (size-of a) f)))` | gleich, ohne Prüfung zur Laufzeit | gleich |
| eine Textur plus ein Volumen | `E-GROESSE-01` | `E-GROESSE-01` |
| `(+ (generate (rel z) f) (generate (rel 1.0) f))` | zur Laufzeit: bei `z` gleich 1.0 jeder Texel 1.0, bei 0.5 ohne Wert in diesem Tick | ebenso |

**Gründe.** E9 Regel 5 macht Gleichheit am Ausdruck fest; was der Text als verschieden zeigt, ist nach dem ersten Satz nicht gleich, und erst „wo das erst zur Laufzeit feststeht“, zählt die Laufzeit. F06 erwartet bei `(rel 1.0)` und `(rel 0.5)` einen Fehler beim Übersetzen, und die Probe meldet ihn so. Ein Fehler, der am Text hängt, ist auf jedem Gerät derselbe; unter B hinge es an der Größe des Bildschirms, ob zwei Zeilen zusammenpassen.

**Gegenposition.** Unter A ist `(rel 0.0002)` neben `(rel 0.0001)` ein Fehler, dasselbe mit `(rel z)` und `z` gleich 0.0002 aber nicht, und `(vox 0 4 4)` neben `(vox 1 4 4)` ist ein Fehler, obwohl beide gleich groß sind. B zählt nur Texel und ist darin gleichmäßig; dafür verliert F06 seinen Fehler beim Übersetzen.

**Folgen.** N22 und N23. Unter B lautet N22: „Zwei Größen stehen beim Übersetzen als verschieden fest, wenn ihre Dimensionen verschieden sind und keine null ist, oder wenn beide `(vox …)` mit verschieden vielen Texeln sind; dann ist es `E-GROESSE-01`.“, und F06 wird nachgezogen.

### P9 Was die Randregeln außerhalb geben

**Empfehlung.** Außerhalb des Rasters gibt `:clamp` den nächsten Texel am Rand; `:zero` den neutralen Wert des Texel-Typs: 0 bei Zahlen (NE 6.5, Präzisierung: „der neutrale Wert des Typs (NE1; bei Zahlen 0)“), bei `Color` durchsichtiges Schwarz (NE1 Punkt 2 nennt für ein Bild „durchsichtiges Bild“), 0 in jeder Komponente eines Vektors, `false` bei `Bool` und ein Record Feld für Feld sind Lesart; `:wrap` den Texel beim Index modulo der Größe; `:mirror` den gespiegelten, wobei der Randtexel zweimal vorkommt, wie `mirror-repeat` in WebGPU. Was `:zero` bei einem Enum gibt, sagt kein Text; die Frage NR-80 hält das fest.

**Beispiel.** Raster 3 × 1 `[10 20 30]` mit dem Texel-Typ `Int`, gelesen mit `texel` bei verschiedenen `x`:

| `x` | `:clamp` | `:zero` | `:wrap` | `:mirror` |
| --- | --- | --- | --- | --- |
| −2 | 10 | 0 | 20 | 20 |
| −1 | 10 | 0 | 30 | 10 |
| 3 | 30 | 0 | 10 | 30 |
| 4 | 30 | 0 | 20 | 20 |

### P10 Wie eine Liste in einen GPU-Körper kommt

**Empfehlung.** Eine Liste wechselnder Länge ist in einem GPU-Körper nur über `(bounded liste n)` lesbar, als `Seq` mit höchstens n Elementen; was darüber hinausgeht, schneidet `bounded` ab, und die Runtime warnt (COLL-12). Ohne `bounded` ist sie dort `E-GPU-04` (Probe F79), eingefangen ebenso (NF Schritt 1 Nr. 8). Als wechselnd zählt jede Liste, deren Länge der Text nicht zeigt; ihr Typ `(List T)` nennt keine Länge. Ob eine Liste, deren Länge der Text zeigt, etwa ein Literal, beim Übersetzen eine feste Länge hat, fragt NR-54 im Paket Sammlungen; dort hält das Modell. Eine Grenze im Typ, wie `(List Emitter :max 8)` in `17-rauch` oder `(Seq T :max n)` aus N26.2, gehört zu den Typen (K20) und nicht in dieses Paket.

**Warum.** Die Zeile von 9.2 nennt „Listen wechselnder Länge im GPU-Körper“. E11 hat `bounded` als Quelle einer `Seq` entschieden. Die Grenze im Typ stand im Befund V4, der in E11 aufging; die Probe liest es so (NR13), und NR12 fragt, ob es die Grenze im Typ noch gibt. Das Wort „Fehlerstatus“ bei `bounded` heißt seit NE1 eine Warnung („Warnung bei … E11 (voller Pool, `bounded`)“), und so sagt es COLL-12.

**Beispiel.** `quellen` ist eine Liste von drei Records mit `kraft` 0.5, 0.25 und 1.0, aus einer Zelle, deren Länge der Text nicht zeigt. `(generate (rel 1.0) (fn [p] (fold 0.0 (bounded quellen 8) (fn [a q] (+ a q.kraft)))))` gibt jedem Texel 1.75. Ohne `bounded`: `E-GPU-04`. Hat `quellen` zehn Elemente, zählen die ersten acht, und die Runtime warnt. `(let [xs [1.0 2.0]] (generate (rel 1.0) (fn [p] (fold 0.0 xs (fn [a x] (+ a x))))))`: Das Modell hält an NR-54.

### P11 Grenzen von Schleifen im GPU-Körper

**Empfehlung.** In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht. `iterate` und `iterate-until` brauchen eine Zahl im Text als Schrittzahl oder `:max` (E10). `fold`, `for-each`, `filter` und Aggregate über einer `Seq` brauchen eine Quelle mit Grenze: `(range n)` mit einer Zahl im Text oder mit `:max`, wie `(range n :max 4096)` in `02-partikel`, `(bounded xs n)` mit einer Zahl im Text, `neighbours` mit `:max`. Fehlt die Grenze, ist es `E-SCHLEIFE-02`. „Zahl im Text“ heißt Literal; ein Name ist keins, auch wenn er an eines gebunden ist. `range` bekommt dafür `:max`: Ist n größer, liefert es `:max` Elemente, und die Runtime warnt, wie bei `iterate`. Auf der CPU bleibt `:max` freiwillig (COLL-44). Ein `defop`, den CPU und GPU aufrufen, braucht die Grenze nur, wo er in einem GPU-Körper läuft; der Fehler steht dort am Aufruf, weil „GPU-fähig“ je Ausprägung gilt (kern 9.4).

**Warum.** NE 6.6 Punkt 7: „Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze; hängt ihre Länge an Daten, wird sie darauf begrenzt“. kern 6.3 Nr. 2 macht `:max` im Delegate und über Rastern zur Pflicht, wenn die Schrittzahl kein Literal ist, und nennt dabei `iterate`, `iterate-until` und `fold`; die Karte 17 von ADR-0052 hält das fest („Pflicht bleibt :max im Shader und über Raster“). Eine `Seq` wechselnder Länge ist im GPU-Körper auch eine Schleife (N26.2: „Sie existiert nie als Speicher, nur als Schleife“). Dass ein abgeschnittenes `range` warnt, folgt aus NE1: „ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit, und das Programm rechnet weiter“. Das Paket Sammlungen hat beides hierher gegeben.

**Beispiele.** `n` ist ein Wert der CPU, im Tick 5. `(generate (rel 1.0) (fn [p] (fold 0.0 (range n) (fn [a i] (+ a 1.0)))))`: `E-SCHLEIFE-02`. Mit `(range n :max 64)`: jeder Texel 5.0. Mit `(range 8)`: 8.0. `(let [k 8] (generate (rel 1.0) (fn [p] (iterate p.uv.x k (fn [x i] (* x 0.5))))))`: `E-SCHLEIFE-02`, weil `k` ein Name ist.

### P12 Wie eine Warnung aus einem GPU-Körper ankommt

**Empfehlung.** Eine Warnung, die in einem GPU-Körper entsteht (Überlauf nach NUM-04, Teilen durch null nach NUM-16, `iterate` und `range` über `:max`), ist eine Meldung wie auf der CPU, mit dem Ausdruck als Ursache; die Texel und Elemente, an denen sie entsteht, stehen gezählt in dieser einen Meldung und machen keine eigene. Sie kommt später an, auf dem Weg, den auch der Zähler des NaN-Schutzes nimmt (NE 6.5 Punkt 4 und 8). Das Modell zeigt Warnungen nicht, wie schon bei NUM-16.

**Warum.** NE 9 Punkt 2 (entschieden am 03.12.2026): „Eine Meldung ist ein Zustand (die Wurzel dieses Schritts). Sie hat eine Ursache, drei Zustände und Zähler.“ und „Instanzen eines Operators und Elemente eines `for-each` stehen in der Meldung ("in 3 von 16 Elementen, zuerst Schlüssel 64") und machen keine eigenen.“ Punkt 3 zählt ein „festgelegtes Ergebnis statt eines Fehlers (voller Pool, Ganzzahl-Division durch null, verpasste Frist eines `readback`)“ zu den Warnungen. Texel nennt Punkt 2 nicht; dass sie wie Elemente gezählt werden, ist der Schritt, den dieses Paket dazutut. ADR-0017 nennt den Preis von Satz 4 auf der GPU: „die Fälle werden gezählt und zurückgelesen“. Das Paket Sammlungen hat die Frage hierher gegeben.

**Beispiel.** `(generate (rel 1.0) (fn [p] (/ 7 (- p.px.x 1))))` bei 4 × 1 ergibt `[-7 0 7 3]` (`Int` teilt zur Null hin, ADR-0020; durch null ergibt 0, ADR-0021) und eine Meldung der Stufe Warnung an diesem Ausdruck, „Teilen durch null in 1 von 4 Texeln“. Läuft dasselbe in jedem Tick, bleibt es dieselbe Meldung und zählt die Ticks.

### P13 Was `readback` von einem Volumen oder einem Pool liefert

**Empfehlung.** Offen lassen, als Frage NR-78; das Modell hält dort. E10 nennt nur „0 Dimensionen → Wert, 1 → `Array`, Textur → `Image`“, für ein Volumen und einen Pool keinen Typ, und der Korpus liest keines von beiden zurück. Ereignisse aus einem Pool kommen „nur als Zahl über `readback`“ (E11); das bleibt so.

### P14 Ein Wert der GPU, wo die CPU einen braucht

**Empfehlung.** Ein Wert auf der GPU, auch ein `GpuValue` (ein Raster mit null Dimensionen), ist als Bedingung einer Form auf der CPU (`if`, `match`, `when`, `every-when`, `reset-when`) `E-LIFT-01`. Als Schrittzahl oder Abbruch einer Schleife auf der CPU ist er `E-GPU-02`, auch bei `range` und bei Schleifen über Werte der CPU; als Größe, etwa in `(rel k)`, ebenfalls `E-GPU-02`, weil Größen auf der CPU liegen (kern 6.3 Nr. 1). Der Ausweg ist jedes Mal `readback`.

**Warum.** E8: „Die Bedingung einer Form liegt auf der Ebene, auf der die Form steht. Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`).“ E9 vermerkt dasselbe aus E7 und E8 („Bedingungen auf oberster Ebene sind CPU-Werte“), und ein `GpuValue` ist ein Raster (E9 Regel 1). E10: „Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler“, und kern 9.2 gibt dafür `E-GPU-02` („Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert“). „Oberste Ebene“ heißt hier, was F4 empfiehlt: außerhalb eines GPU-Körpers.

**Beispiele.** `a` ist eine Textur. `(if (< 0.5 (mean a :else 0.0)) x y)`: `E-LIFT-01`. Fehlerkorpus F16 bindet `n (round (* 8.0 (mean a)))` und rechnet `(iterate a n (fn [t i] (blur t 1.0)))`: `E-GPU-02`, wie F16 erwartet. Mit dem Paket kommen dort zwei Codes dazu, `E-SCHLEIFE-02`, weil `n` kein Literal ist und `:max` fehlt (E10, kern 6.3 Nr. 2), und `E-SAMMLUNG-01` für `mean` ohne `:else` (Z4); die Entscheidung führt beide als erwartet (ADR-0037). Das Modell hält in F16 vorher an `noise2` und `blur` (Kasten `library`). `(generate (rel (mean a :else 0.0)) f)`: `E-GPU-02`. `(let [h (readback (mean a :else 0.0) 0.0)] (if (< 0.5 h) x y))`: erlaubt, einen Tick später.

### P15 Der Startwert eines `readback`

**Empfehlung.** Der Startwert eines `readback` gilt wie der Startwert eines `prev`: Er ist rein, Lesen ist erlaubt, und was der Startwert eines `prev` nicht darf, ist hier ebenso `E-REIN-05`. Er wird wie dort im ersten Tick seines Kontexts gerechnet und gilt, bis der erste Wert der GPU da ist, unter `:delay k` also in den ersten k Ticks (P6).

**Warum.** kern 9.1 zählt die Stellen auf, an denen Reinheit verlangt ist, und nennt dort „Startwert eines `prev`; `:init` einer Sammlung | rein; Lesen ist erlaubt (E6)“. Den Startwert eines `readback` nennt kein Text. E10 sagt von `readback`, es „zählt für die Kausalität wie `prev`“, und PURE-03 zählt es als Zustand. Das Paket Islands macht es mit `:init` am Leser ebenso (PORT-31 im Pull Request 165: „gilt wie der Startwert eines `prev`: rein, Lesen erlaubt“, mit `E-REIN-05` als Lesart). Die Empfehlung ist eine Lesart. Dagegen stünde, den Startwert in jedem Tick neu zu rechnen, solange kein Wert da ist; dann trüge ein `readback` einen zweiten Zustand, der nur in seinen ersten Ticks läuft.

**Beispiele.** `t` zählt die Ticks, 0.0, 1.0, 2.0 und so weiter, und der Mittelwert von `a` ist 2.5. `(readback (mean a :else 0.0) t :delay 2)` ergibt 0.0, 0.0, 2.5, 2.5; wer den Startwert in jedem Tick neu rechnet, bekäme 0.0, 1.0, 2.5, 2.5. `(readback (mean a :else 0.0) (let [n (+ (prev n 0.0) 1.0)] n))`: `E-REIN-05` am `prev`.

## Eine Frage an die Werkzeuge

### T1 Wie ein Beispiel seine Bezugsgröße nennt (Karte 11)

**Empfehlung.** A: Ein Block `fuga` nennt mit dem Attribut `size=BxH` die Größe des Geräts, an das `main` schreibt, etwa `size=4x2`; für das Modell ist das der erste Ausgang von `main` aus P4. Ohne das Attribut hat `main` im Beispiel keine Bezugsgröße, und ein `(rel k)` darin ist `E-GROESSE-02` (P4, N14). Ein Beispiel ohne `(rel k)` braucht das Attribut nicht, und eine Island mit `:size` nimmt ihr `:size`. Das Attribut ist eine Änderung an den Werkzeugen und kommt mit einer eigenen Entscheidung, ADR-0062 (Bereich `tooling`), im Pull Request dieses Pakets, so wie ADR-0057 im Pull Request 168 die Angabe `effects=` brachte.

**Warum es offen ist.** Das Modell weiß nicht, an welches Gerät `main` schreibt; die Ausgänge hält es am Kasten `outputs`. Ohne eine Bezugsgröße rechnet es kein Beispiel mit `(rel k)`, und fast jedes Beispiel dieses Dokuments hat eines. ADR-0043 Satz 6 verlangt den Code, mit dem das Modell die Regeln rechnet, und ADR-0054 Satz 2 misst die Engine an dem, was das Modell einem Programm gibt; dafür muss die Bezugsgröße zum Beispiel gehören. Eine neue Prüfung kommt nach `AGENTS.md` Regel 18 mit einem Fehler in `model/selftest.py`, den sie melden muss.

**Antworten.**
- **A** (Empfehlung) Ein Attribut am Block nennt die Größe des Geräts von `main`; ohne Attribut ist `(rel k)` in `main` `E-GROESSE-02`.
- **B** Alle Beispiele rechnen bei derselben festen Größe, etwa 4 × 2, die nur in den Werkzeugen steht; kein Attribut.

**Beispiele.** `f` ist `(fn [p] p.uv.x)`.

| Beispiel | A | B (4 × 2) |
| --- | --- | --- |
| `(generate (rel 1.0) f)` im Block mit `size=2x1` | `[0.25 0.75]` | gibt es nicht; ohne Attribut wie in der nächsten Zeile |
| `(generate (rel 1.0) f)` ohne Attribut | `E-GROESSE-02` | `[0.125 0.375 0.625 0.875 \| 0.125 0.375 0.625 0.875]` |
| `(rel 0.5)` bei 1921 × 1081 aus P7, im Block mit `size=1921x1081` | 960 × 540 | lässt sich nicht als gerechnetes Beispiel schreiben; bei 4 × 2 ist `(rel 0.5)` 2 × 1 |
| `(generate (vox 2 1 1) (fn [p] p.uvw.x))` | ohne Attribut `[0.25 0.75]` entlang `x` | ebenso |

**Gründe.** Ein Beispiel nennt, was das Modell nicht wissen kann, an seinem Block, wie `effects=` die Wirkungen eines Ticks nennt (ADR-0057). Unter A rechnet jedes Beispiel bei der Größe, für die es geschrieben ist, die Grenzfälle von P7 und P8 eingeschlossen, und die Engine bekommt dieselbe Angabe. Ein Beispiel, das die Größe vergisst, fällt mit `E-GROESSE-02` auf, statt still bei einer Größe zu rechnen, die niemand gewählt hat.

**Gegenposition.** B braucht kein neues Attribut und keine neue Prüfung, und die meisten Beispiele kommen mit 4 × 2 aus. Dafür lassen sich Beispiele zu anderen Größen nur noch als Text schreiben, nicht rechnen, und jedes Beispiel hinge an einer Zahl, die nicht neben ihm steht.

**Folgen.** Unter A: ADR-0062 und das Attribut in `docs/conventions.md` und `model/spec.py`, mit einem Fehler in `model/selftest.py`; die Beispiele des Pakets bekommen `size=`. Unter B: dieselbe Entscheidung mit der festen Größe, ohne Attribut. Gebaut wird erst nach dieser Karte.

## Folgerungen zum Bestätigen

Diese Sätze folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde; wo es eine Lesart ist, steht es dabei. Sie werden Regeln mit Beispielen; die Beispiele stehen unter den Tabellen. Keine bekommt eine eigene Karte; du entscheidest sie mit dem Merge. Lesarten sind Z2, Z10, Z12 und in Z11 der Teil mit zwei Befunden; siehst du bei einer einen Zweifel, bekommt sie eine Karte.

| Nr | Satz | Grund |
| --- | --- | --- |
| Z1 | Die Sätze aus entschiedenem Text, die dieses Paket betreffen, werden wortgleich Regeln, je Satz eine, mit Beispielen: einzeln unter „Die wortgleichen Sätze (Z1)“, die 16 Zeilen von 9.2 unter „Die Zeilen von 9.2“. Wo kern anders lautet als `befunde.md`, gilt der Wortlaut dort. Was schon eine Regel ist, kommt nicht doppelt: COLL-15, COLL-16, COLL-38, COLL-46, COLL-48, COLL-52, ENTER-05 und PURE-03 bleiben, wie sie sind. | kern, Vorrede: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“ AGENTS.md Regeln 8 bis 10; wie Z15 bei Sammlungen |
| Z2 | Ein Texel-Operator, der Raster bekommt, bedeutet `generate` über ihre gemeinsame Größe, mit dem Operator auf den Texeln an derselben Stelle; ein Wert der CPU und ein Raster mit null Dimensionen gelten dabei für jeden Texel. | E9 Regel 7 („definiert über `texel`“) und Regel 13, kern 6.1 Nr. 3 (Uniform); die Form des Satzes ist Lesart |
| Z3 | `(select c a b)` ist je Texel der Texel von `a`, wo `c` wahr ist, sonst der von `b`; beide Seiten werden gerechnet. | E9 Regel 8, E10 („`select` rechnet beide Seiten“); die Folge der Argumente steht so in F09 („Nimm (select maske a b)“), F11 und `19-fehler` |
| Z4 | `mean`, `min-of` und `max-of` brauchen auch über einem Raster `:else` (`E-SAMMLUNG-01`). | COLL-48 und COLL-49 (entschieden, ohne Ausnahme für Raster), E9 Regel 16; das `:else` gilt dort nie, weil ein Raster mindestens einen Texel hat (P7). `32-scopes` (Zeile 16), `projekt/tests/szenen.fuga` (Zeile 18) und F16 (Zeile 8) schreiben `mean` ohne `:else`; die Entscheidung führt dort `E-SAMMLUNG-01` als erwartet (ADR-0037). Probe R2 |
| Z5 | Ein Aggregat über einen GPU-Pool nimmt die belegten Plätze in Platzordnung und rechnet über sie wie über eine Liste. | E11 („Reihenfolge ist Platzordnung. Gleiche Bedeutung auf CPU und GPU.“), COLL-46, COLL-52 |
| Z6 | Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld. | E9 Regel 2, 3 und 15 |
| Z7 | `readback` einer Textur gibt in `check` den Hinweis `W-HINWEIS-11` auf die Kosten, mit `:scale` als Ausweg. | E10 („Textur → `Image` (Hinweis auf Kosten, `:scale`)“); der Code ist neu. Was `:scale` rechnet, sagt kein Text; die Frage NR-81 hält es fest, und das Modell hält dort. `readback` mit einer Dimension (`Array`) kommt mit den Typen mit Größe, ein Volumen und ein Pool mit NR-78 (P13) |
| Z8 | In einer `:exact`-Island ist ein Aufruf, der GPU-Zustand, einen GPU-Pool oder `readback` erreicht, `E-EXAKT-01`; der Fehler steht am Aufruf und nennt den Weg. | kern 9.2 Zeile 7 und 9.4 („gilt 9.2 durch Operatoren hindurch“; „der Fehler steht am Aufruf und nennt den Weg“), N23.5, N23.6, ADR-0042 P2; Probe F45. Eine Rechnung auf der GPU ohne Zustand bleibt dort erlaubt, denn 9.4 nennt nur „kein GPU-Zustand, kein GPU-Pool, kein `readback`“ |
| Z9 | Zustand im Körper eines `for-each` über eine `Seq` ist in einem GPU-Körper `E-GPU-15`. | COLL-07 (entschieden: „geht nur auf der CPU“); der Code ist neu |
| Z10 | Gemischt wird je Kanal, mit `q` dem neuen Texel und `z` dem des Ziels: `:over` ergibt q + z · (1 − q.a), `:add` q + z, `:max` das Größere, `:replace` q. | E12 („Mischen `:over`, `:add`, `:max`, `:replace`“; „`Color` ist linear und vormultipliziert“); die Formeln sind Lesart, die übliche für vormultiplizierte Farben. Gilt nur, wenn `draw` in diesem Paket bleibt (Karte 6, B oder C) |
| Z11 | Zustand oder eine Wirkung im Delegate von `generate` ist `E-LIFT-02`, und weil der Delegate ein `fn` ist, kommt dessen Code dazu, `E-REIN-01` oder `E-REIN-02`. | kern 9.1 (Zeile „Delegate von `generate`; Texel-Operatoren beim Lifting“: `E-LIFT-02`), PURE-35 (ein Code je Stelle), ADR-0042 P1. Dass ein Körper, der zwei Stellen zugleich ist, beide Befunde bekommt, ist Lesart und hängt an PURE-56 (Pull Request 166, `interpretation`). Für Texel-Operatoren gilt die Zeile `E-LIFT-02` von 9.2; die Slots von `draw` gehen mit Karte 6 |
| Z12 | Ändert sich die Größe eines Rasters in einer Zelle, liest jeder Texel der neuen Größe den alten Wert an seiner Lage `p.uv`: bei `Color` und den übrigen Zahlen mit `sample` und dem Filter aus N12, bei `Int`, `Bool` und Enums mit `:filter :nearest`, jeweils mit `:edge :clamp`. | E9 Regel 11 und E17 Regel 10 (Z1.33, Z1.34: „`Color` und Daten linear, `Int` und `Bool` nächster Nachbar“). Lesart ist, dass „linear“ `sample` mit dem Filter aus N12 heißt, dass ein Enum wie `Int` geht und dass `:clamp` gilt. Was `:resize` annehmen kann, sagt kein Text: NR-82 |
| Z13 | Wie ein Raster im Speicher liegt (Kanäle, Texturen, Kacheln, Puffer), ändert keinen Wert; `explain` zeigt es. | E9 Regel 2, E10 und kern 6.5 („Die Zahlen gehören nicht zur Bedeutung des Programms“); Vorgabe aus dem Nachdenken über die Daten der Engine |
| Z14 | Eine Sammlung der CPU, die an einen GPU-Pool angehängt wird, geht als Upload auf die GPU und füllt dort die niedrigsten freien Plätze wie auf der CPU; was nicht mehr passt, verfällt mit einer Warnung. | W7 Regel 5 (Upload), COLL-22 bis COLL-24, E11 („Gleiche Bedeutung auf CPU und GPU.“; „voll: neue verfallen (Zahl verspätet im Fehlerstatus)“), NE1 (das ist eine Warnung); so hängt `02-partikel` `(range … :max 4096)` an. Eine Zahl neuer Elemente, die auf der GPU feststeht, kommt später (E11: „neue Elemente mit GPU-bestimmter Zahl später“) |

### Die wortgleichen Sätze (Z1)

Jede Zeile wird eine Regel mit dem Satz als Wortlaut. Wo ein Beispiel schon an anderer Stelle des Dokuments steht, verweist die Zeile darauf. `a` ist in dieser Tabelle das Raster `[1.0 2.0 | 3.0 4.0]` bei 2 × 2, erste Zeile zuerst, und `ps` ein Pool von `Float`.

| Nr | Satz | Quelle | Beispiel und Ergebnis |
| --- | --- | --- | --- |
| Z1.1 | Den Ort eines Werts bestimmt sein Typ, den Ort einer Rechnung die Stelle, an der sie steht. | W7 Regel 1 | `n` ist ein Wert der CPU, 5. `(fold 0.0 (range n) (fn [s i] (+ s 1.0)))` ergibt auf oberster Ebene 5.0; im Delegate von `generate` ist dieselbe Rechnung `E-SCHLEIFE-02` (P11) |
| Z1.2 | Der Compiler wählt nicht nach Kosten. | W7 Regel 1 | `k` ist `(generate (rel 0.0001) (fn [p] 1.0))`, ein Raster mit einem Texel; es liegt auf der GPU wie jedes andere, und `(if (< 0.5 (mean k :else 0.0)) 1 2)` ist `E-LIFT-01` |
| Z1.3 | GPU-Werte sind Raster (`Texture`, `Volume`, `GpuValue`) und Pools ohne `:domain :cpu`. | W7 Regel 1 | `(mean a :else 0.0)` ist ein `GpuValue`. `(fold 0.0 ps (fn [s x] (+ s x)))` ist über `(pool Float :capacity 8)` `E-GPU-09`; über `(pool Float :capacity 8 :domain :cpu)` ergibt es 0.0 |
| Z1.4 | GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`. | W7 Regel 1 | F37: `(div! 1.0 p.uv.x)` im Delegate von `generate` ist `E-GPU-05`, weil `div!` scheitern kann; im Körper eines `for-each` über einen GPU-Pool ebenso, über einen Pool mit `:domain :cpu` nicht. Das Modell hält an `div!` (Kasten `library`); `draw` fragt Karte 6 |
| Z1.5 | Alles andere liegt auf der CPU. | W7 Regel 1 | der Körper eines `for-each` über eine Liste und der Delegate eines `fold` darin: `(for-each [n [1 2]] (fold 0 (range n) (fn [s i] (+ s n))))` ergibt `[1 4]`, ohne `:max` |
| Z1.6 | Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie von selbst einen `readback` ein. | W7 Regel 2 | `(if (< 0.5 (mean a :else 0.0)) x y)` ist `E-LIFT-01`; mit `(readback (mean a :else 0.0) 0.0)` als Bedingung geht es, einen Tick später (P14) |
| Z1.7 | Stattdessen gibt es einen Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung. | W7 Regel 2 | jede Zeile von 9.2; `(fold 0.0 ps (fn [s x] (+ s x)))` über einen GPU-Pool ist `E-GPU-09` an `fold`, und die Meldung nennt ein Aggregat oder `:domain :cpu`. Das Modell prüft Code und Zeile, den Text der Meldung nicht |
| Z1.8 | Ein Pool liegt auf der GPU, außer er trägt `:domain :cpu`. | W7 Regel 3 | `(let [ps (pool Float :capacity 8)] (if (< 0 (count ps)) 1 2))` ist `E-LIFT-01`, weil `(count ps)` auf der GPU liegt; mit `:domain :cpu` ergibt es 2 |
| Z1.9 | `:domain :gpu` darf weiter dastehen. | W7 Regel 3 | `(count (pool Float :capacity 8 :domain :gpu))` ergibt 0, ein Raster mit null Dimensionen, wie ohne `:domain` |
| Z1.10 | Ein GPU-Pool in einer `:exact`-Island bleibt ein Fehler; der Ausweg ist `:domain :cpu`. | W7 Regel 3 | eine Island mit `:replicate :exact` und `(pool Float :capacity 8)` darin: `E-EXAKT-01` (Zeile 7 von 9.2); mit `:domain :cpu` erlaubt |
| Z1.11 | `:gpu` am `defop` ist eine freiwillige, geprüfte Zusage wie `:pure` (W3): Steht im Körper etwas, das auf der GPU nicht geht, erscheint der Fehler an der Definition. | W7 Regel 4 | `(defop kehr [(x Float)] -> Float :gpu (div! 1.0 x))`: `E-GPU-05` an der Definition. Ohne `:gpu` steht dort kein Fehler, aber jeder Aufruf in einem GPU-Körper ist `E-GPU-05` am Aufruf, weil „kann scheitern“ je Ausprägung gilt (kern 9.4) |
| Z1.12 | Übergänge sind immer sichtbar: zur GPU, indem ein CPU-Wert in einem GPU-Körper benutzt wird (Uniform oder Upload), zurück nur über `readback` (E10). | W7 Regel 5 | `(let [h 0.5] (generate (rel 1.0) (fn [p] (* h p.uv.x))))` bei 2 × 1 ergibt `[0.125 0.375]`, mit `h` als Uniform; zurück wie unter Z1.6 |
| Z1.13 | Optimierungen dürfen verschieben, was keinen Zustand trägt und das Ergebnis im zugesagten Rahmen nicht ändert (Uniform-Hoisting, Fusion, Verschmelzen von Passes). | W7 Regel 6 | `(let [h 0.5] (generate (rel 1.0) (fn [p] (* (+ h 1.0) p.uv.x))))` bei 2 × 1 ergibt `[0.375 1.125]`, ob `(+ h 1.0)` je Texel oder einmal auf der CPU gerechnet wird; auf der GPU gilt der Rahmen aus F1 |
| Z1.14 | Zustand wechselt nie durch eine Optimierung den Ort. | W7 Regel 6 | `(let [z (+ (prev z 0.0) 1.0)] (generate (rel 1.0) (fn [p] z)))` ergibt in jedem Texel 1.0, 2.0, 3.0; die Zelle `z` bleibt auf der CPU, auch wenn nur ein GPU-Körper sie liest. Den Ort zeigt `explain`, nicht der Wert |
| Z1.15 | Eine Textur ist ein Wert auf einem Raster, keine Sammlung. | E9, Vorsatz | `(fold 0.0 a (fn [s x] (+ s x)))` passt nicht, `a` ist keine Sammlung; das Modell hält wie bei `(for-each [x 5] x)` am Kasten `signatures`. `(sum a)` ergibt 10.0 (Z1.41) |
| Z1.16 | Es gibt kein `for-each` über Pixel. | E9, Vorsatz | `(for-each [x a] (* x 2.0))` hält am Kasten `signatures`; pro Texel rechnet Lifting, `(* a 2.0)` ergibt `[2.0 4.0 \| 6.0 8.0]` |
| Z1.17 | Ein Begriff für alle Dimensionen: Wert auf der GPU (0), Textur (2), Volumen (3); eine Dimension folgt bei Bedarf. | E9 Regel 1 | `(mean a :else 0.0)` hat null Dimensionen, `a` zwei, `(generate (vox 2 1 1) (fn [p] p.uvw.x))` drei, mit 0.25 und 0.75 entlang `x`. Ein Raster mit einer Dimension gibt es noch nicht |
| Z1.18 | Die Dimension folgt aus dem Typ der Größe (`(rel …)`, `(vox …)`). | E9 Regel 1 | `(generate (rel 1.0) f)` ist eine Textur, `(generate (vox 4 4 4) f)` ein Volumen; zusammen in einem Texel-Operator `E-GROESSE-01` (Z1.37) |
| Z1.19 | Aggregate liefern das Raster mit null Dimensionen. | E9 Regel 1 | `(+ a (mean a :else 0.0))` ergibt `[3.5 4.5 \| 5.5 6.5]` |
| Z1.20 | Records als Texel bedeuten "Record aus Rastern"; der Compiler verteilt Felder auf Kanäle und Texturen, `explain` zeigt es. | E9 Regel 2 | Beispiele unter Z6 und Z13 |
| Z1.21 | Randregel pro Lesezugriff: `:edge :clamp` (Standard), `:zero`, `:wrap`, `:mirror`. | E9 Regel 3 | Beispiele unter P9 |
| Z1.22 | Halbieren rundet ab, mindestens eins. | E9 Regel 4 | Beispiele unter P7 |
| Z1.23 | Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind. | E9 Regel 5 | Karte 10 (P8) |
| Z1.24 | Wo das erst zur Laufzeit feststeht, prüft die Laufzeit (Fehlerstatus). | E9 Regel 5; „Fehlerstatus“ heißt hier Fehler (NE1: „Fehler bei E9 Regel 5 (Größen)“) | Karte 10 (P8) |
| Z1.25 | `generate` ist die Grundform: `(generate größe (fn [p] …))`, Delegate rein, `p` mit `.px`, `.uv`/`.uvw`, `.size`. | E9 Regel 6 | `(generate (rel 1.0) (fn [p] p.uv.x))` bei 2 × 1 ergibt `[0.25 0.75]`; mehr unter P1, F5 und Z11 |
| Z1.26 | Lifting ist Kurzschreibweise, definiert über `texel`. | E9 Regel 7 | `(+ a 1.0)` und `(generate (size-of a) (fn [p] (+ (texel a p.px) 1.0)))` ergeben beide `[2.0 3.0 \| 4.0 5.0]` (Z2) |
| Z1.27 | Nur Texel-Operatoren: rein, nur Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), keine Raster-Parameter, keine Delegates. | E9 Regel 7 | `(defop halb [(x Float)] -> Float (* x 0.5))`: `(halb a)` ergibt `[0.5 1.0 \| 1.5 2.0]`. Ein Operator mit Zustand ist `E-LIFT-02` (Z11); einer mit einem Delegate als Parameter wird nicht geliftet und passt nicht zum Raster (Kasten `signatures`) |
| Z1.28 | Direkt passende Typen (Instanzen) gehen vor. | E9 Regel 7 | hat ein Interface eine Instanz für `Float` und eine für `(Texture Float)`, nimmt der Aufruf mit `a` die zweite, ohne Lifting; das Modell hält am Kasten `interfaces` |
| Z1.29 | Kein Lifting für `if` und `match`; pro Pixel wählt `select`. | E9 Regel 8 | Zeile `E-LIFT-01` von 9.2 und Z3 |
| Z1.30 | Größen müssen gleich sein; kein verstecktes Umrechnen. | E9 Regel 9 | `(+ a b)` mit `a` bei `(rel 1.0)` und `b` bei `(rel 0.5)`: `E-GROESSE-01` (Karte 10) |
| Z1.31 | Jeder Ausdruck bedeutet ein fertiges Raster; Verschmelzen ist Optimierung; "Pass" ist kein Sprachbegriff. | E9 Regel 10 | `(let [b (+ a 1.0)] (* b 2.0))` ergibt `[4.0 6.0 \| 8.0 10.0]`, ob `b` eigens gerechnet oder verschmolzen wird; kein Programm kann seine Passes zählen, nur `explain` zeigt sie |
| Z1.32 | Zustand pro Pixel ist `prev` auf dem ganzen Raster; bei Größenänderung wird umgerechnet. | E9 Regel 11 | `(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) a)] s)` ergibt im ersten Tick `[1.0 2.0 \| 3.0 4.0]`, im zweiten `[2.0 4.0 \| 6.0 8.0]`; die Umrechnung unter Z12 |
| Z1.33 | Größe eines Rasters wird umgerechnet (`Color` und Daten linear, `Int` und `Bool` nächster Nachbar; `:resize` an der Zelle ändert das, auch auf Neubeginn). | E17 Regel 10 (ND, abgeschlossen am 01.12.2026) | Beispiel unter Z12; was `:resize` annehmen kann, fragt NR-82 |
| Z1.34 | Gilt auch ohne Swap bei geänderter Bezugsgröße (Ergänzung zu E9). | E17 Regel 10 | Beispiel unter Z12: Die Bezugsgröße wird 4 × 1, ohne Swap |
| Z1.35 | Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`). | E9 Regel 12 | Karte 7 (P4) |
| Z1.36 | Umgerechnet wird nur am Ausgang, mit `:fit :stretch\|:contain\|:cover`. | E9 Regel 12 | eine Island mit `:size` 640 × 360 auf einem Bildschirm mit 1920 × 1080: Ihre Raster bleiben 640 × 360, umgerechnet wird erst am Ausgang; das Modell hält am Kasten `outputs`. Wo `:fit` steht, kommt mit den Ausgängen |
| Z1.37 | Lifting verlangt gleiche Dimension; null Dimensionen passen zu allem. | E9 Regel 13 | `(+ a v)` mit einem Volumen `v`: `E-GROESSE-01`; `(+ a (mean a :else 0.0))` geht (Z1.19) |
| Z1.38 | `sample` filtert nur komponentenweise mischbare Typen, liest die Grundstufe; Mips nur mit `(mips a)`. | E9 Regel 14 | `[0.0 1.0]` bei 2 × 1, bei `x` 0.375 gelesen: 0.25 (P3); `(mips a)` hält am Kasten `library` |
| Z1.39 | Int, Bool, Enum: `texel` oder `:filter :nearest`. | E9 Regel 14 | Zeile `E-GPU-14` von 9.2 |
| Z1.40 | Formate nach Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, Int und Enum 32 Bit Integer, Bool 8 Bit; `:format` überschreibt. | E9 Regel 15 | Beispiele unter P2 |
| Z1.41 | Aggregate heißen `sum`, `mean`, `count`, `any`, `all`, `min-of`, `max-of`. | E9 Regel 16 | `(sum a)` ergibt 10.0, `(any (< a 1.5))` `true`, `(all (< a 1.5))` `false`, `(min-of a :else 0.0)` 1.0 |
| Z1.42 | Zahl und Reihenfolge der Passes, Größen und Formate liegen auf der CPU. | E10, Grundsatz | `(generate (rel (mean a :else 0.0)) f)`: `E-GPU-02` (P14) |
| Z1.43 | Die Zahl der Elemente in einem Pass und alles pro Pixel oder Element darf auf der GPU liegen. | E10, Grundsatz | über einen GPU-Pool sind `(count (filter ps (fn [x] (< 0.5 x))))` und `(for-each [x (filter ps (fn [x] (< 0.5 x)))] (* x 2.0))` erlaubt; die Zahl liegt auf der GPU |
| Z1.44 | Ein `if` auf oberster Ebene spart den Pass ein, `select` rechnet beide Seiten. | E10, Grundsatz | `b` ist das `Int`-Raster `[0 1 \| 2 3]`. `(select (< 0 b) (/ 6 b) 0)` ergibt `[0 6 \| 3 2]` und warnt „Teilen durch null in 1 von 4 Texeln“ (P12), obwohl dieser Texel 0 nimmt; `(if c (/ 6 b) b)` mit `c` falsch rechnet `(/ 6 b)` nicht und warnt nicht |
| Z1.45 | Schleifen nach Ebene: `iterate`, `iterate-until`, `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes. | E10, Schleifen | `(generate (rel 1.0) (fn [p] (iterate p.uv.x 3 (fn [x i] (* x 0.5)))))` bei 2 × 1 ergibt `[0.03125 0.09375]`; `(iterate a 2 (fn [t i] (* t 0.5)))` ergibt `[0.25 0.5 \| 0.75 1.0]` |
| Z1.46 | Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht. | E10, Schleifen; auf der CPU ist `:max` freiwillig (COLL-44; ADR-0052 Karte 17: „Pflicht bleibt :max im Shader und über Raster“) | `n` ist ein Wert der CPU, 2: `(iterate a n (fn [t i] (* t 0.5)) :max 8)` ergibt `[0.25 0.5 \| 0.75 1.0]`, ohne `:max` ist es `E-SCHLEIFE-02`; auf der CPU ergibt `(iterate 1 n (fn [s i] (* s 2)))` ohne `:max` 4 |
| Z1.47 | Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (Muster: Schrittzahl im `prev`, nachregeln über Readback). | E10, Schleifen | `(iterate-until a (fn [t i] (* t 0.5)) (fn [t] (< (mean t :else 0.0) 0.1)) :max 8)`: `E-GPU-02` |
| Z1.48 | `(readback g start)`: nur auf oberster Ebene, zählt für die Kausalität wie `prev`. | E10, Readback | „oberste Ebene“: Karte 4 (F4); Kausalität: Karte 8 (P5) |
| Z1.49 | `:latest` (Standard) oder `:delay k` (genau k Ticks; verfehlte Fristen: voriger Wert, Fehlerstatus, Protokoll). | E10, Readback; „Fehlerstatus“ heißt hier Warnung (NE1: „Warnung bei … E10 (verpasste Frist)“) | Karte 9 (P6) |
| Z1.50 | Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image` (Hinweis auf Kosten, `:scale`). | E10, Readback | Beispiele unter Z7; Volumen und Pool: NR-78 (P13) |
| Z1.51 | In einer `:exact`-Island ein Fehler. | E10, Readback | Beispiel unter Z8 (F45) |
| Z1.52 | Beim Rechnen ohne Echtzeit wartet Readback auf seine Soll-Verzögerung. | E10, Readback | Karte 9 (P6) |
| Z1.53 | Die Bedingung einer Form liegt auf der Ebene, auf der die Form steht. | E8 | `(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) 1.0 0.0)))` bei 2 × 1 ergibt `[1.0 0.0]`; dasselbe `if` über `a` selbst ist `E-LIFT-01` |
| Z1.54 | Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`). | E8 | Beispiele unter P14 |
| Z1.55 | Im Körper eines `for-each` über eine GPU-Sammlung: Wert des Elements. | E8 | ein GPU-Pool mit 0.25 und 0.75: `(for-each [x ps] (if (< 0.5 x) 1.0 0.0))` ergibt 0.0 und 1.0 auf denselben Plätzen |
| Z1.56 | Für Texturen: `select` oder `(finite x ersatz)`. | E8 | `(select (< 2.5 a) a 0.0)` ergibt `[0.0 0.0 \| 3.0 4.0]` (Z3); `finite` kommt mit NaN und Unendlich (Kasten `non-finite`) |
| Z1.57 | `readback` ist Zustand und läuft mit seinem Kontext, auch wenn sonst nichts den Wert braucht. | kern 6.3 Nr. 4, Nachtrag vom 02.12.2026 (NE Schritt 3) | `t` ist `(+ (prev t 0.0) 1.0)`, also 1.0, 2.0, 3.0, 4.0, und `h` ist `(readback (mean (generate (rel 1.0) (fn [p] t)) :else 0.0) 0.0)`. `(if (< t 2.5) 0.0 h)` ergibt 0.0, 0.0, 2.0, 3.0: `h` lief in den ersten beiden Ticks mit, obwohl niemand es brauchte. Unter F4 C stünde `h` so nicht in einem `let` |
| Z1.58 | `Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst. | E12 | `(rgba 1.0 0.0 0.0 0.5)` ist die Farbe (0.5, 0.0, 0.0, 0.5); das Modell hält an `rgba` (Kasten `library`) |
| Z1.59 | Textur pro Element bleibt erlaubt, mit Warnung W03. | E12 | Warnungskorpus W03: `W-KOSTEN-01` |
| Z1.60 | Zeile „GPU-fähig“ von 9.4: abgeleitet aus „Körper in der Teilmenge für WGSL (W7)“, je Ausprägung, als Zusage am `defop` `:gpu`. | kern 9.4 | `(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))`: `(zaehle 3)` ergibt auf der CPU 3.0; im Delegate von `generate` aufgerufen ist dieselbe Ausprägung `E-SCHLEIFE-02` am Aufruf, mit `:gpu` an der Definition |
| Z1.61 | Zeile „darf in `:exact` laufen“ von 9.4, soweit sie die GPU betrifft: „kein GPU-Zustand, kein GPU-Pool, kein `readback`“, je Ausprägung, „geprüft an der Island“; und „in einer `:exact`-Island gilt 9.2 durch Operatoren hindurch“. | kern 9.4 | Beispiele unter Z8 |
| Z1.62 | Wo Lesen eingeschränkt ist, gilt: „der Fehler steht am Aufruf und nennt den Weg“, auch für „Listen, Strings und Events in einem GPU-Körper (9.2)“. | kern 9.4 | `(defop staerke [] -> Float (fold 0.0 (port welt kraefte) (fn [s x] (+ s x))))`, aufgerufen im Delegate von `generate`: `E-GPU-04` am Aufruf, die Meldung nennt `staerke` und `port`. Das Modell hält an `port` (Kasten `library`) |
| Z1.63 | In einem GPU-Körper kann nichts scheitern: `!` und `raise` sind dort ein Übersetzungsfehler, Zugriffe außerhalb folgen `:edge` (P5). | NE 5.2b, Folge 3 („P5“ ist der Punkt dort) | F37 (Z1.4); Zugriffe außerhalb unter P9 |
| Z1.64 | Im GPU-Körper gilt eine Baustelle für den ganzen Aufruf des Kernels, weil dort nichts einzeln scheitern kann (5.2b, Folge 3). | NE 6.1a, F2 | `(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) _ 1.0)))`: Das ganze Raster hat in diesem Tick keinen Wert, nicht nur die linke Hälfte; das Modell hält an `_` (Kasten `holes`) |
| Z1.65 | Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze; hängt ihre Länge an Daten, wird sie darauf begrenzt (an NC, NM). | NE 6.6, Punkt 7 | Beispiele unter P11 |
| Z1.66 | Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler. | NF Schritt 1 Nr. 8 | `(let [f (fn [x] (fold x quellen (fn [s q] (+ s q.kraft))))] (generate (rel 1.0) (fn [p] (f p.uv.x))))`: `E-GPU-04`, obwohl `quellen` nur im `fn` steht (P10) |

Nicht wortgleich aufgenommen sind: aus W7 Regel 2 der dritte Satz (der Swap, ND), Regel 3 Satz 2 (sagt, was sich an E11 änderte), Regel 7 und der Absatz „Werkzeuge“ (v0.2, Blueprint, Werkzeuge); aus E9 Regel 3 Satz 2 (Bibliothek, NM), Regel 14 Satz 3 (die Frage NR-83), der Satz „Aus E7/E8“ (P14, ENTER-05, kern 4.6) und „Vorgemerkt für die Bibliothek“; aus E17 Regel 10 „Format per Pass.“ (der Swap, ND); aus E10 der letzte Satz zu `readback` (Geräte, NL), `iterate-all` (Sammlungen, COLL-30), Schreiben an beliebige Stellen (`draw`, NJ) und `explain` (Werkzeuge); aus E12 alles zu Geometrie und `draw`, das mit Karte 6 hier bleibt (B, C) oder später kommt (A). kern 6.1 bis 6.4 fassen diese Sätze zusammen und werden keine eigenen Regeln; wo kern anders lautet, gilt der Wortlaut in `befunde.md`.

### Die Zeilen von 9.2

Jede Zeile wird eine Regel mit ihrem Code. Wo 9.2 „fehlt“ sagt, nehme ich den Code der Probe (`fuga_check.py`); `E-GPU-14` ist neu, `E-GPU-11` hat die Probe nie vergeben. Die Fälle stehen im Fehlerkorpus (`korpus/fehler`) oder in der Probe (`probe/v2/neu/fehler`). In der ersten Zeile nennt der Ausweg nur noch Platz und Generation, wie ADR-0052 es festhält (an einem Pool mit `:domain :cpu` ist `:key` seither auch ein Fehler, COLL-19).

| Zeile von 9.2 | Code | Ausweg in der Meldung | Fall | Beispiel |
| --- | --- | --- | --- | --- |
| `:key` am `for-each` über einen GPU-Pool | `E-GPU-01` | Platz und Generation | F14 | `(for-each [t ps :key t.nr] t)` mit `ps` ohne `:domain :cpu` |
| Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert | `E-GPU-02` | `readback` oder feste Zahl | F16, F75 | `(iterate a (round (* 8.0 (mean a :else 0.0))) (fn [t i] (blur t 1.0)) :max 8)`; mit `(readback (mean a :else 0.0) 0.0)` statt `(mean …)` erlaubt, einen Tick später |
| Feld wechselnder Größe im GPU-Delegate lesen | `E-GPU-03` | nur Felder fester Größe | F17 | `:color (fn [s] (if (> (length-of s.curve) 100.0) (rgb 1 0 0) s.color))` an `draw-strokes` |
| etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld) | `E-GPU-04` | `fold` oder Aggregat | F18, F81 | `(generate (rel 1.0) (fn [p] (sum (list p.uv.x p.uv.y))))`; `(+ p.uv.x p.uv.y)` geht |
| `if` oder `match` über ein Raster | `E-LIFT-01` | `select` oder `generate` | F09, F78 | `(if (< 0.5 a) b c)` mit `a` einer Textur; `(select (< 0.5 a) b c)` geht |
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
| Z3 | `(select (< 2.5 a) a 0.0)` | `[0.0 0.0 \| 3.0 4.0]` |
| Z4 | `(mean a)`; `(mean a :else 0.0)`; `(max-of a :else 0.0)`; `(count a)` | `E-SAMMLUNG-01`; 2.5; 4.0; 4, jedes ein Raster mit null Dimensionen |
| Z5 | GPU-Pool mit vier Plätzen, belegt 0 (`x` 1.0) und 2 (`x` 2.5): `(sum (for-each [p ps] p.x))` | 3.5 |
| Z6 | `(defrecord Punkt (pos Vec2) (hell Float))`, `t` aus `(generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))` bei 2 × 1: `t.hell`; `t` links außerhalb gelesen, mit `:edge :zero` | `[0.5 0.5]`; ein `Punkt` mit `pos` (0, 0) und `hell` 0.0 |
| Z7 | `(readback (mean a :else 0.0) 0.0)`; `(readback a start)`; `(readback a start :scale 0.25)` | ein `Float`, im ersten Tick 0.0; ein `Image` mit `W-HINWEIS-11`; das Modell hält an NR-81 |
| Z8 | `(defop pegel [(b (Texture Float))] -> Float (readback (mean b :else 0.0) 0.0))`, aufgerufen in einer Island mit `:replicate :exact` | `E-EXAKT-01` am Aufruf, der Satz nennt `pegel` und `readback` (F45) |
| Z8 | `(generate (rel 1.0) (fn [p] 0.5))` in derselben Island | erlaubt, eine Rechnung auf der GPU ohne Zustand |
| Z9 | `(for-each [t ps] (fold 0 (for-each [i (range 4)] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x))))` mit `ps` einem GPU-Pool | `E-GPU-15`; über einen Pool mit `:domain :cpu` erlaubt (COLL-07) |
| Z10 | nur unter Karte 6 B oder C: Ziel (0.5, 0.0, 0.0, 0.5), halb durchsichtiges Rot; neu (0.0, 0.25, 0.0, 0.25), zu einem Viertel deckendes Grün | `:over` (0.375, 0.25, 0.0, 0.625); `:add` (0.5, 0.25, 0.0, 0.75); `:max` (0.5, 0.25, 0.0, 0.5); `:replace` (0.0, 0.25, 0.0, 0.25) |
| Z11 | `(generate (rel 1.0) (fn [p] (let [n (+ (prev n 0.0) 1.0)] n)))`; `abdunkeln` aus ENTER-05 auf ein Raster | `E-LIFT-02` und `E-REIN-01`, beide an der Zelle; `E-LIFT-02` am Aufruf (Zeile von 9.2). Den Slot `:fragment` zeigt Karte 6 |
| Z12 | eine Zelle mit `[0.0 1.0]` bei 2 × 1, die Bezugsgröße wird 4 × 1 | der alte Wert wird `[0.0 0.25 0.75 1.0]`: die Mitten 0.125, 0.375, 0.625, 0.875 lesen mit `sample` und `:clamp` |
| Z13 | dasselbe Raster von `Punkt`, einmal in einer Textur mit vier Kanälen, einmal in zweien | dieselben Werte; `explain` zeigt den Unterschied |
| Z14 | `(append (filter (pool Int :capacity 4 :init (fn [i] i)) (fn [x] (= (mod x 2) 0))) (for-each [i (range 3)] 9))`, ein GPU-Pool und eine `Seq` der CPU | `<0\|9\|2\|9>` und eine Warnung für die dritte 9, die keinen Platz mehr findet. Mit `:domain :cpu` gibt das Modell heute `<0\|9\|2\|9>` |

## Neue Codes und Fragen

Von der Probe übernehme ich `E-GPU-01` bis `E-GPU-10`, `E-GPU-12`, `E-GPU-13`, `E-LIFT-01`, `E-LIFT-02`, `E-GROESSE-01`, `E-EXAKT-01`, `E-SCHLEIFE-02` und `W-KOSTEN-01` mit der Bedeutung, die sie dort haben. Neu oder weiter gefasst:

| Code | Wann | zu |
| --- | --- | --- |
| `E-GPU-14` | `sample` mit Filter auf `Int`, `Bool` oder einem Enum | 9.2, Z1.39 |
| `E-GPU-15` | Zustand im Körper eines `for-each` über eine `Seq` in einem GPU-Körper | Z9 |
| `E-GROESSE-02` | `(rel k)` in einer Island ohne Bezugsgröße | P4, N14 |
| `W-HINWEIS-11` | `readback` einer Textur: Hinweis auf die Kosten, mit `:scale` als Ausweg | Z7 |
| `E-GPU-05` | auch `catch` und `try` in einem GPU-Körper | N4 |
| `E-GPU-13` | `readback` ohne Startwert, nicht auf oberster Ebene (Karte 4), und neu mit `:delay` unter 1 oder ohne Zahl im Text | Z1.48, N17 |
| `E-LIFT-01` | auch ein Raster als Bedingung von `when`, `every-when` und `reset-when` | N33 |
| `E-GPU-02` | auch ein Wert auf der GPU als Größe | P14, N34 |
| `E-SCHLEIFE-02` | über Raster wie in der Probe, und neu jede Schleife in einem GPU-Körper ohne feste Grenze | Z1.46, P11, N29 |

Neue Fragen, an denen das Modell hält; NR-84 und NR-85 gehen zurück:

| Frage | Kapitel | Inhalt | zu |
| --- | --- | --- | --- |
| NR-78 | 66-gpu | Was `readback` von einem Volumen oder einem Pool liefert | P13 |
| NR-79 | 67-rasters | Wie man eine feste Größe in zwei Dimensionen schreibt, in einem Ausdruck und hinter `:size` im Kopf einer Island; `[640 360]` ist in einem Ausdruck eine Liste (COLL-05), und die Schreibweise hinter `:size` lässt ADR-0056 diesem Paket (Pull Request 165) | P7, P4 |
| NR-80 | 67-rasters | Was `:zero` bei einem Enum liest | P9 |
| NR-81 | 66-gpu | Was `:scale` an `readback` rechnet | Z7 |
| NR-82 | 67-rasters | Was `:resize` an einer Zelle annehmen kann; E17 Regel 10 nennt das Wort, aber keine Werte | Z12, Z1.33 |
| NR-83 | 67-rasters | Was `sample` mit Filter auf einem Typ mit eigener `Lerp`-Instanz tut, und ob die „Meldung“ aus E9 Regel 14 ein Fehler, eine Warnung oder ein Hinweis ist; 9.2 nennt nur `Int`, `Bool` und Enums | E9 Regel 14 Satz 3 |

## Nicht in diesem Paket

| Punkt | wohin |
| --- | --- |
| Kurven und Bézier (Nachdenken über die Daten der Engine, 13.12.2026), „S10, Zeichen-Operator verlangt "Record mit Feld `curve`"“ (E12, offen), Geometrie in einem Delegate auf der CPU | geparkt, wie Johannes es am 13.12.2026 gesagt hat |
| der NaN-Schutz je Texel („endlich im Format der Zelle“, NE 6.5), `:nan-guard` und `(finite x ersatz)` (E8) | ein Paket zu Werten, die nicht endlich sind (Kasten `non-finite`) |
| späte Fehler der GPU, Verlust des Geräts, Defekte (NE 6.4, 6.6 Punkt 7) | Laufzeit und Blueprint |
| Bildtakt, wann ein `readback` in Echtzeit ankommt, die Bildraten mehrerer Ausgänge | NI, NL |
| `readback … :latest` in einer replizierten `:visual`-Island und die zwei Hinweise dazu (`nd-abschluss.md` N19 (b)) | NL (mehrere Rechner), Kasten `cluster` |
| nativer Code: `defnative` mit `:domain :gpu`, nativer Code in `:exact` (`E-EXAKT-02`), handgeschriebene Kernel mit Slots, Operatoren mit versteckten Passes, Schreiben in Volumen und in fremde Plätze (E10) | NJ |
| die Domäne eines Pools beim Hot-Swap (W7, „Folge für den Hot-Swap“), der Rest von E17 Regel 10 („Format per Pass.“) und was ein abgelehnter Swap tut (W7 Regel 2) | ND |
| ob ein `generate` mit fester Arbeit je Texel klein ist (Probe NR4), die Hinweise aus NF Schritt 3 und dass ein Wert nur bei anderem Wert neu hochgeladen wird (kern 6.4 Nr. 1, 7 Nr. 14) | ein Paket zu kern 7 Nr. 13 bis 20 (Kasten `smallness`) |
| die Operatoren der Bibliothek: `fill`, `blur`, `noise2`, `resize`, `upsample`, `mips`, `draw-points` und die anderen Zeichen-Operatoren, der Treffertest (E12), die Werte von `:format`, „`length` doppelt belegt“, „Filtern von 32-Bit-Float ist in wgpu optional“ (E9, vorgemerkt) | NM |
| wie die Engine die Werte der GPU gegen das Modell misst (Toleranz, Golden Images auf lavapipe) | der Schritt der Engine, der die GPU bringt (ADR-0053, Schnitt C oder B) |
| `(Array T n)` und Typen mit Größe, `readback` mit einer Dimension (`32-scopes` Zeile 42, `28-ledraum` Zeile 44), der Port `(Array Vec2 40)` in `33-schritte`, `(Array Float 8)` in `04-audio`, das Ergebnis eines `defnative` in `23-auswege`; eine Grenze im Typ wie `(List Emitter :max 8)` oder `(Seq T :max n)` (N26.2) | Typen (K20), wie das Paket Sammlungen es schon dorthin gab |
| die Bits eines NaN auf CPU und GPU | eine eigene Frage, wie im Nachdenken über die Daten der Engine vermerkt |
| die Bits von `sin`, `exp`, `pow` auf der CPU | NR-77; auf der GPU gilt AN-03 |
| `random` im Pixel-Delegate mit der Position als Salz (E9, aus E7 und E8) | kern 4.6 (Identität und Zufall) |
| `draw`: kern 6.4 Nr. 1 und 2, aus E12 Geometrie, Slots, Instanzen, `:into`, Mischen, Treffertest und Prüfung auf lavapipe | unter Karte 6 A ein späteres Paket mit den Kurven; unter B oder C hier |
| `explain` (kern 6.5) | die Werkzeuge; das Paket sagt nur, dass seine Zahlen keinen Wert ändern (Z13) |
| `:fit` an einem Ausgang (E9 Regel 12): wo es steht und was `:stretch`, `:contain` und `:cover` im Einzelnen tun | die Ausgänge (Kasten `outputs`); das Paket Islands nimmt es nicht in PORT-01 auf |
| neue Elemente eines Pools, deren Zahl auf der GPU feststeht | später, wie E11 sagt („neue Elemente mit GPU-bestimmter Zahl später“) |

## Belege

- Gelesen: `kern.md` 6, 9.1, 9.2, 9.4 und die Vorrede; `korpus/befunde.md` E8 bis E12, W7, V4, K15, N26.2, N27.3, N27.5, N32.3 und E17 Regel 10 mit `nd-abschluss.md`; `formal.md` Abschnitt 3 (AN2, AN3) und 9 (R2, R3, NR2, NR4, NR12, NR13); `ne-abschluss.md` NE1 („Die übrigen Folgen für Schritt 1“), 5.2b, 6.1a, 6.5, 6.6, Abschnitt 7 („Schritt 3: Live ansehen“, „Grenzen“) und NE9 Punkt 1 bis 5; `nd-abschluss.md` N19 und die Absätze zu Journal und Trockenlauf; `nf-abschluss.md` Schritt 1 Nr. 8 und 12 und Schritt 2; ADR-0017, ADR-0024, ADR-0042, ADR-0052 (Karte 17), ADR-0053 und ADR-0054 (entschieden am 13.12.2026, Pull Request 176); PORT-01, PORT-31 und ISLAND-12 im Zweig des Pakets Islands (Pull Request 165, bei 7a4cc3c); die Probe (`probe/v2/fuga_check.py`) mit ihren Fällen und der Fehlerkorpus.
- WGSL, Text der Spezifikation in gpuweb/gpuweb, Zweig `main` bei e868a14 (`wgsl/index.bs`), gelesen am 13.12.2026: `x + y`, `x - y`, `x * y` „Correctly rounded“, was nach der Definition dort jede der beiden Nachbarzahlen erlaubt, und „No rounding mode is specified. An implementation may round an intermediate result up or down.“; „An implementation may reassociate operations.“ und „An implementation may fuse operations if the transformed expression is at least as accurate as the original formulation.“; „Implementations may ignore the sign field of a floating point zero value.“; der Abschnitt „Floating Point Accuracy“ nennt nichts zum Filtern von Texturen; `x / y` „2.5 ULP for `|y|` in the range [2^-126, 2^126]“; `exp(x)` „`3 + 2 * |x|` ULP“; `sin(x)` „Absolute error at most 2^-11 when `x` is in the interval [-π, π]“; `pow(x, y)` „Inherited from `exp2(y * log2(x))`“; „Implementations may assume that overflow, infinities, and NaNs are not present during shader execution“; Subnormale „may be flushed to zero“; beim Umwandeln in ein Format, in dem die Zahl nicht genau liegt: „WGSL does not specify whether the higher or lower representable value is chosen, and different instances of such a conversion may choose differently“; `mix` „`e1 * (T(1) - e3) + e2 * e3`“.
- Zahlen in binary32 und binary16 mit Pythons `struct` nachgerechnet (Formate `f` und `e`); die Mengen der GPU unter F1 mit einem Skript, das jeden Schritt auf eine der beiden Nachbarzahlen runden lässt und `p.uv` bis zu 2.5 ULP Abstand gibt. Mit `spec.py run` auf `main` bei 63354b7: `(sum [100000000.0 1.0 -100000000.0 1.0 1.0 1.0])` ergibt 2.0, `(sum [100000000.0 1.0 1.0 1.0 -100000000.0 1.0])` 0.0, `(* 0.1 3.0)` 0.30000001192092896, `(/ 7 0)` 0, `(let [t (+ (prev t 0.0) 1.0)] t)` 1.0, 2.0, 3.0, 4.0, `(iterate 1 3 (fn [s i] (* s 2)))` 8, `(for-each [n [1 2]] (fold 0 (range n) (fn [s i] (+ s n))))` `[1\|4]`, `(let [ps (pool Float :capacity 8 :domain :cpu)] (if (< 0 (count ps)) 1 2))` 2, das `append` aus Z14 mit `:domain :cpu` `<0\|9\|2\|9>`. `(for-each [x 5] x)` hält am Kasten `signatures`, `_` am Kasten `holes`, `(count (pool Float :capacity 8))` am Kasten `gpu-pools`, `:gpu` an einem `defop` am Kasten `options`; `generate`, `readback`, `select`, `texel`, `vec2`, `rgba`, `div!`, `port`, `defrecord`, `draw`, `fill` und `>` halten am Kasten `library`, `<` und `=` rechnet das Modell; ein `defop` in einem `let` ist `E-FORM-04`.
- Summenbaum in Blöcken: im Nachdenken über die Daten der Engine am 13.12.2026 nachgerechnet, 3000 Längen, jede Blockgröße von 2 bis 256, kein abweichendes Bit (Claude Doc „Was die Engine schon jetzt tragen sollte“, Punkt 3).
- Korpus: `mean` ohne `:else` über ein Raster dreimal (`32-scopes` Zeile 16, `projekt/tests/szenen.fuga` Zeile 18, F16 Zeile 8); `select` in F11 und `19-fehler`; `readback` ohne `:delay` in `02-partikel` (dort auch ohne Startwert) und `32-scopes`; Koordinaten in `02-partikel`, `12-kunde` und `36-bedienung` wie unter F5; `(List Emitter :max 8)` in `17-rauch`; `:size [640 360]` an einem `Test` in `projekt/tests/szenen.fuga`. `output` an ein Gerät, der Ausgang aus E9 Regel 12, steht in `01-julia`, `02-partikel`, `03-foyer`, `09-licht` und weiteren.
- Die Reservierung der Nummern steht in der Planung des Projekts: ADR-0058, die Kapitel 66-gpu, 67-rasters und 68-draw, AN-03, NR-78 bis NR-83 (NR-84 und NR-85 gehen zurück), die Codes der Probe und die neuen `E-GPU-14`, `E-GPU-15`, `E-GROESSE-02` und `W-HINWEIS-11`; dazu ADR-0062 für T1. ZS-26 und `W-HINWEIS-12` brauche ich nicht.

## Was danach passiert

Die Karten kommen erst, wenn du sagst, dass du bereit bist: elf, eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich an diesem Dokument nur noch sein Ende: Was eine Wahl anders macht als hier, steht in einem Nachtrag mit Datum und Uhrzeit.

Danach bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0058 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; ADR-0062 zu T1 mit ihrem Fehler in `model/selftest.py`; die Kapitel 66-gpu (Ort, GPU-Körper, die Zeilen von 9.2, Schleifen, `readback`) und 67-rasters (Raster, `generate`, Lifting, Größen, Randregeln, Formate, `sample`, Aggregate), unter Karte 6 B oder C auch 68-draw, mit ihren Regeln und Beispielen; die Annahme AN-03; den Code im Modell.

Das Modell rechnet dann Raster von `Float`, `Int` und `Bool` als Folge ihrer Texel in Zeilenfolge, bei der Bezugsgröße, die das Beispiel nennt (T1); die Felder von `p` je Komponente als Zahlen (`p.px.x`, `p.uv.x`, `p.size.x`); Lifting, `select`, `texel`, die Aggregate, `sample`, soweit die Lage `p.uv` ist, `readback` ohne Echtzeit, GPU-Pools wie Pools der CPU und die Prüfungen von 9.2. Braucht ein Beispiel einen Teil der Sprache außerhalb des Pakets, hält das Modell an einem Kasten, und das Beispiel nennt ihn: Vektoren, `Color` und `rgba` (Typen, Kasten `library`), Records als Texel (Kasten `records`), Werte in 16 Bit, die nur über `Color` oder `:format` entstehen (NM), `draw` unter Karte 6 A (Kasten `library`), Ausgänge und Geräte (Kasten `outputs`), Baustellen (Kasten `holes`) und die Operatoren der Bibliothek (Kasten `library`). Wo dieses Dokument für ein solches Beispiel ein Ergebnis nennt, nennen die Entscheidung und „For Johannes“ es als Abweichung, wie es ADR-0043 in seinem fünften Beispiel tut.

Auf `main` ändert sich dadurch: Die Kästen `gpu-pools` und `rasters` in 64-collections gehen in die neuen Kapitel über; der Kasten `texel-entry` in 46-entered wird eine Regel mit Befund, und `abdunkeln` aus ENTER-05 ergibt `E-LIFT-02`. Unter P5 A bekommt LET-03 seinen neuen Wortlaut. Die Beispiele mit `(output main (fill (rel 1.0) …))` halten weiter an `fill`, das zur Bibliothek gehört. Das Paket hängt an zwei offenen Pull Requests: an Islands (Pull Request 165) für den Kopf einer Island und `:size` (P4; ISLAND-12 nennt `:size` dort seit 7a4cc3c) und an Reinheit (Pull Request 166) für die Codes in GPU-Körpern (Z11, PURE-56). Der Pull Request ist Klasse C. Mit deinem „merge PR n“ für ihn ist das Paket entschieden, und seine Regeln sind `decided` (ADR-0043 Satz 8 und 9).

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Hängt ein Satz an einer Karte, steht sie in der vierten Spalte, und mit einer anderen Antwort ändert sich sein Wortlaut: N1 und N2 an Karte 1, N3 und N4 an Karte 2, N5 an Karte 3, N6 an Karte 4, N7 und N35 an Karte 5, N13 und N14 an Karte 7, N15 an Karte 8, N16 bis N18 an Karte 9, N22 und N23 an Karte 10. Wählst du auf einer Karte eine andere Antwort, steht der neue Wortlaut in einem Nachtrag am Ende, bevor gebaut wird. Die Spalte „mehr als in der Empfehlung“ nennt, was ein Satz darüber hinaus festlegt oder was neben ihm gilt; die Spalte „Speicher oder Reihenfolge“ sagt, ob der Satz eine Speicherform oder eine Reihenfolge festlegt, die die Engine sonst frei wählen dürfte. Die Folgerungen Z1 bis Z14 und die wortgleichen Sätze Z1.1 bis Z1.66 stehen schon als Sätze in ihren Tabellen.

| Nr | zu | Satz | mehr als in der Empfehlung | Beispiel | Speicher oder Reihenfolge |
| --- | --- | --- | --- | --- | --- |
| N1 | F1 | Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element. | gilt für `generate`, Lifting und Pools; `draw` prüft lavapipe (E12) | `(generate (rel 1.0) (fn [p] (* 0.1 (+ p.uv.x 2.75))))` bei 2 × 1 ergibt `[0.30000001192092896 0.3499999940395355]` | nein |
| N2 | F1 | Auf der GPU weicht eine Rechnung mit `Float` höchstens so weit von ihrer Bedeutung ab, wie WGSL es zulässt, auch mit umgeordneten und zusammengefassten Schritten, und `sample` mit Filter so weit, wie die GPU filtert; Schritte mit `Int` und `Bool` weichen nicht ab. | Karte 1; eine Annahme, AN-03, wie AN-02 für die CPU, mit dem Satz von AN3 aus `formal.md`; WGSL lässt bei Überlauf, Unendlich und NaN jedes Ergebnis zu, darf Subnormale zu null machen und das Vorzeichen einer Null übergehen; zwei Läufe desselben Kernels stimmen deshalb nur ungefähr überein. Für `Int` muss die Engine auch dort, wo WGSL anders rechnet, das Ergebnis der CPU geben, etwa 0 bei `(/ 7 0)` (NUM-15) | dasselbe auf einer GPU: je Texel eine der Zahlen der Tabelle unter F1, beim ersten Texel 0.2999999523162842, 0.29999998211860657, 0.30000001192092896 oder 0.30000004172325134 | nein |
| N3 | F2 | Was keine Regel in einem GPU-Körper verbietet, darf dort stehen. | eine neue Form sagt in ihrem Paket, ob sie auf der GPU geht | das Enum mit Payload unter F2 ergibt `[0.25 0.0]` | nein |
| N4 | F2 | `!`, `raise`, `catch` und `try` in einem GPU-Körper sind `E-GPU-05`. | für `catch` sagt NE3 Nr. 3 nur „in einem GPU-Körper steht es nicht“; der Code für `catch` und `try` ist neu | F37, `(div! 1.0 p.uv.x)` in `generate`, ist `E-GPU-05` | nein |
| N5 | F3 | Ein Aggregat über ein Raster nimmt die Texel Zeile für Zeile, in einer Zeile nach steigendem `x`, die Zeilen nach steigendem `y`, in einem Volumen die Schichten nach steigendem `z`, und rechnet über diese Folge wie über eine Liste. | Karte 3; mit dem Baum von COLL-52 und dem Vergleich von COLL-59; die Engine darf in Blöcken von 2^k Texeln rechnen | `(sum r)` mit `r` = `[100000000.0 1.0 -100000000.0 \| 1.0 1.0 1.0]` ergibt 2.0 | Reihenfolge ja, mit Absicht; Speicher nein |
| N6 | F4 | Wo eine Regel über Raster und GPU „oberste Ebene“ sagt, ist jede Stelle außerhalb eines GPU-Körpers gemeint. | Karte 4; ADR-0024, TICK-01 und die übrigen Stellen, an denen das Wort steht, behalten ihren Sinn | `pegel` aus F4, ein `readback` im Körper eines `defop`, ist erlaubt; ein `defop` in einem `let` bleibt `E-FORM-04` | nein |
| N7 | F5 | In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`. | Karte 5; die erste Zeile liegt oben, wie bei Texturen und Bildern in WebGPU (N35) | `(vec2 0.5 0.5)` ist bei 1920 × 1080 der Pixel (960, 540) | nein; eine Lage, kein Speicher |
| N8 | P1 | `p.px` ist die Lage des Texels, ab 0 gezählt, und `p.size` die Größe des Rasters, in einer Textur als `IVec2`, in einem Volumen als `IVec3`. |  | bei 4 × 2 hat der letzte Texel `p.px` (3, 1), und `p.size` ist (4, 2) | nein |
| N9 | P1 | `p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, auf die nächste Zahl in binary32 gerundet. |  | Texel (3, 1) bei 4 × 2 hat `p.uv` (0.875, 0.75) | nein |
| N10 | P2 | Jedes Raster hält seine Texel im Format seines Texel-Typs, auch eines, das nur zwischen zwei Rechnungen steht. |  | `(* c 3.0)` mit `c` aus `(rgb 0.1 0.1 0.1)` ergibt je Kanal 0.2998046875 | Speicher nein: das Format sagt, welche Zahlen ein Texel haben kann, nicht wo er liegt; ein verschmolzener Shader rundet an jedem Raster |
| N11 | P2 | Wird eine Zahl in ein Format mit weniger Bits gebracht, ist sie die nächste Zahl dieses Formats, bei Gleichstand die mit gerader letzter Stelle. | eine Zahl ab 65520 wird in 16 Bit unendlich | 0.1 ist in 16 Bit 0.0999755859375 | nein |
| N12 | P3 | `sample` mit Filter mischt in einer Textur die vier nächsten Texelmitten bilinear, in einem Volumen die acht nächsten trilinear, erst in `x`, dann in `y`, dann in `z`: Je Richtung mit n Texeln ist t = u · n − 0.5, i = ⌊t⌋ und f = t − i, und gemischt werden die Texel i und i + 1 als `a · (1 − f) + b · f`, alles in binary32. | die Nachbarn außerhalb nach `:edge`; u aus der Lage nach N7 | `(sample r (vec2 0.375 0.5))` mit `r` = `[0.0 1.0]` bei 2 × 1 ergibt 0.25: t = 0.25, i = 0, f = 0.25. Bei `x` 0.1 ist t = −0.3, i = −1, und mit `:clamp` ergibt es 0.0 | Reihenfolge der Schritte ja; Speicher nein |
| N13 | P4 | Die Bezugsgröße einer Island ist ihr `:size`; ohne `:size` die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt. | „erster“ im Text; Karte 7 | `main` mit `(output main bild)` auf einem Bildschirm mit 1920 × 1080: 1920 × 1080 | nein |
| N14 | P4 | Hat eine Island keine Bezugsgröße, ist ein `(rel k)` in ihr `E-GROESSE-02`. | Karte 7 | eine Island ohne `:size`, die nur sendet und `(rel 0.5)` benutzt | nein |
| N15 | P5 | Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`. | ersetzt den Wortlaut von LET-03; Karte 8 | `hell (readback m 0.5)` vor `m` unter P5: 0.5, 0.25, 0.125 | nein |
| N16 | P6 | `(readback g start :delay k)` liefert den Wert von `g` von genau k Ticks davor, in den ersten k Ticks `start`. | Karte 9 | `(readback g 0.0 :delay 2)` unter P6: 0.0, 0.0, 1.0, 2.0, 3.0 | nein |
| N17 | P6 | Die Zahl k hinter `:delay` ist eine ganze Zahl im Text, mindestens 1; sonst ist es `E-GPU-13`. | die Zahl im Text; Karte 9 | `:delay 0` ist `E-GPU-13` | nein |
| N18 | P6 | Mit `:latest` liefert `readback` beim Rechnen ohne Echtzeit den Wert aus dem Tick davor, im ersten Tick `start`; in Echtzeit den neuesten, der angekommen ist und mindestens einen Tick alt ist, und welcher das war, ist ein Eingang des Ticks. | Karte 9 | `(readback g 0.0)` unter P6: 0.0, 1.0, 2.0, 3.0, 4.0 | nein |
| N19 | P15 | Der Startwert eines `readback` gilt wie der Startwert eines `prev`: rein, Lesen erlaubt. | sein Code ist damit `E-REIN-05`, wie PORT-31 im Paket Islands es für `:init` an einem Leser sagt | `(readback (mean a :else 0.0) (let [n (+ (prev n 0.0) 1.0)] n))` ist `E-REIN-05` am `prev` | nein |
| N20 | P7 | `(rel k)` ist die Bezugsgröße mal k in jeder Richtung, in binary32 gerechnet und abgerundet, mindestens 1. |  | `(rel 0.5)` ist bei 1921 × 1081 genau 960 × 540, `(rel 0.0001)` bei 1920 × 1080 genau 1 × 1 | nein |
| N21 | P7 | In `(vox x y z)` zählt eine Seite unter 1 wie 1. | wie eine Schrittzahl unter null nach COLL-11; damit hat jedes Raster mindestens einen Texel (Z4) | `(vox 0 4 4)` ist 1 × 4 × 4 | nein |
| N22 | P8 | Zwei Größen stehen beim Übersetzen als verschieden fest, wenn ihre Dimensionen verschieden sind und keine null ist, oder wenn beide `(rel …)` oder beide `(vox …)` mit verschiedenen Zahlen im Text sind; dann ist es `E-GROESSE-01`. | Karte 10; „derselbe Ausdruck“ gilt durch Namen und `size-of` hindurch | F06 mit `generate` statt `fill`: `(+ (generate (rel 1.0) f) (generate (rel 0.5) f))` ist `E-GROESSE-01` | nein |
| N23 | P8 | Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck in diesem Tick. | Karte 10; „Fehlerstatus“ aus E9 Regel 5 heißt dort Fehler (NE1) | `(+ a b)` mit `a` aus `(rel (control zoom))` und `b` aus `(rel 1.0)`: bei zoom 0.5 kein Wert | nein |
| N24 | P9 | Außerhalb des Rasters liest `:clamp` den nächsten Texel am Rand. |  | `[10 20 30]` bei `x` −1: 10 | nein |
| N25 | P9 | Mit `:zero` ist es der neutrale Wert des Texel-Typs: 0 bei Zahlen, Vektoren und Farben, `false` bei `Bool`, bei einem Record jedes Feld so. | `false` bei `Bool` ist Lesart; ein Enum bleibt offen (NR-80) | bei −1: 0 | nein |
| N26 | P9 | Mit `:wrap` ist es der Texel beim Index modulo der Größe. | auch bei negativem Index ein Texel des Rasters | bei −1: 30 | nein |
| N27 | P9 | Mit `:mirror` ist es der gespiegelte Texel, und der Randtexel kommt dabei zweimal vor. | wie `mirror-repeat` in WebGPU | bei −1: 10, bei −2: 20 | nein |
| N28 | P10 | In einem GPU-Körper ist eine Liste, deren Länge der Text nicht zeigt, nur über `(bounded liste n)` lesbar. | `n` als Zahl im Text (N29); was darüber hinausgeht, schneidet `bounded` ab, und die Runtime warnt (COLL-12); eine Länge, die der Text zeigt, fragt NR-54; eine Grenze im Typ kommt mit den Typen (K20) | `(fold 0.0 (bounded quellen 8) (fn [a q] (+ a q.kraft)))` unter P10 ergibt 1.75, ohne `bounded` ist es `E-GPU-04` | nein |
| N29 | P11 | In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht: eine Zahl im Text als Schrittzahl oder als `:max`, bei einer `Seq` eine Quelle mit einer solchen Zahl; sonst ist es `E-SCHLEIFE-02`. | ein Name ist keine Zahl im Text, auch wenn er an eine gebunden ist | `(fold 0.0 (range n) (fn [a i] (+ a 1.0)))` in einem `generate` ist `E-SCHLEIFE-02` | nein |
| N30 | P11 | `(range n :max m)` liefert höchstens m Elemente; ist n größer, liefert es m, und die Runtime warnt. | die Warnung nach NE1: „ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit, und das Programm rechnet weiter“ | `(range 10 :max 4)` ist `[0 1 2 3]`, mit Warnung | nein |
| N31 | P11 | Läuft ein `defop` in einem GPU-Körper, gelten diese Grenzen für seinen Körper, und der Fehler steht am Aufruf und nennt den Weg. | mit `:gpu` steht er an der Definition (W7 Regel 4); „GPU-fähig“ gilt je Ausprägung (kern 9.4) | `(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))` in `(generate (rel 1.0) (fn [p] (zaehle 3)))`: `E-SCHLEIFE-02` am Aufruf, die Meldung nennt `zaehle` und `range`; auf der CPU ergibt `(zaehle 3)` 3.0 | nein |
| N32 | P12 | Eine Warnung aus einem GPU-Körper gehört zur Meldung ihres Ausdrucks; die Texel und Elemente, an denen sie entsteht, stehen darin gezählt und machen keine eigene. | NE 9 Punkt 2 sagt es für Instanzen und Elemente; die Texel kommen mit diesem Paket dazu | `(generate (rel 1.0) (fn [p] (/ 7 (- p.px.x 1))))` bei 4 × 1 ergibt `[-7 0 7 3]` und eine Meldung „Teilen durch null in 1 von 4 Texeln“ | nein |
| N33 | P14 | Ein Raster als Bedingung von `when`, `every-when` oder `reset-when` ist `E-LIFT-01`, auch ein Raster mit null Dimensionen. | wie `if` und `match` in 9.2 | `(every-when (< 0.5 (mean a :else 0.0)) …)` ist `E-LIFT-01` | nein |
| N34 | P14 | Ein Wert auf der GPU als Größe ist `E-GPU-02`. | Größen liegen auf der CPU (kern 6.3 Nr. 1) | `(generate (rel (mean a :else 0.0)) f)` ist `E-GPU-02` | nein |
| N35 | F5 | Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben. | Karte 5; gilt auch für `draw`, wenn es erst später kommt (F6 A) | ein Bild, dessen erste Zeile hell ist, mit `output` auf einen Bildschirm: Die helle Zeile ist oben; das Modell hält am Kasten `outputs` | nein; eine Lage, kein Speicher |
| N36 | P15 | Der Startwert eines `readback` wird im ersten Tick seines Kontexts gerechnet und gilt, bis der erste Wert der GPU da ist. | wie beim Startwert eines `prev`; Lesart | `(readback (mean a :else 0.0) t :delay 2)` mit `t` 0.0, 1.0, 2.0, … und dem Mittelwert 2.5 ergibt 0.0, 0.0, 2.5, 2.5 | nein |
