# Übergänge: Fragen zum Entscheiden

Paket Übergänge, [Issue #197](https://github.com/fugator/fugator/issues/197). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei 4d0ae06, nach der Durchsicht mit frischem Kontext im Pull Request 199 (18 Einwände, eingearbeitet). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket fragt, was `kern.md` 8 („Übergänge im Programm“, fünf Sätze) offenlässt. Wo `kern.md` anders formuliert als W9 in `korpus/befunde.md`, gilt der Wortlaut dort; so sagt es die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“ Dazu kommen die Zeilen von kern 1.2 zu `xfade` und `:inactive :reset`, K3 aus kern 10.2 („Auswahl ohne Blende ist `match`, mit Blende `xfade`.“), aus E3 das Ausblenden über `retain`, aus `nd-abschluss.md` die zwei Sätze zu `xfade`, der Fehlerfall „`xfade` ohne `Lerp`“ (kern 10.4) und die drei Fallen einer Show, die das Durchspielen einer Show-Minute am 10.12.2026 fand und die Issue #133 diesem Paket gab: [[NR-49]], [[NR-50]] und [[NR-52]].

W9 Regel 2 (die Show-Engine), Regel 4 (Fassung und Werte beim Swap) und die Vorgaben an NK, NI, NM und ND gehören nicht hierher; der Abschnitt „Nicht in diesem Paket“ nennt sie einzeln.

**Stand.** Auf `main` bei 4d0ae06 kennt das Modell keinen Übergang. Zu `(let [a (xfade 1 (2 3))] a)` sagt `spec.py run` `not determined  library: Operator xfade in Zeile 1`, zu `(retain [1 2] :key (fn [b] b) :for 2.0)` ebenso `library`, und zu `(let [t (+ (prev t 0) 1)] (every 2 t))` `not determined  rewrites: every in Zeile 1` (Kasten `rewrites` in 40-state). Von den fünf Sätzen in kern 8 hat keiner eine Regel (`spec.py sources`: 38 von 110 nummerierten Sätzen des Kerns haben eine). Entschieden sind schon [[IF-01]] („`if` hat zwei Zweige gleichen Typs.“), [[IF-02]] („Eine Form braucht ihre Bedingung und nur den Zweig oder Körper, der läuft.“), [[EACH-19]] („Ausblenden über `retain`.“) und [[EACH-27]] (doppelte Schlüssel). Als `proposed` stehen unter anderem [[RESET-02]] (Neubeginn), [[EVERY-02]] und [[EVERY-06]] (wann der Körper eines `every-when` läuft), [[ENTER-01]] und [[ENTER-02]] (Eintritt und Kontext), [[MATCH-02]], [[MATCH-03]], [[MATCH-06]] und [[MATCH-07]] (Muster, fehlende Fälle), [[TYPE-04]] (Typ der Zweige), [[NUM-11]] (Rundung auf der CPU), [[PURE-02]] (Umschreibungen zählen wie das, worauf sie umschreiben), [[LET-11]] und [[REWRITE-01]] (Köpfe der Umschreibungen sind Namen der Bibliothek); [[RESET-03]] ist eine Auslegung.

Das Paket baut auf drei anderen auf, deren Pull Requests noch offen sind: Typen, Records und `match` (Pull Request 191: Enums, Muster, Interfaces, die Codes `E-TYP-09` bis `E-TYP-16` und `E-MUSTER-01` bis `E-MUSTER-03`), Islands (Pull Request 165: `:tick`, `tick-dt` und `tick-rate`, die Zeit in einer Pause und im Körper eines `every-when`) und Raster und GPU (Pull Request 181: was in einem GPU-Körper stehen darf). Gebaut wird erst, wenn alle drei auf `main` sind. Bis dahin rechnet das Modell keines der Beispiele unten selbst: Sie brauchen Enums und `match` (191) und die Zeit einer Island (165). Ihre Werte habe ich mit einem Skript nach den Sätzen der Empfehlungen gerechnet und jeden Schritt mit `Float` mit `spec.py run` an der ausgeschriebenen Formel nachgerechnet (Abschnitt „Belege“). Was auch nach dem Bau nicht bestimmt ist, steht im Abschnitt „Was der Bau rechnet“.

**So liest du es.** F1 bis F3 sind Wurzelfragen oder Zweifel, P5 ist ein Zweifel an einer Lesart, NR-52, NR-49 und NR-50 sind offene Fragen mit mehreren Antworten. Sie bekommen je eine Karte, sieben zusammen. Die übrigen kleinen Fragen P1 bis P14, die Folgerungen Z1 bis Z6 mit den wortgleichen Sätzen Z1.1 bis Z1.17 und der Wortlaut N1 bis N31 bekommen nur dann eine eigene Karte, wenn die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht, wenn entschiedene Texte einander widersprechen, oder wenn das zweifelhaft ist (ADR-0047 Satz 1 und 2). Was keine Karte bekommt, entscheidest du mit dem Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden dieser Punkte einzeln.

Die Beispiele laufen, wo nichts anderes steht, in einer Island mit `:tick 4`: vier Ticks in der Sekunde, `tick-dt` ist 0.25 s. Dann ist `:time 1.0` ein Schritt von 0.25 je Tick, und die Zahlen bleiben kurz. `t` zählt die Ticks ab 1, `(let [t (+ (prev t 0) 1)] …)`. Zahlen sind `Float` in binary32 (ADR-0017) und so geschrieben, wie das Modell sie zeigt. Die meisten Beispiele benutzen

```fuga
(defenum Look (Hell) (Dunkel))
(defenum Licht (Farbe (c Float)) (Schwarz))
```

und einen Wert, der im dritten Tick springt: `l` ist `(if (< t 3) (Hell) (Dunkel))`, `m` ist `(if (< t 3) (Farbe 0.8) (Schwarz))`.

**Zusagen.** ZS-10 (Noch einmal gleich) hält unter jeder Empfehlung: Was `xfade`, der Operator hinter `:time`, `retain` und `every` geben, hängt nur am Zustand davor, an `tick-dt` und an den Werten des Ticks. Unter F2 A rechnet `lerp` auf der CPU auf das Bit nach NUM-11; auf der GPU gilt, was das Paket Raster für eine Rechnung mit `Float` sagt (seine Annahme AN-03). ZS-19 (Nie im selben Tick) berührt das Paket nicht. Die fünf Gesetze (ADR-0049, `proposed`) umhüllen ein ganzes Programm; ein Hinweis ist kein Fehler, und unter Antwort 1 von NR-49 und NR-50 bleiben ZS-20 („gibt `(every-when true p)` dieselben Werte und Fehler wie `p`“) und ZS-21 stehen. Ob Antwort 4 von NR-50 ZS-20 trifft, hängt daran, ob Namen wie `now`, ein Control oder ein Trigger als Namen von außerhalb zählen; NR-50 sagt es nicht, und ich habe keinen Fall gefunden, der es zeigt. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Antwort A und B von Karte 4 ändern aber das Beispiel der entschiedenen Regel [[EACH-19]], dessen Halt am Kasten `library` die versiegelte ADR-0052 festhält; ADR-0052 bleibt, wie es ist, und die Entscheidung dieses Pakets nennt das geänderte Beispiel. Antwort 3 von NR-49 und NR-50 änderte entschiedenen Text (E4, E14). Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen, die Konflikte und die Zweifel (ADR-0047 Satz 1 und 2). Dazu gehören die drei offenen Fragen, die Issue #133 diesem Paket gab: Kein Text beantwortet sie, und wer eine Antwort wählt, entscheidet, was kein Text sagt; NR-52 ist außerdem eine Wurzel, weil an ihrer Antwort hängt, ob `every` Zustand im Schlag hat und was NR-49 trifft. Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Was `xfade` als Gewichte bekommt | Wurzel: trägt P1 bis P11 und N1 bis N20 | W9 Regel 3: „`xfade` blendet nach Gewichten, die es bekommt, und hat keine eigene Uhr.“ und „der Payload eines ausblendenden Zweigs wird gehalten“; kern 1.2: „`(xfade gewichte (Muster k) …)`“; W9 Regel 2: „Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle“; K3 |
| 2 | F2 Was `lerp` auf `Float` rechnet | Wurzel (welche Bits) und Konflikt: Das Paket Typen gibt `Lerp` an die Bibliothek (NM) | kern 2 Nr. 6: „`(instance Lerp Float (lerp [a b w] …))`“, der Körper ausgelassen; W9 Regel 3: „das Ergebnis ist das gewichtete Mittel (`Lerp`)“; NUM-11 |
| 3 | P5 Was der Operator hinter `:time` speichert | Zweifel: zwei Lesarten eines entschiedenen Satzes mit verschiedenen Werten, sobald eine Blende unterbrochen wird | W9 Regel 3: „(jedes Gewicht läuft mit 1/t auf 1, wenn gewählt, sonst auf 0; normiert)“ |
| 4 | F3 Was `retain` liefert | Zweifel und Konflikt: Das Paket Sammlungen gab `retain` an NM, kern 8 Nr. 4 steht hier; A und B ändern das geschützte Beispiel der entschiedenen Regel [[EACH-19]], dessen Halt die versiegelte ADR-0052 festhält | kern 8 Nr. 4: „Elemente einer Menge blenden über `retain` (E3).“; E3: „Ausblenden über Bibliotheks-Operator `retain`.“; [[EACH-19]] mit ADR-0052; NF Schritt 1 Nr. 7: „eine Bibliothek, die dafür etwas beiträgt, liefert Daten (wie `retain`)“ |
| 5 | NR-52 Was `pulse-every` zählt | offene Frage und Wurzel: Antwort 1 gibt `pulse-every` Zustand, und daran hängt, was NR-49 trifft | kern 1.2: „`(every n k)` \| `(every-when (pulse-every n) k)`“; E14 |
| 6 | NR-49 Ein gezählter Schlag im Körper eines `reset-when` | offene Frage; Antwort 3 änderte E4 | kern 4.3 ([[RESET-02]]); [[EVERY-06]] |
| 7 | NR-50 Ein `reset-when` im Körper eines `every-when` | offene Frage; Antwort 3 änderte E14 und [[IF-02]] | E14: „Kurze Pulse zwischen zwei Läufen sind innen nicht sichtbar.“; kern 4.4 Nr. 3 |

Ohne Karte bleiben P1 bis P4 und P6 bis P14, die Folgerungen und der übrige Wortlaut: Sie folgen entschiedenem Text, oder sie ergänzen ihn, wo keiner spricht, ohne etwas Entschiedenes zu ändern; wo das eine Lesart ist, steht es dabei. Wo kein Text spricht und auch keine Lesart trägt, halte ich an einer Frage an: NR-88 (was `n` in `(every n k)` sein darf) und NR-91 (was ein Name als ganzes Muster eines Zweigs von `xfade` bindet).

## Was schon gilt

| Satz | Quelle | im Korpus |
| --- | --- | --- |
| Ein Übergang gehört dem, der ihn auslöst; still blendet nichts, außer dem Ton über einen Block. Kein stiller Morph | W9 Regel 1 und 5, kern 8 Nr. 1 und 5 | |
| `xfade` blendet nach Gewichten, die es bekommt, und hat keine eigene Uhr; ein Zweig rechnet, solange sein Gewicht über 0 liegt; das Ergebnis ist das gewichtete Mittel (`Lerp`); der Payload eines ausblendenden Zweigs wird gehalten; `:inactive :freeze` (Standard) oder `:reset`; Umschreibung auf `if` pro Zweig und `lerp` | W9 Regel 3, kern 8 Nr. 2, kern 1.2 | `07-szenen`, `projekt/show.fuga` |
| `:time t` ist die Kurzform für einen Operator der Bibliothek mit Zustand, der aus einem springenden Wert Gewichte macht; er „trägt Zellen wie jeder Operator der Bibliothek mit Zustand“ | W9 Regel 3, kern 1.2, `nd-abschluss.md` (E16 Regel 1) | `07-szenen`, `projekt/show.fuga` (`:time 3.0`) |
| Gewichte kommen von der Show-Engine (ein Enum-Control im Übergang, Vorgabe an NK) oder aus dem Programm | kern 8 Nr. 3, W9 Regel 2 | SZ-01 |
| `:inactive :reset` steht für `(reset-when (entered?) k)`; eine Region mit Reset beim Eintritt darf nach dem Verlassen ihren Speicher freigeben | kern 1.2, E3, NF Schritt 3 (Z7 der Prüfung: „ein Zweig mit Reset beim Eintritt darf beides nach dem Verlassen freigeben (E3)“) | |
| Auswahl ohne Blende ist `match`, mit Blende `xfade`; gehalten wird ein Enum, gewählt mit `match` oder `xfade` | K3 (kern 10.2), NF Schritt 1 (durchgespielte Fälle) | |
| Elemente einer Menge blenden über `retain`; `retain` liefert Daten, eine Liste, und das Programm trägt den Zustand mit `for-each … :key` | kern 8 Nr. 4, E3, kern 4.5 Nr. 2 ([[EACH-19]]), NF Schritt 1 Befund 5 und Nr. 7 | `03-foyer`, SZ-03 |
| Stellen werden am umgeschriebenen Baum gebildet | `nd-abschluss.md` (E16, E20) | |
| Methoden von Interfaces sind rein und umgebungsfrei, auch `Lerp` in `xfade` | kern 3 Nr. 3 | |
| `(every n k)` steht für `(every-when (pulse-every n) k)`; die Bibliothek hat `(pulse-every n :phase k)` | kern 1.2, E14 | `18-klang` |
| `if`, `match` und `hold-when` sind Pause (die Zeit steht); `every-when` sind gröbere Schritte (die Zeit läuft als Summe weiter) | kern 7 Nr. 10, E14 | |
| Fehlerfall „`xfade` ohne `Lerp`“ fehlt im Fehlerkorpus | kern 10.4 | |

## Wurzelfragen und Zweifel

### F1 Was `xfade` als Gewichte bekommt (Karte 1)

**Empfehlung.** A: Das erste Argument von `xfade` sind Gewichte über ein Enum: je Fall höchstens ein Eintrag, mit einem Wert dieses Falls samt Payload und einem Gewicht über 0. Ein bloßer Wert des Enums zählt als Gewicht 1 auf seinem Fall; dann wählt `xfade` hart wie ein `match`. Den Payload eines ausblendenden Zweigs hält, wer die Gewichte macht: Der Operator hinter `:time` hält je Fall den letzten Wert, den er von diesem Fall bekam. `xfade` selbst hat keinen Zustand.

**Warum es offen ist.** W9 Regel 3 sagt, dass `xfade` nach Gewichten blendet, „die es bekommt“, und dass „der Payload eines ausblendenden Zweigs“ gehalten wird, aber nicht, wer ihn hält und wie Gewichte aussehen. Gewichte sind mehr als Zahlen: Blendet `(Farbe 0.8)` in `(Schwarz)`, braucht der Zweig `((Farbe c) c)` noch ein `c`, obwohl der Wert schon `(Schwarz)` ist. Die Umschreibung in kern 1.2 hat keine Zelle („ein `if` pro Zweig (läuft bei Gewicht über 0) und das gewichtete Mittel über `lerp`“), Zellen nennt `nd-abschluss.md` nur für die Kurzform: „`xfade … :time` trägt Zellen wie jeder Operator der Bibliothek mit Zustand“. Und W9 Regel 2 lässt ein Enum-Control „die Gewichte seiner Fälle“ liefern. Ob ein bloßer Wert des Enums als Gewicht zählt, sagt kein Text. K3 sagt: „Auswahl ohne Blende ist `match`, mit Blende `xfade`.“ NF Schritt 1 nennt unter den durchgespielten Fällen aber: „Gehalten wird ein Enum, gewählt mit `match` oder `xfade`“. SZ-01 schreibt `(xfade (control szene) :inactive :freeze …)` ohne `:time` und will einen „Drop mit 2 s Blende“; die Dauer setzt dort der Cue mit `:fade 2.0` am Enum-Control, dessen Gewichte nach W9 Regel 2 die Show-Engine liefert (NK). Dass SZ-01 den Übergang als hartes `if` rechnet, ist nur die Vereinfachung, mit der es durch das Modell lief.

**Antworten.**

- **A** (Empfehlung) Gewichte je Fall mit Wert und Payload; ein bloßer Wert des Enums ist Gewicht 1 auf seinem Fall; wer die Gewichte macht, hält den Payload; `xfade` ohne Zustand.
- **B** Wie A, aber `xfade` nimmt nur Gewichte. Ein bloßer Wert des Enums ist `E-TYP-09`; wer hart wählen will, schreibt `match` (K3). In diesem Paket bekommt `xfade` dann Gewichte nur von `:time`.
- **C** Gewichte sind nur Zahlen je Fall. `xfade` nimmt den Wert des Enums und hält selbst je Fall den letzten Payload in einer eigenen Zelle; ohne Gewichte wählt der Wert hart. `xfade` hat dann immer Zustand, auch ohne `:time`. Das ginge über die Umschreibung in kern 1.2 hinaus, die keine Zelle hat, und bräuchte eine neue Entscheidung.

**Beispiele.** In einer Island mit `:tick 4`, Werte der Ticks 1 bis 6.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(xfade l :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25))` | 1.0, 1.0, 0.8125, 0.625, 0.4375, 0.25 | ebenso | ebenso |
| `(xfade l ((Hell) 1.0) ((Dunkel) 0.25))` | 1.0, 1.0, 0.25, 0.25, 0.25, 0.25: hart wie ein `match` | `E-TYP-09`: ein `Look` sind keine Gewichte | wie A |
| `(let [f (fn [x] (xfade x ((Hell) 1.0) ((Dunkel) 0.25)))] (f l))` | wie die Zeile davor: Ohne `:time` hat `xfade` keinen Zustand und darf in einem `fn` stehen | `E-TYP-09` | `E-REIN-01`: ein `fn` hat keinen eigenen Zustand ([[FN-02]]) |
| `(xfade m :time 1.0 ((Farbe c) c) ((Schwarz) 0.0))` | 0.800000011920929, 0.800000011920929, 0.6000000238418579, 0.4000000059604645, 0.20000000298023224, 0.0: `c` bleibt 0.8, gehalten vom Operator hinter `:time` | ebenso | dieselben Werte; `c` hält `xfade` |

Die Werte der ersten Zeile: Im dritten Tick springt `l` auf `(Dunkel)`, und dessen Gewicht steigt um 0.25, das von `(Hell)` fällt um 0.25. Gemischt mit `lerp` nach F2 A: 0.75 · 1.0 + 0.25 · 0.25 = 0.8125; dann 0.625 und 0.4375; im sechsten Tick hat `(Hell)` das Gewicht 0 und rechnet nicht mehr. Die Zahlen der vierten Zeile sind 0.8 in binary32 mal 0.75, 0.5 und 0.25.

**Gründe.** A hält sich an die Umschreibung in kern 1.2: `xfade` ohne `:time` ist ein `if` pro Zweig und `lerp`, ohne Zelle, und die Zellen liegen dort, wo `nd-abschluss.md` sie nennt, beim Operator hinter `:time`. Dass ein Enum-Control „die Gewichte seiner Fälle“ liefert und dass die Lesart als einfacher Wert „springt“ (W9 Regel 2), passt zu Gewichten je Fall; dass ein bloßer Wert hart wählt, passt zum Enum, das NF Schritt 1 mit `xfade` wählen lässt. Wer Gewichte macht, kennt die Werte der Fälle; den Payload dort zu halten, braucht keine zweite Zelle.

**Gegenposition.** B nimmt K3 wörtlich: Ohne Blende ist es `match`, und ein `xfade`, das nie blendet, ist ein Versehen. Dafür hielte SZ-01, bis NK sagt, wie ein Control Gewichte gibt, und wer heute ein `match` schreibt, müsste es für eine Blende umschreiben. C ist am nächsten an dem, was viele Werkzeuge tun (die Blende hält ihre Eingänge), aber `xfade` hätte dann Zustand, wo die Umschreibung keinen hat, und dürfte in keinem `fn` stehen.

**Folgen.** Unter A: N1 bis N3; ein Zweig ohne passenden Eintrag rechnet nicht (P2); `xfade` ohne `:time` und mit `:inactive :freeze` darf in einem `fn` stehen (Z5). SZ-01 schnitte unter A hart, solange `(control szene)` ein bloßer Wert ist, und blendete erst, wenn NK sagt, wie ein Control Gewichte gibt; heute hält das Modell schon an `(control szene)`. Unter B fällt N2 weg, und SZ-01 ist ein Fehler, bis NK das sagt. Unter C: `xfade` hat immer Zustand ([[PURE-02]] zählt es wie einen Operator mit Zustand), N3 sagt das Gegenteil, und ein `reset-when` um ein `xfade` ließe auch den gehaltenen Payload neu beginnen.

### F2 Was `lerp` auf `Float` rechnet (Karte 2)

**Empfehlung.** A: Das Paket bringt das Interface `Lerp` aus kern 2 Nr. 6 mit einer Instanz für `Float`, und `(lerp a b w)` ist `(1 − w) · a + w · b` in binary32: erst `1 − w`, dann die beiden Produkte, dann ihre Summe, jeder Schritt nach NUM-11 gerundet. Instanzen für andere Typen bringt die Bibliothek (NM).

**Warum es offen ist.** `xfade` „braucht `Lerp`“ (kern 8 Nr. 2), und das Mittel geht „über `lerp`“ (kern 1.2). kern 2 Nr. 6 schreibt die Instanz für `Float` hin, lässt aber ihren Körper aus: „`(instance Lerp Float (lerp [a b w] …))`“. Zwei Formeln sind üblich, und sie geben verschiedene Bits. Dazu kommt ein Konflikt zwischen Paketen: Das Paket Typen (Pull Request 191, seine Karten am 14.12.2026 entschieden) gibt unter „Nicht in diesem Paket“ `Lerp` an NM, Kasten `library`. Ohne eine Instanz für `Float` rechnet das Modell keinen Übergang.

**Antworten.**

- **A** (Empfehlung) `(1 − w) · a + w · b`. So schreibt WGSL `mix`: „Returns the linear blend of `e1` and `e2` (e.g. `e1 * (T(1) - e3) + e2 * e3`).“ Bei w = 0 ist das Ergebnis genau `a`, bei w = 1 genau `b`.
- **B** `a + (b − a) · w`. So schreiben es `korpus/08-smooth.fuga` (`(instance Lerp Float (lerp [a b w] (+ a (* (- b a) w))))`) und die Beispiele von PURE-15 und PURE-22. Bei `a` gleich `b` ist das Ergebnis genau `a`; bei w = 1 kann es neben `b` liegen.
- **C** `Lerp` bleibt bei NM, wie das Paket Typen es gibt. Jedes `xfade` hält am Kasten `library`, bis NM eine Instanz bringt; das Paket rechnet dann keinen Übergang.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(lerp 0.7 0.1 0.25)` | 0.5499999523162842 | 0.550000011920929 | nicht bestimmt (`library`) |
| `(lerp 0.7 0.1 1.0)` | 0.10000000149011612, genau `b` | 0.10000002384185791 | nicht bestimmt |
| `(lerp 100000000.0 1.0 1.0)` | 1.0 | 0.0 | nicht bestimmt |
| `(lerp 0.1 0.1 0.1)` | 0.09999999403953552 | 0.10000000149011612, genau `a` | nicht bestimmt |
| `(lerp 0.2 0.6 0.1)` | 0.23999999463558197 | 0.24000000953674316 | nicht bestimmt |
| `(xfade l :time 1.0 ((Hell) 0.7) ((Dunkel) 0.1))`, Ticks 1 bis 6 | 0.699999988079071, 0.699999988079071, 0.5499999523162842, 0.4000000059604645, 0.25, 0.10000000149011612 | dasselbe, nur im dritten Tick 0.550000011920929 | nicht bestimmt |
| `(xfade m :time 1.0 ((Farbe c) c) ((Schwarz) 0.0))`, Ticks 1 bis 6 | wie unter F1 | dasselbe, nur im fünften Tick 0.19999998807907104 statt 0.20000000298023224 | nicht bestimmt |
| `(xfade l :time 0.05 ((Hell) 1.0) ((Dunkel) 0.25))` in `main` mit 60 Ticks in der Sekunde, Ticks 1 bis 6 | 1.0, 1.0, 0.7499999403953552, 0.5, 0.25, 0.25 | dasselbe, nur im dritten Tick 0.75 | nicht bestimmt |

Jede Zahl der Tabelle habe ich mit `spec.py run` an der ausgeschriebenen Formel nachgerechnet, etwa `(+ (* (- 1.0 0.25) 0.7) (* 0.25 0.1))` für A und `(+ 0.7 (* (- 0.1 0.7) 0.25))` für B. In `main` ist `tick-dt` 1/60 s, in binary32 0.01666666753590107; geteilt durch 0.05 ist der Schritt 0.3333333432674408.

Am Ende einer Blende rechnet `xfade` kein `lerp` bei w = 1: Hat ein Zweig das Gewicht 0, läuft er nicht, und der übrige gibt seinen Wert unverändert. Den Unterschied bei w = 1 sieht nur, wer `lerp` selbst ruft.

**Gründe.** A ist die Form von WGSL `mix`: Rechnet die Engine `lerp` auf der GPU mit `mix`, weicht sie davon nur so weit ab, wie WGSL für `mix` zulässt, und daran misst das Paket Raster die GPU (dort Karte 1, A). Wer `lerp` selbst ruft, bekommt bei w = 1 genau `b`, etwa wenn ein Wert sein Ziel erreicht. Und `xfade` rechnet etwas: Ohne eine Instanz für `Float` gäbe das Paket keinem Übergang einen Wert. Für `xfade` selbst macht w = 1 keinen Unterschied (oben).

**Gegenposition.** B ist die Formel des Korpus und genau, wo beide Zweige denselben Wert haben: Zwei Szenen mit derselben Helligkeit 0.1 ergäben unter B bei jedem Gewicht 0.1, unter A bei w = 0.1 0.09999999403953552, knapp unter beiden Werten. A kann so ein Ergebnis außerhalb von `a` und `b` geben, auch bei verschiedenen Nachbarn (a = 0.10000000149011612, b = 0.10000000894069672, w = 0.1); B blieb in der Durchsicht bei jedem geprüften w unter 1 zwischen ihnen. C hält die Grenze, die das Paket Typen gezogen hat, und überlässt die Bibliothek der Bibliothek.

**Folgen.** Unter A und B: N4 und N5; die Beispiele von PURE-15, PURE-22 und TYPE-05, die ein eigenes `Lerp` definieren, behandelt das Paket Typen (ein Name der Bibliothek, den das Programm noch einmal definiert, Kasten `type-names`); das Paket ändert an ihnen nichts. Der Fehlerfall „`xfade` ohne `Lerp`“ (kern 10.4) wird `E-TYP-12` (P9). Unter C: kein N4 und N5, jedes Beispiel dieses Pakets mit `xfade` hält an `library`, und die Regeln zu `xfade` haben nur Beispiele mit Fehlern.

### F3 Was `retain` liefert (Karte 4)

**Empfehlung.** A: Das Paket bringt `retain` in der Form des Korpus: `(retain xs :key f :for t)` liefert eine Liste, deren Elemente die Felder `value` und `alive` haben. Die Elemente von `xs` stehen darin mit `alive` wahr; ein Element, dessen Schlüssel fehlt, bleibt mit seinem letzten Wert und `alive` falsch, solange es kürzer als t Sekunden fehlt; gezählt wird `tick-dt` ab dem ersten Tick, in dem es fehlt, diesen eingeschlossen. Die Blende schreibt das Programm selbst, wie `03-foyer`.

**Warum es offen ist.** kern 8 Nr. 4 sagt „Elemente einer Menge blenden über `retain` (E3).“, E3 „Ausblenden über Bibliotheks-Operator `retain`.“, und der Satz steht als [[EACH-19]] in 48-for-each. Was `retain` liefert, sagt kein entschiedener Text. NF Schritt 1 sagt, dass es Daten liefert: Befund 5 „`retain` in `03` gibt eine Liste zurück, und `(for-each [r seen :key r.value.id] …)` trägt den Zustand“, und Nr. 7 „eine Bibliothek, die dafür etwas beiträgt, liefert Daten (wie `retain`)“. `03-foyer` schreibt dazu: „Es liefert (List (Retained Body)) mit .value und .alive.“ Das Paket Sammlungen hat `retain` mit den anderen Operatoren auf Listen an NM gegeben, und [[EACH-19]] sagt dazu: „was er genau tut, gehört mit den anderen Operatoren auf Listen zu NM“. SZ-03 schreibt `(retain (port koerper bodies) :key (fn [b] b.id) :for 0.5)` und liest danach `b.id` und `b.hand`, als wären es die Elemente selbst.

**Antworten.**

- **A** (Empfehlung) Die Form des Korpus, mit `value` und `alive`.
- **B** Wie A, dazu ein Feld `weight`: 1, solange das Element da ist; fehlt es, fällt `weight` in jedem Tick um die Zeit von `tick-dt` in Sekunden geteilt durch t, und bei 0 fällt das Element weg. Kommt es wieder, springt `weight` auf 1. Das Programm kann damit blenden, ohne selbst Zustand zu halten.
- **C** `retain` bleibt bei NM, wie das Paket Sammlungen es gab; das Paket bringt nur kern 8 Nr. 4 als Regel, und deren Beispiele halten am Kasten `library`.

**Beispiele.** `(retain xs :key (fn [x] x) :for 1.0)` in einer Island mit `:tick 4`; `xs` ist in den Ticks 1 und 2 `[1 2]`, in den Ticks 3 bis 5 `[2]` und im Tick 6 `[2 1]`. Die Liste nennt die Werte, `alive` und unter B `weight` in derselben Folge.

| Tick | `xs` | A: `value`, `alive` | B: dazu `weight` | C |
| --- | --- | --- | --- | --- |
| 1, 2 | `[1 2]` | `[1 2]`, `[true true]` | `[1.0 1.0]` | nicht bestimmt (`library`) |
| 3 | `[2]` | `[2 1]`, `[true false]` | `[1.0 0.75]` | nicht bestimmt |
| 4 | `[2]` | `[2 1]`, `[true false]` | `[1.0 0.5]` | nicht bestimmt |
| 5 | `[2]` | `[2 1]`, `[true false]` | `[1.0 0.25]` | nicht bestimmt |
| 6 | `[2 1]` | `[2 1]`, `[true true]`: die 1 war nie weg, ihr Zustand in einem `for-each … :key` bleibt | `[1.0 1.0]` | nicht bestimmt |

Fehlte die 1 vom dritten Tick an weiter, fiele sie unter A und B im sechsten Tick weg: Mit den Ticks 3 bis 6 fehlt sie eine Sekunde, nicht mehr kürzer als t, und unter B hat `weight` dort 0. Ein Programm wie `03-foyer`, das mit `alive` blendet:

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(for-each [r (retain xs :key (fn [x] x) :for 1.0) :key r.value] (if r.alive 1.0 0.5))` | Tick 3: `[1.0 0.5]` | ebenso | nicht bestimmt |
| `(for-each [r (retain xs :key (fn [x] x) :for 1.0) :key r.value] r.weight)` | Tick 3: `E-TYP-11`, das Feld `weight` gibt es nicht | Tick 3: `[1.0 0.75]` | nicht bestimmt |
| `(for-each [x (retain [1 2 3] (fn [x] (< 1 x)))] (prev x 0))`, das Beispiel von [[EACH-19]] | `E-AUFRUF-01`: ein zweites Argument, das `retain` nicht nimmt, und `:key` und `:for` fehlen; das Beispiel bekommt die Form des Korpus | ebenso | nicht bestimmt (`library`), wie heute |

**Gründe.** kern 8 Nr. 4 steht in diesem Paket, und eine Regel, deren Beispiele alle an `library` halten, zeigt nichts. A nimmt, was der Korpus und NF Schritt 1 schon sagen, und erfindet nichts dazu; die Blende über `alive` schreibt das Programm, wie `03-foyer` mit `approach`. Ein Feld mehr lässt sich später noch geben, eines weniger nicht.

**Gegenposition.** B blendet ohne eigenen Zustand im Programm und nimmt „blenden“ in kern 8 Nr. 4 wörtlicher; dafür legt es eine Kurve fest, die W9 für Gewichte an NM gibt („Verlauf des Gewichts“). C hält die Grenze, die das Paket Sammlungen gezogen hat.

**Folgen.** Unter A: N21 bis N25, N31 und P13; das Beispiel von [[EACH-19]] bekommt die Form des Korpus, `(for-each [r (retain [1 2 3] :key (fn [x] x) :for 1.0) :key r.value] (prev r.value 0))`, und die Entscheidung nennt es als geändertes Beispiel einer entschiedenen Regel, und SZ-03 liest `b.value.id` und `b.value.hand` statt `b.id` und `b.hand` (unter A und B ist `b.id` dort `E-TYP-11`). Unter B kommt N26 dazu. Unter C bleibt [[EACH-19]], wie es ist, und kern 8 Nr. 4 wird eine Regel mit Beispielen, die an `library` halten.

## Offene Fragen mit Karte

Die drei Fragen stehen mit ihren Programmen, Werten und Antworten in `docs/spec/`; hier steht, was die Karte zeigt.

### NR-52 Was `pulse-every` zählt (Karte 5)

**Empfehlung.** Antwort 1 der Frage: `pulse-every` zählt die Aktivierungen seines Kontexts und hat damit Zustand. Das Paket baut dazu `(every n k)` als Umschreibung und `(pulse-every n)` ohne `:phase`: wahr bei der ersten Aktivierung seines Kontexts und dann bei jeder n-ten danach (P11).

**Warum es offen ist.** kern 1.2 und E14 nennen nur die Umschreibung; N18.6, aus dem `every` kam, war ein Vorschlag („Aktivierung jedes n-te Mal, dazwischen haelt der Wert“). Die Frage hat zwei Antworten.

**Beispiele.** Ohne Island, ein Tick je Aktivierung. Antwort 2 sagt nicht, in welchen Ticks der Schlag fällt; die Spalte nimmt die Ticks 1, 3, 5 und so fort, wie Antwort 1 auf oberster Ebene.

| Programm | Antwort 1 | Antwort 2 |
| --- | --- | --- |
| `(let [t (+ (prev t 0) 1)] (every 2 t))`, Ticks 1 bis 6 | 1, 1, 3, 3, 5, 5 | ebenso: Auf oberster Ebene läuft der Kontext in jedem Tick |
| `(let [t (+ (prev t 0) 1)] (reset-when (= t 4) (every 2 t)))`, Ticks 1 bis 6 | 1, 1, 3, 4, 4, 6: Der Cue lässt den Schlag von vorn zählen | 1, 1, 3, 4, 5, 5: Der Schlag bleibt bei den Ticks 1, 3, 5; im vierten Tick läuft der Körper, weil die Aktivierung nach dem Reset die erste ist ([[EVERY-06]]) |
| `(let [t (+ (prev t 0) 1)] (every-when (= (mod t 2) 0) (every 2 t)))`, Ticks 1 bis 8 | 1, 1, 1, 4, 4, 4, 4, 8: `(every 2 …)` teilt die Läufe des äußeren Körpers (Ticks 1, 2, 4, 6, 8) und läuft bei 1, 4 und 8 | 1, 1, 1, 1, 1, 1, 1, 1: Der äußere Körper läuft nur in geraden Ticks, der Schlag fällt nur in ungeraden, und nach der ersten Aktivierung läuft der innere Körper nie wieder |

**Gründe, Gegenposition, Folgen.** Wie in [[NR-52]]: N18.6 meint Antwort 1, und nur mit ihr teilt `(every n k)` im Körper eines langsameren Kontexts dessen Läufe. Unter Antwort 1 gilt, was NR-49 beantwortet, auch für `(every n k)` im Körper eines `reset-when`; deshalb kommt NR-52 vor NR-49. Unter Antwort 2 hat `pulse-every` keinen Zustand und liest den Tick seiner Island; dafür bräuchte das Modell die Nummer des Ticks einer Island als Wert, die kein Satz nennt. Das Paket Islands gibt `every` und `pulse-every` an NM (Pull Request 165, „Nicht in diesem Paket“); dieses Paket nimmt davon nur, was die Antwort braucht (siehe „Überschneidungen“).

### NR-49 Ein gezählter Schlag im Körper eines `reset-when` (Karte 6)

**Empfehlung.** Antwort 1 der Frage: kern 4.3 bleibt, und `check` gibt den Hinweis `W-HINWEIS-13`, wenn ein `every-when` im Körper eines `reset-when`, auch in einem Operator, den der Körper aufruft, in seiner Bedingung Zustand dieses Körpers liest, selbst oder über einen Namen. Unter NR-52 Antwort 1 gilt das auch für `(every n k)`.

**Beispiele.** Aus [[NR-49]]: `schlag` zählt in einem `defop` die Ticks, `schritt` die Schritte, der Cue fällt in den sechsten Tick.

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| das erste Programm von [[NR-49]], `(reset-when cue (every-when (schlag 2) (schritt)))` | 1, 2, 2, 3, 3, 1, 2, 2 mit `W-HINWEIS-13` | 1, 2, 2, 3, 3, 1, 2, 2 | 1, 2, 2, 3, 3, 1, 1, 2: Der Schlag zählt durch |
| `schlag` außen gebunden, `puls (schlag 2)` vor dem `reset-when` | 1, 2, 2, 3, 3, 1, 1, 2 ohne Hinweis | ebenso | ebenso |
| `(let [t (+ (prev t 0) 1)] (reset-when (= t 6) (every 2 t)))`, Ticks 1 bis 8 | unter NR-52 Antwort 1: 1, 1, 3, 3, 5, 6, 6, 8 mit `W-HINWEIS-13` | 1, 1, 3, 3, 5, 6, 6, 8 | 1, 1, 3, 3, 5, 6, 7, 7: Der Schlag zählt durch |
| `(xfade s :inactive :reset ((A) (every 2 u)) ((B) 0.0))` mit `s` wie unter P7 und `u` einem Zähler in `Float` außen, Ticks 1 bis 6 | unter NR-52 Antwort 1: 1.0, 1.0, 0.0, 0.0, 5.0, 5.0 mit `W-HINWEIS-13`, obwohl der Schlag hier mit dem Eintritt von vorn beginnen soll | 1.0, 1.0, 0.0, 0.0, 5.0, 5.0 | ebenso |

**Gründe, Gegenposition, Folgen.** Wie in [[NR-49]]. Die letzte Zeile zeigt, was der Hinweis unter Antwort 1 kostet: Jedes `(every n k)` in einem Zweig mit `:inactive :reset` bekommt ihn. Antwort 3 änderte entschiedenen Text (E4: „aller Zustand im Körper“). Unter Antwort 1 und 2 hält das Modell nicht mehr an dieser Stelle; die Beispiele in [[NR-49]] mit `open=NR-49` bekommen ihre Werte, unter Antwort 1 dazu den Hinweis.

### NR-50 Ein `reset-when` im Körper eines `every-when` (Karte 7)

**Empfehlung.** Antwort 1 der Frage: E14 bleibt, und `check` gibt den Hinweis `W-HINWEIS-14`, wenn die Bedingung eines `reset-when` im Körper eines `every-when` einen Namen von außerhalb dieses Körpers liest, so wie E14 einen Hinweis für `history` und `delay` auf einem äußeren Namen gibt.

**Beispiele.** Aus [[NR-50]]: ein Zähler im Körper eines `every-when`, der in den geraden Ticks läuft, und ein Cue im dritten Tick.

| Programm | Antwort 1 | Antwort 2 | Antwort 3 | Antwort 4 |
| --- | --- | --- | --- | --- |
| das erste Programm von [[NR-50]], `(every-when (= (mod t 2) 0) (reset-when (= t 3) (zaehler)))` | 1, 2, 2, 3, 3, 4, 4, 5 mit `W-HINWEIS-14` | 1, 2, 2, 3, 3, 4, 4, 5 | 1, 2, 2, 1, 1, 2, 2, 3: Der Cue gilt bis zum nächsten Lauf | `E-TAKT-03` |
| das `reset-when` um das `every-when` | 1, 2, 1, 2, 2, 3, 3, 4 ohne Hinweis | ebenso | ebenso | ebenso |
| `(every-when true (reset-when (= t 3) (zaehler)))` | 1, 2, 1, 2, 3, 4, 5, 6 mit `W-HINWEIS-14`, obwohl nichts verloren geht | 1, 2, 1, 2, 3, 4, 5, 6 | ebenso, ohne Hinweis | `E-TAKT-03` |

**Gründe, Gegenposition, Folgen.** Wie in [[NR-50]]. Antwort 3 änderte E14 und [[IF-02]]. Unter Antwort 1 trifft der Hinweis auch `(every-when true …)`, wo nichts verloren geht; das kostet ihn, wie die Frage sagt. ZS-20 umhüllt ein ganzes Programm, in dem dann auch `t` gebunden ist; ob Antwort 4 das Gesetz trifft, hängt daran, ob Namen wie `now`, ein Control oder ein Trigger als Namen von außerhalb zählen, und das sagt NR-50 nicht. Unter Antwort 1 und 2 hält das Modell nicht mehr an dieser Stelle.

## Kleine Fragen

Alle ohne Karte außer P5 (Karte 3). Wo eine Antwort eine Lesart ist, steht es dabei.

| Nr | Frage | Empfehlung |
| --- | --- | --- |
| P1 | Wie wird das gewichtete Mittel bei mehr als zwei Zweigen gerechnet? | in der Folge der Zweige im Text, mit `lerp` und der Summe der Gewichte bis hierher (Lesart) |
| P2 | Welche Zweige trifft ein Eintrag der Gewichte? | den ersten, dessen Muster seinen Wert trifft; das Gewicht eines Zweigs ist die Summe seiner Einträge; was ein Name als ganzes Muster bindet, fragt NR-91 |
| P3 | Ein Fall ohne Zweig | ein Loch wie bei `match`: kein Wert, solange er ein Gewicht über 0 hat |
| P4 | Was rechnet der Operator hinter `:time`? | Start mit Gewicht 1, Schritt `tick-dt` durch t, schon im Tick des Wechsels, zwischen 0 und 1, bei 0 weg, geteilt durch die Summe (zum Teil Lesart) |
| P5 | Was speichert er: die Gewichte vor oder nach dem Teilen durch die Summe? | Karte 3; Empfehlung: vor dem Teilen |
| P6 | Ändert sich nur der Payload | springt der Wert, ohne Blende |
| P7 | `:inactive` | `:freeze` ohne Angabe, `:reset` umgeschrieben auf `(reset-when (entered?) k)`, sonst `E-FORM-03` |
| P8 | Gestalt eines `xfade` | Gewichte, dann `:time` und `:inactive` je höchstens einmal, dann mindestens ein Zweig |
| P9 | Typen | Zweige wie bei `match`; ihr Typ braucht `Lerp`, sonst `E-TYP-12` („`xfade` ohne `Lerp`“) |
| P10 | Zustand und Reinheit | ohne `:time` kein Zustand, mit `:time` die Zellen des Operators |
| P11 | `every` und `pulse-every` im Einzelnen | `n` eine ganze Zahl im Text, mindestens 1, sonst hält das Modell an NR-88 |
| P12 | Wirkungen in zwei Zweigen, die zugleich laufen | Das Modell hält am Kasten `show-engine` (Vorgabe von W9 an NK) |
| P13 | `retain` im Einzelnen (unter F3 A oder B) | Folge, Schlüssel und doppelte Schlüssel wie bei `for-each`, Pflichtangaben, Zustand |
| P14 | `xfade`, `retain` und `every` in einem GPU-Körper | dort, wo ihre Umschreibung oder ein Operator mit Zustand stehen darf |

### P1 Das gewichtete Mittel bei mehr als zwei Zweigen

**Empfehlung.** Das Mittel ist der Wert des ersten Zweigs, der läuft; für jeden weiteren Zweig, der läuft, in der Folge im Text, ist es `(lerp m v (/ g s))`, mit m dem Mittel bisher, v dem Wert und g dem Gewicht des Zweigs und s der Summe der Gewichte bis einschließlich dieses Zweigs. Das ist Σ g · v / Σ g; die Gewichte müssen sich dafür nicht zu 1 summieren.

**Warum ohne Karte.** W9 Regel 3 sagt „Umschreibung auf `if` pro Zweig und `lerp`“, und `lerp` mischt zwei Werte. Für drei Zweige braucht es eine Kette; die Folge im Text ist die einzige, die das Programm sieht, ohne den Typ zu kennen. Eine andere Folge gäbe in wenigen Fällen andere Bits; das Beispiel unten gibt in beiden Folgen dasselbe.

**Beispiel.** `(defenum Drei (A) (B) (C))`, der Wert ist `(A)` in den Ticks 1 und 2, `(B)` in 3 und 4, `(C)` ab 5; `(xfade d :time 1.0 ((A) 1.0) ((B) 2.0) ((C) 4.0))`. Im fünften Tick haben alle drei das Gewicht 1/3, in binary32 0.3333333432674408: zuerst `(lerp 1.0 2.0 0.5)` = 1.5, dann `(lerp 1.5 4.0 0.3333333432674408)` = 2.3333332538604736 (unter F2 B 2.3333334922790527). Mit den Zweigen in umgekehrter Folge ebenso 2.3333332538604736. Alle Werte stehen unter P5.

### P2 Welche Zweige ein Eintrag trifft

**Empfehlung.** Ein Eintrag der Gewichte gehört zum ersten Zweig, dessen Muster seinen Wert trifft, wie bei `match` ([[MATCH-03]]); das Gewicht eines Zweigs ist die Summe seiner Einträge, und ein Zweig ohne Eintrag läuft nicht. `_` als ganzes Muster trifft jeden Fall, den kein Zweig davor trifft. Was ein Name als ganzes Muster eines Zweigs bindet, fragt die neue Frage NR-91, und das Modell hält dort an.

**Warum ohne Karte.** Die Muster sind die von `match` (kern 2 Nr. 5, W10); dass ein Zweig mehrere Fälle sammelt, folgt aus „ein `if` pro Zweig“. Bei `match` bindet ein Name den ganzen Wert, auch als ganzes Muster ([[MATCH-02]], aus ADR-0036, Karte F4 A); bei `xfade` laufen mehrere Einträge zugleich in einen Zweig, der nur einmal läuft, und welchen ihrer Werte der Name dann bände, sagt kein Text. Ein Fehler machte eine Ausnahme von MATCH-02; deshalb eine Frage statt einer Wahl.

**Beispiel.** Mit `d` wie unter P1 und `(xfade d :time 1.0 ((A) 1.0) (_ 3.0))`: 1.0, 1.0, 1.5, 2.0, 2.3333332538604736, 3.0, 3.0. Im fünften Tick hat `_` die Gewichte von `(B)` und `(C)` zusammen. An `(xfade d :time 1.0 ((A) 1.0) (x 3.0))` hält das Modell an NR-91.

### P3 Ein Fall ohne Zweig

**Empfehlung.** Wie [[MATCH-06]] und [[MATCH-07]]: Ein `xfade` ohne Zweig für jeden Fall ist kein Fehler; die fehlenden Zweige sind Löcher. Hat ein Fall ohne Zweig in einem Tick ein Gewicht über 0, hat das `xfade` in diesem Tick keinen Wert, und `check` führt die fehlenden Fälle als unfertig.

**Beispiel.** `(xfade l :time 1.0 ((Hell) 1.0))`: 1.0, 1.0, dann kein Wert, solange `(Dunkel)` ein Gewicht hat.

### P4 Was der Operator hinter `:time` rechnet

**Empfehlung.** Im ersten Tick, in dem er läuft, gibt er dem Fall des Werts das Gewicht 1. Danach steigt in jedem Tick, in dem er läuft, das Gewicht des Falls, den der Wert hat, um s, und jedes andere fällt um s; s ist die Zeit von `tick-dt` in Sekunden, die nächste Zahl in binary32, geteilt durch t. Jedes Gewicht bleibt zwischen 0 und 1, ein Eintrag mit dem Gewicht 0 fällt weg, und die übrigen, geteilt durch ihre Summe in der Folge der Fälle im Enum, sind die Gewichte, die `xfade` bekommt. Ist t höchstens 0, springen die Gewichte: 1 auf dem Fall des Werts, kein anderer Eintrag. Er hält je Fall den letzten Wert, den er von diesem Fall bekam, mit seinem Payload (F1 A). t liest er in jedem Tick, in dem er läuft; ändert sich t, ändert sich der Schritt.

**Warum ohne Karte.** W9 Regel 3: „jedes Gewicht läuft mit 1/t auf 1, wenn gewählt, sonst auf 0; normiert“. Lesart sind vier Dinge, die der Satz nicht sagt: der Start mit dem Gewicht 1 (sonst hätte der erste Tick keinen Wert), der Sprung bei t höchstens 0 (sonst teilte er durch null oder liefe rückwärts), dass t in jedem Tick gilt, wie jeder Wert eines Arguments, und dass der erste Schritt schon im Tick des Wechsels fällt: So dauert die Blende t Sekunden, gezählt mit dem Tick des Wechsels, und ein Wert, der wechselt, zeigt sich sofort. Was in einer Pause und im Körper eines `every-when` geschieht, folgt aus `tick-dt` (kern 7 Nr. 10, E14, im Paket Islands Z14): In einer Pause steht die Zeit, im Körper eines `every-when` ist `tick-dt` die Summe seit dem letzten Lauf. Ein `reset-when` lässt den Operator neu beginnen ([[RESET-02]]).

**Beispiele.** Mit `l` wie oben, Ticks 1 bis 7.

| Programm | Werte |
| --- | --- |
| `(if (= t 4) 0.0 (xfade l :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25)))` | 1.0, 1.0, 0.8125, 0.0, 0.625, 0.4375, 0.25: Im vierten Tick pausiert der Zweig, und die Blende steht |
| `(reset-when (= t 4) (xfade l :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25)))` | 1.0, 1.0, 0.8125, 0.25, 0.25, 0.25, 0.25: Nach dem Reset hat `(Dunkel)` das Gewicht 1 |
| `(every-when (= (mod t 2) 0) (xfade l :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25)))` | 1.0, 1.0, 1.0, 0.625, 0.625, 0.25, 0.25: Der Körper läuft in den Ticks 1, 2, 4, 6, und im vierten Tick ist `tick-dt` 0.5 s |
| `(xfade l :time 0.0 ((Hell) 1.0) ((Dunkel) 0.25))` | 1.0, 1.0, 0.25, 0.25, 0.25, 0.25, 0.25 |
| `(let [f (fn [x] (xfade x :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25)))] (f l))` | `E-REIN-01`: Der Operator hinter `:time` hat Zustand |

### P5 Was der Operator hinter `:time` speichert (Karte 3)

**Empfehlung.** A: Er speichert die Gewichte vor dem Teilen durch ihre Summe; geteilt wird nur, was `xfade` bekommt. So läuft jedes gespeicherte Gewicht mit 1/t, wie W9 Regel 3 sagt.

**Warum es offen ist.** W9 Regel 3 sagt „jedes Gewicht läuft mit 1/t auf 1, wenn gewählt, sonst auf 0; normiert“, aber nicht, ob der nächste Schritt vom geteilten oder vom ungeteilten Gewicht ausgeht. Beide Lesarten geben bei einer Blende zwischen zwei Fällen dieselben Gewichte, weil die Summe dort immer 1 ist. Sie unterscheiden sich, wenn ein Wert wechselt, bevor die Blende fertig ist.

**Antworten.**

- **A** (Empfehlung) Gespeichert wird ungeteilt; jedes gespeicherte Gewicht läuft mit 1/t. Eine unterbrochene Blende endet, sobald die alten Gewichte 0 erreichen, also früher als nach t Sekunden, und bei wenigen Ticks in der Sekunde springt das Gewicht, das `xfade` bekommt, am Ende in einem Tick.
- **B** Gespeichert wird geteilt; der nächste Schritt geht vom geteilten Gewicht aus. Die unterbrochene Blende läuft weicher aus, aber ein Gewicht läuft dann nicht mehr mit 1/t, weil das Teilen es in jedem Tick neu streckt.

**Beispiel.** `d` wie unter P1, `(xfade d :time 1.0 ((A) 1.0) ((B) 2.0) ((C) 4.0))`, Ticks 1 bis 7:

| Tick | A: Gewichte gespeichert | A: Werte | B: Gewichte | B: Werte |
| --- | --- | --- | --- | --- |
| 1, 2 | A 1.0 | 1.0 | A 1.0 | 1.0 |
| 3 | A 0.75, B 0.25 | 1.25 | A 0.75, B 0.25 | 1.25 |
| 4 | A 0.5, B 0.5 | 1.5 | A 0.5, B 0.5 | 1.5 |
| 5 | A 0.25, B 0.25, C 0.25 | 2.3333332538604736 | je 0.3333333432674408 | 2.3333332538604736 |
| 6 | C 0.5 | 4.0 | A und B je 0.1111111119389534, C 0.7777777910232544 | 3.444444417953491 |
| 7 | C 0.75 | 4.0 | C 1.0 | 4.0 |

Unter A springt bei vier Ticks in der Sekunde das Gewicht von `(C)`, das `xfade` bekommt, im sechsten Tick von 1/3 auf 1 und der Wert von 2.33 auf 4.0. Bei vielen Ticks in der Sekunde steigt es steil, aber stetig: Mit x dem Gewicht von `(C)` haben `(A)` und `(B)` zusammen 1 − 2x, und `(C)` bekommt x / (1 − x), das von 0 stetig auf 1 steigt, während x von 0 auf 0.5 läuft; bei 60 Ticks in der Sekunde und t = 3 s sind das am Ende etwa 0.02 je Tick.

**Gründe.** A ist der Satz, wie er dasteht: Das Gewicht läuft mit 1/t, und „normiert“ ist das, was `xfade` bekommt. Eine unterbrochene Blende endet unter A, wenn das, was zu sehen war, ausgeblendet ist.

**Gegenposition.** B vermeidet den Sprung bei wenigen Ticks in der Sekunde, etwa in einer Island mit `:tick 4`, die Licht steuert.

**Folgen.** Unter A: N12 wie unten. Unter B endet N12 statt mit „gespeichert bleiben sie ungeteilt“ mit „gespeichert werden sie geteilt, und der nächste Schritt geht von dort aus“.

### P6 Ändert sich nur der Payload

**Empfehlung.** Wechselt der Wert innerhalb eines Falls, etwa von `(Farbe 0.8)` zu `(Farbe 0.3)`, bleibt das Gewicht des Falls, sein Eintrag bekommt den neuen Wert, und `xfade` gibt sofort den neuen Wert. Eine Blende zwischen zwei Payloads desselben Falls gibt es nicht.

**Warum ohne Karte.** W9 Regel 3 lässt Gewichte nur „aus einem springenden Wert“ entstehen, je Fall, und Regel 5 verbietet, eine Überblendung durch Interpolation der Argumente zu ersetzen. Gleiten von Werten ist Sache der Controls (W9 Regel 2).

**Beispiel.** `n` ist `(Farbe 0.8)` in den Ticks 1 und 2 und `(Farbe 0.3)` danach: `(xfade n :time 1.0 ((Farbe c) c) ((Schwarz) 0.0))` gibt 0.800000011920929, 0.800000011920929, 0.30000001192092896, 0.30000001192092896.

### P7 `:inactive`

**Empfehlung.** `:inactive` nimmt `:freeze` oder `:reset`; ohne die Angabe gilt `:freeze`; jeder andere Wert ist `E-FORM-03`. Unter `:freeze` pausiert ein Zweig mit dem Gewicht 0 wie ein Zweig eines `if`, der nicht läuft, und sein Zustand bleibt. Unter `:reset` steht jeder Zweig für `(reset-when (entered?) k)`, und ein Zweig von `xfade` ist ein Kontext wie ein Zweig von `if` ([[ENTER-02]]): `(entered?)` ist darin wahr, wenn sein Gewicht über 0 steigt.

**Warum ohne Karte.** kern 1.2 („`:inactive :reset`“ steht für „`(reset-when (entered?) k)`“) und W9 Regel 3 („`:inactive :freeze` (Standard) oder `:reset`“); der Kontext folgt aus der Umschreibung auf `if` pro Zweig.

**Beispiel.** `(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))`, ein Wert `s`, der in den Ticks 1 und 2 `(A)`, in 3 und 4 `(B)` und danach wieder `(A)` ist, und `(xfade s ((A) (zaehler)) ((B) 0.0))` (F1 A, hart): 1.0, 2.0, 0.0, 0.0, 3.0, 4.0. Mit `:inactive :reset`: 1.0, 2.0, 0.0, 0.0, 1.0, 2.0. Beides hat das Modell an den ausgeschriebenen `if` gerechnet.

### P8 Gestalt eines `xfade`

**Empfehlung.** `(xfade gewichte angabe … (muster k) …)`: zuerst das Argument mit den Gewichten, dann die Angaben `:time` und `:inactive`, jede höchstens einmal und mit einem Wert, dann mindestens ein Zweig, jeder ein Paar aus Muster und Ausdruck. Sonst ist es `E-FORM-03`.

**Warum ohne Karte.** So schreiben es kern 1.2, `07-szenen`, `projekt/show.fuga` und SZ-01; Zweige als Paare wie bei `match` (kern 2 Nr. 5).

### P9 Typen

**Empfehlung.** Ist das erste Argument weder Gewichte noch ein Wert des Enums, dessen Fälle die Muster nennen, ist es `E-TYP-09`. Die Zweige bekommen ihren Typ wie bei `match` ([[TYPE-04]]): `((Hell) 1)` und `((Dunkel) 0.5)` ergeben ein `Float`. Ihr Typ braucht eine Instanz von `Lerp`, auch wenn nur ein Zweig läuft; fehlt sie, ist es `E-TYP-12` am `xfade`. Das ist der Fehlerfall „`xfade` ohne `Lerp`“ aus kern 10.4.

**Warum ohne Karte.** kern 8 Nr. 2: Das Ergebnis „braucht `Lerp`“; `E-TYP-12` ist im Paket Typen der Code für einen Aufruf einer Methode ohne Instanz. Dass der Fehler auch beim harten Wählen kommt, folgt daraus, dass der Typ beim Übersetzen feststeht und die Gewichte nicht.

**Beispiel.** `(xfade l ((Hell) 1) ((Dunkel) 2))` ist `E-TYP-12`: `Int` hat keine Instanz von `Lerp`. `(xfade 1.0 ((Hell) 1.0))` ist `E-TYP-09`.

### P10 Zustand und Reinheit

**Empfehlung.** Ohne `:time` und mit `:inactive :freeze` hat `xfade` keinen Zustand (F1 A) und darf überall stehen, wo ein `if` stehen darf. Mit `:time` hat es die Zellen des Operators dahinter: In einem `fn` ist es `E-REIN-01`, ein `defop`, der es enthält, hat Zustand (kern 3 Nr. 1), und ein `reset-when` lässt es neu beginnen. Mit `:inactive :reset` steht in jedem Zweig `(entered?)` in einem eigenen Zweig, und das ist in einem `fn` ebenso `E-REIN-01` (kern 4.4 Nr. 5, kern 9.1); das Modell sagt das heute schon zu `(let [f (fn [x] (if x (reset-when (entered?) 1) 0))] (f true))`. `retain` hat Zustand wie ein Operator mit Zustand. `(every n k)` hat unter beiden Antworten von NR-52 Zustand, weil `every-when` eine Zelle ist (kern 3 Nr. 1); unter Antwort 1 hat auch `pulse-every` eine.

**Warum ohne Karte.** `nd-abschluss.md`: „`xfade … :time` trägt Zellen wie jeder Operator der Bibliothek mit Zustand“; [[PURE-02]]: „Umschreibungen zählen wie das, worauf sie umschreiben“.

### P11 `every` und `pulse-every` im Einzelnen

**Empfehlung.** Unter NR-52 Antwort 1 ist `(pulse-every n)` wahr, wenn die Zahl der Aktivierungen seines Kontexts bis einschließlich dieser, weniger 1, durch n teilbar ist: bei der ersten, der (n+1)-ten, der (2n+1)-ten. Das Modell rechnet `every` und `pulse-every`, wenn `n` eine ganze Zahl im Text ist, mindestens 1; sonst hält es an der neuen Frage NR-88. `:phase` bleibt bei NM (Kasten `library`).

**Warum ohne Karte.** Dass der Schlag schon bei der ersten Aktivierung fällt, ist Lesart: Der Körper läuft dann ohnehin ([[EVERY-02]]), und so läuft `(every n …)` gleichmäßig, wie es `nf-abschluss.md` Abschnitt 6 erwartet („rechnet nur jedes n-te Bild, gleichmäßig“; vorgelegt, nicht entschieden). Ob `n` ein Wert sein darf, fragt derselbe Abschnitt offen („ob `n` in `(every n …)` ein Wert sein darf“); deshalb NR-88 statt einer Wahl.

### P12 Wirkungen in zwei Zweigen, die zugleich laufen

**Empfehlung.** Laufen zwei Zweige eines `xfade` im selben Tick, und einer von ihnen hat eine Wirkung (`send`, `output`), hält das Modell am Kasten `show-engine`.

**Warum ohne Karte.** W9 gibt „Wirkungen in beiden Zweigen nach P.11“ als Vorgabe an NK; was dann geschieht, sagt noch kein Text. Läuft nur ein Zweig, gilt, was für Wirkungen in einem Zweig gilt (ADR-0041).

### P13 `retain` im Einzelnen

**Empfehlung.** Unter F3 A oder B: In der Liste stehen zuerst die Elemente von `xs` in ihrer Folge, dann die fehlenden, das früher verschwundene zuerst, bei gleichem Tick in ihrer vorigen Folge. `:key` und `:for` sind Pflicht; fehlt eine der beiden Angaben, ist es `E-AUFRUF-01`, der Code, den das Paket Typen einem fehlenden benannten Parameter eines Operators der Bibliothek gibt. Schlüssel sind wie bei `for-each` `Int`, `String`, `Id` und Enums ([[EACH-21]]), jeder andere Typ ist `E-TYP-02` ([[EACH-22]]). Doppelte Schlüssel zählen wie bei `for-each`: jedes Element nach seinem Rang unter den Gleichen ([[EACH-28]]), dazu eine Warnung zur Laufzeit ([[EACH-27]]). Die Zeit, die ein Element fehlt, zählt `retain` mit `tick-dt` ab dem ersten Tick, in dem es fehlt, diesen eingeschlossen; in einer Pause steht sie.

**Warum ohne Karte.** E3 nennt die Schlüssel und die doppelten Schlüssel für den Zustand je Element, und [[EACH-21]], [[EACH-22]], [[EACH-27]] und [[EACH-28]] sind entschieden (ADR-0052); `retain` trägt Zustand je Schlüssel wie ein `for-each … :key` und folgt ihnen. Die Folge ist Lesart: Was da ist, behält die Folge von `xs`, und was fehlt, hängt hinten an, ohne die Folge der anderen zu ändern.

### P14 In einem GPU-Körper

**Empfehlung.** `xfade` und `every` dürfen in einem GPU-Körper stehen, wo ihre Umschreibung dort stehen darf; `retain`, wo ein Operator mit Zustand dort stehen darf.

**Warum ohne Karte.** Das Paket Raster und GPU verlangt diesen Satz (Karte 2 dort, A: „Bringt ein späteres Paket eine neue Form, sagt es in einem eigenen Satz, ob sie in einem GPU-Körper stehen darf.“). Eine eigene Grenze für Übergänge sagt kein Text; der Satz verweist auf das, wofür sie stehen.

## Folgerungen zum Bestätigen

Diese Sätze folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde. Sie werden Regeln mit Beispielen. Keine bekommt eine eigene Karte; du entscheidest sie mit dem Merge.

| Nr | Satz | Grund |
| --- | --- | --- |
| Z1 | Die Sätze aus entschiedenem Text, die dieses Paket betreffen, werden wortgleich Regeln, je Satz eine, mit Beispielen (Tabelle unten). Wo kern anders lautet als W9, gilt W9. Was schon eine Regel ist, kommt nicht doppelt: [[EACH-19]] bleibt, wie es ist. | kern, Vorrede; `AGENTS.md` Regeln 8 bis 10 |
| Z2 | Ein Zweig mit dem Gewicht 0 läuft nicht, auch nicht seine Bedingungen und Aufrufe. | W9 Regel 3, [[IF-02]] |
| Z3 | Unter `:freeze` behält ein Zweig, der nicht läuft, seinen Zustand und macht dort weiter, wo er stand. | kern 7 Nr. 10 („Pause (die Zeit steht)“), Umschreibung auf `if` |
| Z4 | Ein Zweig von `xfade` ist ein Kontext für `(entered?)`. | [[ENTER-02]] mit der Umschreibung auf `if` pro Zweig |
| Z5 | `xfade` ohne `:time` und mit `:inactive :freeze` darf in einem `fn` stehen. | F1 A, kern 1.2 (die Umschreibung hat keine Zelle), [[FN-02]]; mit `:inactive :reset` nicht (P10) |
| Z6 | Steht derselbe Operator mit Zustand in zwei Zweigen, sind es zwei Instanzen; das Modell hält dort weiter am Kasten `instances` ([[DEFOP-04]]). | kern 4.5 Nr. 5 („Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt (S5, W01).“) |

### Die wortgleichen Sätze (Z1)

Jede Zeile wird eine Regel mit dem Satz als Wortlaut, in 63-transitions, wo nichts anderes steht. Quellenangaben in Klammern am Ende eines Satzes fallen weg, wie bei [[EACH-19]].

| Nr | Satz | Quelle | Beispiel |
| --- | --- | --- | --- |
| Z1.1 | „Ein Übergang gehört dem, der ihn auslöst.“ | W9 Regel 1, kern 8 Nr. 1 | `(if (< t 3) 1.0 0.25)` gibt 1.0, 1.0, 0.25: Ohne `xfade` blendet nichts |
| Z1.2 | „Still blendet nichts, außer dem Ton über einen Block.“ | W9 Regel 1, kern 8 Nr. 1 | wie Z1.1; der Ton beim Swap gehört zu ND (W9 Regel 4), das Modell hat keinen Swap |
| Z1.3 | „`xfade` blendet nach Gewichten, die es bekommt, und hat keine eigene Uhr.“ | W9 Regel 3; kern 8 Nr. 2 ohne „und hat keine eigene Uhr“ | die zweite Zeile unter F1: Ohne `:time` springt der Wert |
| Z1.4 | „Ein Zweig rechnet, solange sein Gewicht über 0 liegt“ | W9 Regel 3, kern 8 Nr. 2 | `(xfade l :time 1.0 ((Hell) (zaehler)) ((Dunkel) 0.0))` mit `zaehler` wie unter P7: 1.0, 2.0, 2.25, 2.0, 1.25, 0.0; im sechsten Tick läuft `zaehler` nicht mehr |
| Z1.5 | „das Ergebnis ist das gewichtete Mittel (`Lerp`)“ | W9 Regel 3; kern 8 Nr. 2: „und braucht `Lerp`“ | erste Zeile unter F1 |
| Z1.6 | „der Payload eines ausblendenden Zweigs wird gehalten“ | W9 Regel 3, kern 8 Nr. 2 | vierte Zeile unter F1 |
| Z1.7 | „`:inactive :freeze` (Standard) oder `:reset`“ | W9 Regel 3; kern 8 Nr. 2: „`:inactive :freeze` ist Standard, `:reset` die Alternative“ | P7 |
| Z1.8 | „Umschreibung auf `if` pro Zweig und `lerp`.“ | W9 Regel 3; kern 1.2: „ein `if` pro Zweig (läuft bei Gewicht über 0) und das gewichtete Mittel über `lerp`“ | P1 |
| Z1.9 | „`:time t` am `xfade` ist Kurzform für einen Operator der Bibliothek mit Zustand, der aus einem springenden Wert Gewichte macht (jedes Gewicht läuft mit 1/t auf 1, wenn gewählt, sonst auf 0; normiert).“ | W9 Regel 3; kern 1.2 | P4 |
| Z1.10 | „`xfade … :time` trägt Zellen wie jeder Operator der Bibliothek mit Zustand“ | `nd-abschluss.md` (E16 Regel 1) | P4, letzte Zeile: `E-REIN-01` |
| Z1.11 | „Gewichte kommen von der Show-Engine (ein Enum-Control im Übergang; Vorgabe an NK) oder aus dem Programm (`:time t`)“ | kern 8 Nr. 3 | `:time` unter P4; Gewichte der Show-Engine halten am Kasten `show-engine` |
| Z1.12 | „`:inactive :reset`“ steht für „`(reset-when (entered?) k)`“. | kern 1.2 (die Zeile nennt auch `:on-enter :reset`; das gehört nicht hierher) | P7 |
| Z1.13 | „Auswahl ohne Blende ist `match`, mit Blende `xfade`.“ | K3 (kern 10.2), in 58-match | `(match l ((Hell) 1.0) ((Dunkel) 0.25))` gibt 1.0, 1.0, 0.25, 0.25; mit `xfade … :time 1.0` die Werte unter F1 |
| Z1.14 | „Elemente einer Menge blenden über `retain`“ | kern 8 Nr. 4, W9 Regel 3 | F3 |
| Z1.15 | „Kein stiller Morph: Der Compiler ersetzt eine Überblendung nie durch Interpolation der Argumente.“ | W9 Regel 5, kern 8 Nr. 5 | unten |
| Z1.16 | „Eine Region mit Reset beim Eintritt darf nach dem Verlassen ihren Speicher freigeben.“ | E3 | P7 mit `:inactive :reset`: Die Werte hängen nicht daran, ob der Speicher frei wird |
| Z1.17 | „Stellen werden am umgeschriebenen Baum gebildet (`\|>`, `when`, `every`, `xfade`, `derive`)“ | `nd-abschluss.md` (E16, E20), in 40-state | ein Befund in einem Zweig von `xfade` steht in der Zeile des Zweigs |

**Beispiel zu Z1.15.** `(defenum Stufe (Eins) (Drei))`, `(defop quadrat [(x Float)] -> Float (* x x))`, der Wert ist `(Eins)` in den Ticks 1 und 2 und `(Drei)` danach, und `(xfade s :time 0.5 ((Eins) (quadrat 1.0)) ((Drei) (quadrat 3.0)))`. Im dritten Tick haben beide Zweige das Gewicht 0.5, und das Ergebnis ist `(lerp 1.0 9.0 0.5)` = 5.0, nie `(quadrat 2.0)` = 4.0. Werte: 1.0, 1.0, 5.0, 9.0.

## Neue Codes und Fragen

| Code | Wann | zu |
| --- | --- | --- |
| `W-HINWEIS-13` | die Bedingung eines `every-when` im Körper eines `reset-when` liest Zustand dieses Körpers | NR-49 Antwort 1, N29 |
| `W-HINWEIS-14` | die Bedingung eines `reset-when` im Körper eines `every-when` liest einen Namen von außerhalb dieses Körpers | NR-50 Antwort 1, N30 |
| `E-TAKT-03` | nur unter NR-50 Antwort 4: dasselbe als Fehler | NR-50 |
| `E-TYP-12` | auch ein `xfade`, dessen Zweige einen Typ ohne `Lerp` haben | P9, N19 |
| `E-TYP-09` | auch ein erstes Argument von `xfade`, das weder Gewichte noch ein Wert des Enums der Muster ist | P9, N18 |
| `E-FORM-03` | auch ein `xfade` in falscher Gestalt und ein anderer Wert hinter `:inactive`: `xfade` hat Zweige aus Muster und Ausdruck wie `match`, keine Argumente, und steht für Kernformen (kern 1.2); seine Gestalt prüft der Prüfer wie die einer Form (FORM-01) | P7, P8 |
| `E-AUFRUF-01` | auch ein `retain` ohne `:key` oder `:for` oder mit einem Argument, das es nicht nimmt, wie im alten Beispiel von [[EACH-19]] | P13, F3 |
| `E-TYP-02` | auch ein Schlüssel von `retain`, der kein `Int`, `String`, `Id` oder Enum ist | P13, N31 |

Neue Fragen, an denen das Modell hält:

| Frage | Kapitel | Inhalt | zu |
| --- | --- | --- | --- |
| NR-88 | 44-every-when | Was `n` in `(every n k)` und `(pulse-every n)` sein darf: ein Wert, der sich ändert, oder eine Zahl unter 1 | P11 |
| NR-91 | 63-transitions | Was ein Name als ganzes Muster eines Zweigs von `xfade` bindet, wenn mehrere Einträge diesen Zweig treffen | P2 |

Neuer Kasten: `show-engine` in 63-transitions (Gewichte von Enum-Controls, Wirkungen in Zweigen, die zugleich laufen, alles, was W9 an NK gibt).

## Nicht in diesem Paket

| Punkt | wohin |
| --- | --- |
| W9 Regel 2: Controls morphen nach ihren Regeln; ein Enum-Control im Übergang liefert die Gewichte seiner Fälle; die Lesart als einfacher Wert und ihre Schreibweise; Fader auf Enums (N30.1), Bus, Übergangsarten, das Gewicht im Zweig lesbar, Wirkungen in beiden Zweigen nach P.11, die Schwelle für kleine Gewichte, die Spur einer Timeline auf Gewichten; der Hinweis „Cue mit `:fade` setzt ein Enum, das mit eigener Zeit blendet“ (kern 9.3) | NK; Kasten `show-engine` |
| W9 Regel 4: Swap, `:fade` am Swap, der Ton über einen Block (E19 Regel 16), `:quantize` | ND |
| wie eine Region nach `:preroll` ins Bild kommt | NI |
| `Lerp` für Records mit diskreten Feldern, für Vektoren und `Color`, `derive Lerp`, der Verlauf des Gewichts (Kurven), der Name des Operators hinter `:time`, `:phase` an `pulse-every`, `pulse-rate`, `gather` | NM, Kasten `library` |
| `xfade` über Raster: ob `lerp` über ein Raster geliftet wird und `Lerp` für `Color`; damit `07-szenen` und `projekt/show.fuga` | Raster und GPU mit NM; bis dahin hält das Modell an `library` |
| `:on-enter :reset` (dieselbe Zeile in kern 1.2): wo die Angabe steht, sagt kein Text | ein späteres Paket |
| Gemeinsames vor einem `xfade` nur bei Bedarf rechnen (P.11, NF Schritt 3 Punkt 6) | ein Paket zu kern 7 Nr. 13 bis 20 |
| die übrigen Umschreibungen: `when`, `hold-when`, `(prev x s :reset c)`, `\|>`, `derive`, `try` | ihre Pakete; Kasten `rewrites` bleibt für sie |
| `switch` | X1; K3 sagt schon, dass es keine Form ist |
| zwei laufende Fassungen auf einem Ausgang überblenden (W9: „Als späterer Zusatz über die Abzweigung des Probelaufs ist echtes Überblenden zweier laufender Fassungen möglich.“) | ND |

## Überschneidungen

| mit | was |
| --- | --- |
| Typen, Records und `match` (Pull Request 191) | Enums, Muster, [[MATCH-02]] bis [[MATCH-07]], `E-TYP-09`, `E-TYP-12`, `E-MUSTER-01` bis `E-MUSTER-03`; das Paket fragt NR-91, statt von [[MATCH-02]] abzuweichen. Typen gibt `Lerp` an NM (Karte 2) und hält, wo ein Programm einen Namen der Bibliothek noch einmal definiert (Kasten `type-names`); die eigenen `Lerp` in PURE-15, PURE-22 und TYPE-05 bleiben dort |
| Islands (Pull Request 165) | `:tick`, `tick-dt` und `tick-rate`, die Zeit in einer Pause und im Körper eines `every-when` (Z14 dort); Controls. Islands gibt `every`, `pulse-every` und `gather` an NM; dieses Paket nimmt `every` und `pulse-every` ohne `:phase`, wenn NR-52 eine Antwort hat |
| Raster und GPU (Pull Request 181) | P14 ist der Satz, den Karte 2 dort verlangt; `xfade` über Raster hält an `library` |
| Pull Request 192 | berührt das Paket nicht |
| SZ-01 | `(xfade (control szene) :inactive :freeze …)` ohne `:time` will eine Blende von 2 s, deren Dauer der Cue am Enum-Control setzt (W9 Regel 2, NK); unter F1 A schneidet es hart, bis NK sagt, wie ein Control Gewichte gibt; das Modell hält vorher an `(control szene)` |
| SZ-03 | unter F3 A und B `b.value.id` und `b.value.hand` statt `b.id` und `b.hand` |
| [[EACH-19]] | unter F3 A und B ein neues Beispiel in der Form des Korpus; die Entscheidung nennt es wie ADR-0058 die geänderten Beispiele |

## Was der Bau rechnet

Nach dem Bau rechnet das Modell jedes Beispiel dieses Dokuments mit `Float`, sobald Typen (191) und Islands (165) auf `main` sind; die Beispiele mit `:tick 4` laufen in einer Island. Nicht bestimmt bleiben: `xfade` über Raster, `Color` und Vektoren (`library`), Gewichte aus einem Control (`show-engine` und der Kasten der Controls), Wirkungen in zwei laufenden Zweigen (`show-engine`), derselbe Operator mit Zustand in zwei Zweigen (`instances`), `every` mit einem `n`, das keine Zahl im Text ist (NR-88), `:phase` (`library`), ein Name als ganzes Muster eines Zweigs (NR-91) und ein Fall ohne Zweig (P3; solche Beispiele lässt das Paket Typen am Kasten `holes` halten, und dort bleiben sie). Den Schritt von `:time` und die Zeit von `retain` rechnet das Modell aus der Zeit der Ticks, die das Paket Islands ihm gibt und aus der es `tick-rate` rechnet; `tick-dt` als Wert hält dort weiter am Kasten `time-values`. Und das Modell rechnet jede Bindung eines `let`, auch was vor einem `xfade` steht und nur ein Zweig liest, der nicht läuft; kern 7 Nr. 13 sagt dagegen: „Gerechnet wird nur, was in diesem Tick gebraucht wird“. Diese Lücke hat das Modell schon heute; die Regeln dieses Pakets nennen sie unter `implementation`, und das Paket baut sie nicht.

## Belege

- Gelesen: `kern.md` 1.2, 1.5, 2 Nr. 5 und 6, 3 Nr. 1 und 3, 4.3, 4.4, 4.5, 7 Nr. 9, 10 und 13, 8, 9.3, 10.2 (K3) und 10.4 mit der Vorrede; `korpus/befunde.md` E3, E7, E14, W9 und die Tabelle der Befunde (K19, G13, P.11); `nd-abschluss.md` (Tabelle zu E16 und E20); `nf-abschluss.md` Abschnitt 3 (Befund 5, Nr. 7, durchgespielte Fälle), Abschnitt 5 (zu P.11 und N37.6) und Abschnitt 6; `formal.md` (Regeln ohne Fehlerfall); die Korpusprogramme `03-foyer`, `07-szenen`, `08-smooth`, `18-klang`, `projekt/show.fuga`, `projekt/szenen/sturm.fuga`; SZ-01 und SZ-03; [[NR-49]], [[NR-50]], [[NR-52]], [[EACH-19]], [[REWRITE-01]], [[LET-11]], 44-every-when und 52-defop (Kasten `instances`); ADR-0043, ADR-0047, ADR-0049 (ZS-20 bis ZS-24). Die Dokumente der Pakete Typen (Zweig `package/189-typen-records-match`), Islands (`package/161-islands`) und Raster und GPU (`package/178-raster-gpu`) zu `Lerp`, Controls, `tick-dt`, `every` und dem GPU-Körper.
- WGSL, Text der Spezifikation in gpuweb/gpuweb, Zweig `main` bei e868a14 (`wgsl/index.bs`), gelesen am 14.12.2026: `mix` „Returns the linear blend of `e1` and `e2` (e.g. `e1 * (T(1) - e3) + e2 * e3`).“; in der Tabelle der Genauigkeit für `mix(x, y, z)`: „Inherited from `x * (1.0 - z) + y * z`“.
- Mit `spec.py run` auf `main` bei 4d0ae06: `xfade` und `retain` halten an `library`, `every` an `rewrites`; die Formeln von F2 A und B für jede Zahl in den Tabellen, etwa `(+ (* (- 1.0 0.25) 0.7) (* 0.25 0.1))` 0.5499999523162842 und `(+ 0.7 (* (- 0.1 0.7) 0.25))` 0.550000011920929; die Blenden unter F1 und F2 als `if` mit den Gewichten 0.25, 0.5 und 0.75 ausgeschrieben, etwa 1.0, 1.0, 0.8125, 0.625, 0.4375, 0.25; die drei Zweige unter P1 und P5 (2.3333332538604736, unter B 2.3333334922790527, unter P5 B 3.444444417953491); `_` unter P2 (2.3333332538604736); 60 Ticks in der Sekunde (0.7499999403953552); Z1.15 (5.0); `:inactive` unter P7 an den ausgeschriebenen `if` mit `(reset-when (entered?) …)` (1.0, 2.0, 0.0, 0.0, 3.0, 4.0 und 1.0, 2.0, 0.0, 0.0, 1.0, 2.0). Die Gewichte je Tick mit einem Skript in binary32 (NumPy `float32`), das die Sätze unter P1, P4 und P5 nachbildet. Die Werte unter NR-52, NR-49 und NR-50 von Hand nach [[EVERY-02]], [[EVERY-06]], [[RESET-02]] und [[RESET-03]] und aus den Fragen selbst.
- Die Reservierung der Nummern steht in der Planung des Projekts: ADR-0070, Kapitel 63-transitions mit dem Präfix FADE, RESET-05 an, EVERY-14 an, NR-88 und NR-91 (NR-89 und NR-90 hält das Paket Typen), `W-HINWEIS-13` an; `E-TAKT-03` ist frei.

## Was danach passiert

Die Karten kommen erst, wenn du sagst, dass du bereit bist: sieben, eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele mit Werten nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich an diesem Dokument nur noch sein Ende: Was eine Wahl anders macht als hier, steht in einem Nachtrag mit Datum und Uhrzeit.

Gebaut wird, wenn Raster und GPU (181), Islands (165) und Typen (191) auf `main` sind. Dann bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0070 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; das Kapitel 63-transitions (`xfade`, der Operator hinter `:time`, `lerp` auf `Float`, `retain`) mit dem Kasten `show-engine`; in 42-reset-when die Regel zu NR-49 (RESET-05), in 44-every-when die zu NR-50 und `every` (ab EVERY-14) und die Frage NR-88; in 63-transitions die Frage NR-91; den Code im Modell; ein neues Beispiel für [[EACH-19]] und die Änderung an SZ-03 unter F3 A oder B. NR-49, NR-50 und NR-52 bekommen den Status `answered` mit deiner Antwort.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Hängt ein Satz an einer Karte, steht sie in der zweiten Spalte, und mit einer anderen Antwort ändert sich sein Wortlaut; der neue stünde dann in einem Nachtrag am Ende, bevor gebaut wird.

| Nr | zu | Satz | Beispiel |
| --- | --- | --- | --- |
| N1 | F1, Karte 1 | Das erste Argument von `xfade` sind Gewichte über ein Enum: je Fall höchstens ein Eintrag, mit einem Wert dieses Falls und einem Gewicht über 0. | erste Zeile unter F1 |
| N2 | F1, Karte 1 | Ist das erste Argument von `xfade` ein Wert des Enums, zählt er als Gewicht 1 auf seinem Fall. | `(xfade l ((Hell) 1.0) ((Dunkel) 0.25))` gibt 1.0, 1.0, 0.25, 0.25 |
| N3 | F1, Karte 1 | Den Payload eines ausblendenden Zweigs hält, wer die Gewichte macht; `xfade` selbst hat keinen Zustand. | vierte Zeile unter F1 |
| N4 | F2, Karte 2 | `(lerp a b w)` auf `Float` ist `(1 − w) · a + w · b`, gerechnet als `(+ (* (- 1.0 w) a) (* w b))`. | `(lerp 0.7 0.1 0.25)` ergibt 0.5499999523162842 |
| N5 | F2, Karte 2 | Die Bibliothek hat das Interface `Lerp` aus kern 2 Nr. 6 mit einer Instanz für `Float`. | `(xfade l ((Hell) 1) ((Dunkel) 2))` ist `E-TYP-12`, mit `1.0` und `2.0` gibt es Werte |
| N6 | P1 | Das gewichtete Mittel ist der Wert des ersten Zweigs, der läuft, und mit jedem weiteren in der Folge im Text `(lerp m v (/ g s))`, mit m dem Mittel bisher, v dem Wert und g dem Gewicht des Zweigs und s der Summe der Gewichte bis zu ihm. | P1: 2.3333332538604736 |
| N7 | P2 | Ein Eintrag gehört zum ersten Zweig, dessen Muster seinen Wert trifft, und das Gewicht eines Zweigs ist die Summe seiner Einträge. | P2 |
| N8 | P2 | `_` als ganzes Muster eines Zweigs von `xfade` trifft jeden Fall, den kein Zweig davor trifft. | P2: 1.0, 1.0, 1.5, 2.0, 2.3333332538604736, 3.0, 3.0 |
| N9 | P3 | Hat ein Fall ohne Zweig ein Gewicht über 0, hat `xfade` in diesem Tick keinen Wert, und `check` führt die fehlenden Fälle als unfertig. | P3 |
| N10 | P4 | Der Operator hinter `:time t` gibt im ersten Tick, in dem er läuft, dem Fall des Werts das Gewicht 1. | P4 |
| N11 | P4 | Danach steigt in jedem Tick, in dem er läuft, das Gewicht des Falls, den der Wert hat, um die Zeit von `tick-dt` in Sekunden geteilt durch t, jedes andere fällt um dasselbe, und jedes bleibt zwischen 0 und 1. | P4 |
| N12 | P5, Karte 3 | Ein Eintrag mit dem Gewicht 0 fällt weg, und die übrigen, geteilt durch ihre Summe, sind die Gewichte, die `xfade` bekommt; gespeichert bleiben sie ungeteilt. | P5 |
| N13 | P4 | Ist t höchstens 0, hat nur der Fall des Werts ein Gewicht, 1. | `:time 0.0` unter P4 |
| N14 | P4, F1 | Der Operator hinter `:time` hält je Fall den letzten Wert, den er von diesem Fall bekam. | vierte Zeile unter F1 |
| N15 | P6 | Ändert sich nur der Payload, bleibt das Gewicht des Falls, und `xfade` gibt den neuen Wert. | P6 |
| N16 | P7 | `:inactive` nimmt `:freeze` oder `:reset`, ohne die Angabe gilt `:freeze`, und jeder andere Wert ist `E-FORM-03`. | `(xfade l :inactive :weg ((Hell) 1.0))` |
| N17 | P8 | Ein `xfade` hat zuerst die Gewichte, dann `:time` und `:inactive` je höchstens einmal, dann mindestens einen Zweig aus Muster und Ausdruck; sonst ist es `E-FORM-03`. | `(xfade l)` |
| N18 | P9 | Ist das erste Argument von `xfade` weder Gewichte noch ein Wert des Enums, dessen Fälle die Muster nennen, ist es `E-TYP-09`. | `(xfade 1.0 ((Hell) 1.0))` |
| N19 | P9 | Hat der Typ der Zweige keine Instanz von `Lerp`, ist das `xfade` `E-TYP-12`. | `(xfade l ((Hell) 1) ((Dunkel) 2))` |
| N20 | P12 | Eine Wirkung in einem Zweig, der neben einem anderen läuft, hält am Kasten `show-engine`. | ein `xfade l :time 1.0`, dessen Zweig `(Hell)` vor seinem Wert sendet, hält im dritten Tick; in den Ticks 1 und 2 läuft nur dieser Zweig, und die Wirkung geschieht |
| N21 | F3, Karte 4 | `(retain xs :key f :for t)` liefert eine Liste, deren Elemente die Felder `value` und `alive` haben. | F3 |
| N22 | F3, Karte 4 | Ein Element von `xs` steht darin mit `alive` wahr; ein Element, dessen Schlüssel fehlt, bleibt mit seinem letzten Wert und `alive` falsch, solange die Summe von `tick-dt` ab dem ersten Tick, in dem es fehlt, diesen eingeschlossen, kleiner als t Sekunden ist. | F3, Ticks 3 bis 6 |
| N23 | P13 | Zuerst stehen die Elemente von `xs` in ihrer Folge, dann die fehlenden, das früher verschwundene zuerst, bei gleichem Tick in ihrer vorigen Folge. | F3, Tick 3: `[2 1]` |
| N24 | P13 | Ohne `:key` oder ohne `:for` ist `retain` `E-AUFRUF-01`. | `(retain xs :for 1.0)` |
| N25 | P13 | Doppelte Schlüssel zählen in `retain` wie bei `for-each`: jedes Element nach seinem Rang unter den Gleichen, dazu eine Warnung zur Laufzeit. | `(retain [1 1] :key (fn [x] x) :for 1.0)` |
| N26 | F3 B, Karte 4 | Dazu hat jedes Element das Feld `weight`: 1, solange es in `xs` steht, danach in jedem Tick um die Zeit von `tick-dt` in Sekunden geteilt durch t weniger; bei 0 fällt es weg. | nur unter Karte 4 B |
| N27 | NR-52, Karte 5 | `(pulse-every n)` zählt die Aktivierungen seines Kontexts und ist wahr, wenn ihre Zahl weniger 1 durch n teilbar ist. | Tabelle unter NR-52 |
| N28 | P14 | `xfade` und `every` dürfen in einem GPU-Körper stehen, wo ihre Umschreibung stehen darf, und `retain`, wo ein Operator mit Zustand stehen darf. | `(generate (rel 1.0) (fn [p] (xfade l ((Hell) p.uv.x) ((Dunkel) 0.0))))` |
| N29 | NR-49, Karte 6 | Liest die Bedingung eines `every-when` im Körper eines `reset-when`, auch in einem Operator, den der Körper aufruft, Zustand dieses Körpers, selbst oder über einen Namen, gibt `check` den Hinweis `W-HINWEIS-13`. | Tabelle unter NR-49 |
| N30 | NR-50, Karte 7 | Liest die Bedingung eines `reset-when` im Körper eines `every-when` einen Namen von außerhalb dieses Körpers, gibt `check` den Hinweis `W-HINWEIS-14`. | Tabelle unter NR-50 |
| N31 | P13 | Schlüssel von `retain` sind `Int`, `String`, `Id` und Enums; jeder andere Typ ist `E-TYP-02`. | `(retain [0.5] :key (fn [x] x) :for 1.0)` ist `E-TYP-02` |

## Nachtrag vom 15.12.2026, 09:56 UTC: Stand an `main` bei 0acfb44

Seit dem Stand oben sind Raster und GPU (bd16dcc) und Islands (0acfb44) auf `main`. Keine Empfehlung kippt; drei Dinge sind neu.

- F2 (Karte 2): Die entschiedene Regel RASTER-49 mischt bei `sample` mit Filter zwei Texel als „`a · (1 − f) + b · f`, alles in binary32“. Das ist die Form der Antwort A, Schritt für Schritt mit denselben Bits, denn die Multiplikation ist in binary32 vertauschbar. Unter A rechnen `lerp` und `sample` gleich, unter B nicht.
- P14: Der Wortlaut der Karte 2 im Paket Raster ist „Jede neue Form sagt in einem eigenen Satz, ob sie auf die GPU darf.“ (ADR-0058), und GPU-17 sagt: „Was keine Regel in einem GPU-Körper verbietet, darf dort stehen.“ Was P14 oben zitiert, ist die Empfehlung im Dokument des Pakets Raster, nicht der entschiedene Wortlaut. P14 und N28 bleiben, wie sie sind.
- Islands: `tick-dt` im Körper eines `every-when` ist entschieden (EVERY-07), und `tick-rate` rechnet das Modell jetzt (in `main` 60.0); `tick-dt` als Wert hält weiter am Kasten `time-values`. `every` und `pulse-every` bleiben bei NM. Die drei Programme unter „Stand“ halten an `main` bei 0acfb44 wie vorher an `library` und `rewrites`, und kern 8 hat weiter keine Regel (`spec.py sources`: jetzt 42 von 110 Sätzen, dazu 12 über ihre Quellen).

Typen (191) ist noch nicht auf `main`; die Beispiele mit Enums bleiben bis dahin nicht bestimmt.
