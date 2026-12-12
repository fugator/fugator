# Islands: Fragen zum Entscheiden

Paket Islands, [Issue #161](https://github.com/fugator/fugator/issues/161). Stand vor der ersten Karte: 11.12.2026, geprüft an `main` bei 0358b5c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket fragt, was die Schreibweise einer Island und ihrer Nachrichten (kern 2 Nr. 8 und 9) und die Sätze über Takte, Zustellung und Ports in kern 7 offenlassen: Nr. 1, 2, 4, 7 und 8, aus Nr. 6 alles außer dem Journal, aus Nr. 9 und 10, was `tick-dt` und das Lesen von Events im Körper eines `every-when` betrifft, und aus Nr. 12 der erste Satz über die Eingänge des Ticks. Wo kern anders lautet als `korpus/befunde.md`, gilt der Wortlaut dort (Vorrede von kern), hier E13, E14 und E15. Dazu kommen das Kapitel `60-islands` mit ISLAND-01 bis ISLAND-08, ZS-19 und NR-46, die Fragen NR8 und NR9 und die 14 Funde „Wert-Port ohne Startwert“ aus `brainstorming/formal.md` (Zeilen 191, 192 und 200) und die Stellen der Szenarien SZ-02, SZ-05 und SZ-07, an denen Islands einander lesen. Rückstand und Last, das Journal, Geräte und Deklarationen als Quellen, mehrere Rechner, `main` als Island des Wurzelmoduls, der Bildtakt beim Rechnen ohne Echtzeit, die Hinweise aus kern 7 Nr. 11 und 12 und die Zeit als Wert gehören zu anderen Paketen; die Liste steht unter „Nicht in diesem Paket“.

**Stand.** Auf `main` bei 0358b5c sind die Checks grün (GitHub, `check` unter Linux und Windows, `mutation`). Das Modell kennt Islands nur von außen, im Automaten von `60-islands`: wann ein Tick auf dem Raster liegt (ISLAND-01), wann eine Nachricht zugestellt wird (ISLAND-03 bis ISLAND-05, ISLAND-07) und in welcher Folge ein Tick liest (ISLAND-06, ISLAND-08); sobald Nachrichten von zwei Islands zusammenkommen, hält es an NR-46. Ein Programm mit Islands rechnet es nicht: Zu `(defisland a :tick 120 :out [(n Int :init 0)] (send 1 -> n))` sagt `spec.py run` „not determined library: Form defisland in Zeile 1“, und ebenso hält es an `port`, `control`, `send`, `tick-rate`, `tick-dt` und `now`. ISLAND-07 ist entschieden (ADR-0041); ISLAND-02, ISLAND-05 und ISLAND-06 sind Deutungen (`status: interpretation`); ISLAND-01, ISLAND-03, ISLAND-04 und ISLAND-08 sind `proposed`.

**So liest du es.** F1 bis F9 bekommen je eine Karte: F1, F2 und F4 sind Wurzelfragen, F3, F4, F6 und F7 Konflikte mit entschiedenem Text, F5, F8 und F9 Zweifel (ADR-0047 Satz 1 und 2). Zu jeder stehen die Antworten mit Beispielen und ihrem Ergebnis unter jeder Antwort. Die kleinen Fragen P1 bis P8, die Folgerungen Z1 bis Z20 und der Wortlaut N1 bis N34 bekommen keine Karte; du entscheidest sie mit dem Merge des Pull Requests dieses Pakets, und die Entscheidung und „For Johannes“ nennen jeden einzeln mit den Regeln, in die er eingeht (ADR-0047 Satz 4). Willst du einen davon auf einer Karte, bekommt er eine. Weil das Modell an jeder Island anhält, habe ich alle Ergebnisse von Hand aus den Sätzen gerechnet und die Zeiten mit dem Taschenrechner nachgerechnet; Modellcode dafür gibt es noch keinen. Was ich lese, ohne dass ein Satz es sagt, heißt „Lesart“. Ein Beispiel, an dem das Modell auch nach dem Bau anhält, weil sein Teil zu einem anderen Paket gehört, nennt den Kasten, an dem es hält.

**Zeiten in den Beispielen.** Eine Sekunde Show-Zeit hat 254.016.000.000 Einheiten (ISLAND-01), und alle Takte hier gehen darin auf. Ticks liegen bei 120 Hz bei 0, 8,333, 16,667 und 25 ms, bei 60 Hz bei 0, 16,667 und 33,333 ms, bei 80 Hz bei 0, 12,5 und 25 ms, bei 50 Hz bei 0, 20 und 40 ms. Bei 48 kHz liegt Sample n bei n/48 ms; ein Block von 256 Samples dauert 5,333 ms, und Block b beginnt mit Sample 256·b. „Pünktlich“ heißt: Jeder Tick und jeder Block beginnt zu seiner Zeit und rechnet ohne Dauer. `main` rechnet ohne Bildschirm mit festem Takt 60 (E13).

**Zusagen.** ZS-10 (Noch einmal gleich) hält: Unter jeder empfohlenen Antwort ist ein Tick eine Funktion seines Zustands und seiner Eingänge (N1, kern 7 Nr. 12), und welche Nachrichten er liest, steht fest, sobald er beginnt (ISLAND-05). ZS-19 (Nie im selben Tick) hält: Jede empfohlene Antwort stellt eine Nachricht nur einem Tick zu, dessen Zeit nach ihrer Sendezeit liegt und der noch nicht begonnen hat; `:offset` (F8) schiebt sie nur weiter nach hinten. Von den fünf Gesetzen aus ADR-0049 (entschieden; ihre Noten ZS-20 bis ZS-24 sind `proposed`) braucht ZS-20, nach dem `(every-when true p)` dieselben Werte und Fehler gibt wie `p`, die Antwort aus P7, sobald `p` `tick-dt` oder `tick-rate` liest; ZS-21 bis ZS-24 berührt das Paket nicht. Neu ist ZS-25 (Z19). Den Text einer versiegelten Entscheidung ändert keine Antwort. Zwei Karten berühren aber, was versiegelte Entscheidungen sagen: F4 verengt, was ADR-0041 von der Kennung verlangt, und F7 macht eine Ausnahme von LET-08, dem Satz von ADR-0031. Wählst du dort die Empfehlung, entscheidet ADR-0056 das neu. Wo eine Antwort Programme des Korpus, der Probe oder der Szenarien zum Fehler macht, führt die Entscheidung sie nach ADR-0037 als erwartete Befunde.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen und die Konflikte: Punkte, an denen entschiedene Texte einander widersprechen, oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht. Im Zweifel bekommt ein Punkt eine Karte, ebenso, wenn du es verlangst (ADR-0047 Satz 1 und 2). Bevor die erste Karte kommt, hält ein Review mit frischem Kontext jeden Punkt gegen den entschiedenen Text (siehe „Belege“). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Kopf einer Island | Wurzel: trägt N1 bis N6, P1, P3 und welche Angaben F5 bis F8 überhaupt haben | kern 2 Nr. 8: „`(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`; `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `:tick (block 512 :of 48000)` (W10, E13, K20).“ FORM-01: „Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.“ |
| 2 | F2 Sendezeit auf dem Raster | Wurzel: trägt ISLAND-02, ISLAND-06, Z7, Z8 und F8 | Die Sendezeit nennt kein entschiedener Text; E15 sagt sie nur für den Bildtakt. Im Sample-Takt gilt unter A ISLAND-07 („Was ein Tick sendet, geht ab, wenn er fertig ist.“) je Sample (Z8) |
| 3 | F3 Sendezeit im Bildtakt | Konflikt: Jede Antwort verengt oder ändert E15 | E15: „Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens.“ |
| 4 | F4 Welche Kennung die Islands ordnet (NR-46) | Wurzel und Konflikt: Die Empfehlung verengt, was ADR-0041 verlangt | ADR-0041 zu Antwort 1 von NR-16: „eine feste Kennung je Island, die einen Swap übersteht“ |
| 5 | F5 Wert-Port ohne Startwert | Zweifel: welcher Fehler gemeint ist, ob er für Deklarationen und Geräte gilt (NR9), und 14 Stellen im Korpus werden Fehler | kern 7 Nr. 7: „vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler“; NE1 Punkt 2; kern 3 Nr. 8 |
| 6 | F6 Control vor der ersten Nachricht aus `show` | Konflikt: Ausnahme von kern 7 Nr. 7 | kern 7 Nr. 7 und Nr. 8: „Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz).“ N11 trennt `:init` und `:default` |
| 7 | F7 Ziel hinter `->` im Körper einer Island | Konflikt: Ausnahme von LET-08 | LET-08 (Satz von ADR-0031): „Eine Bindung verdeckt im ganzen `let`, was derselbe Name ohne Bindung meint.“ |
| 8 | F8 `:offset` ohne Angabe | Zweifel: E13 lässt zwei Lesarten zu | E13: „Events an eine Klang-Island: mit `:offset` (Standard eine Blocklänge) stimmt ihr Abstand auf das Sample, sonst sind sie auf Blöcke gerastert.“ |
| 9 | F9 Zwei `send` an denselben Wert-Port in einem Tick | Zweifel: ob ein `send` oder eine Island der Schreiber ist; ADR-0041 hat es offengelassen | kern 7 Nr. 7: „Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele (E15, F20).“ |

Ohne Karte bleiben die Punkte, bei denen ich keinen entschiedenen Text fand, den sie ändern oder verengen, und keinen Widerspruch. Du entscheidest sie mit dem Merge:

- P1 bis P8: Sie füllen Stellen, an denen entschiedener Text schweigt. Bei P5 spricht kern 7 Nr. 4 vom „vorigen ausgeführten Tick“; im ersten Tick gibt es keinen, der Satz sagt dort nichts. P6 setzt fort, was E14 für den Körper eines `every-when` sagt („`tick-rate` der Kehrwert“). P8 ist ein Hinweis von `check`, der einen entschiedenen Satz sichtbar macht.
- Z1 bis Z20: Sie folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde. Z2 macht ISLAND-05 zur Regel: Die beiden anderen Lesarten widersprechen entschiedenem Text (NE 6.6 Punkt 3 und 10, siehe Z2). Z5 beantwortet einen Punkt, den kern 10.3 als offen führt, und Z13 nennt einen außen gebundenen Namen; beides steht dort als Lesart.
- Der Wortlaut N1 bis N34: Er sagt, was die Antworten sagen, zu denen er gehört.

## Was schon gilt

Diese Sätze sind entschieden; das Paket fragt nur, was sie offenlassen. Die Spalte rechts nennt Fälle aus dem Korpus (`korpus/fehler`) oder der Probe (`probe/v2/neu`).

| Was gilt | Quelle | Fall |
| --- | --- | --- |
| Zustand, den ein Programm führt, liegt immer in einer Island, die eingebaute Island `show` eingeschlossen | kern 7 Nr. 1, W5 Regel 2 |  |
| Zwei Arten Takt, eine Quelle pro Island: das Raster der Show-Zeit (`:tick 120`, Klang mit `:tick 48000 :block 256`) und der Bildtakt (`:tick :display`); die Island im Block-Takt `(block 512 :of 48000)` bleibt als eigene Art, ein Tick ist dort ein Block als Wert | kern 7 Nr. 2, E13 |  |
| Auf dem Raster liegt Tick k bei ⌊k·254.016.000.000/f⌋ | E13, ISLAND-01 |  |
| Im Bildtakt ist ein Tick ein gezeigtes Bild und `now` die Show-Zeit, für die es gerechnet wird; ohne Bildschirm fester Takt 60 | E13 |  |
| `tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island und hängt nie an der Zeit einer Timeline; außerhalb von `:exact` gilt `:max-dt` (Standard 100 ms) | kern 7 Nr. 4, E13 |  |
| „eine Island im Bildtakt ist nie `:exact` (außer beim Rechnen ohne Echtzeit)“ | E13, kern 7 Nr. 5 | Probe F36 `E-TAKT-02` |
| Zustellung: erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist; zwischen Islands wird nie im selben Tick gelesen; die Verzögerung summiert sich pro Station; Islands rechnen parallel | kern 7 Nr. 6, E13, E15; ISLAND-03, ISLAND-04, ZS-19 |  |
| Was ein Tick sendet, geht ab, wenn er fertig ist | ISLAND-07 (ADR-0041) |  |
| Ein Tick liest seine Nachrichten nach der Island des Senders geordnet und die einer Island in der Folge des Sendens | ISLAND-08 (ADR-0041 N9) |  |
| Wert-Ports lesen `:latest` (Standard, „letzter Wert vor dem eigenen Tick“) oder `:all` („ein Eintrag pro `send` seit dem vorigen eigenen Tick, als Events mit Sendezeit“); vor der ersten Nachricht gilt ein Startwert am Leser oder am Port, sonst ist es ein Fehler | kern 7 Nr. 7, E15 (mit N11) | Probe F40, F70 `E-PORT-02`; G04, G15 |
| Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele | kern 7 Nr. 7, E15 | F20 `E-PORT-01`; Probe G07 |
| Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen | `nd-abschluss.md` Zeile 379 | Probe F41 `E-PORT-03` |
| Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz), `:latest`, mindestens ein eigener Tick später; es wird nicht von selbst geglättet, und `check` weist auf ein Zahlen-Control hin, das im Sample-Takt ungeglättet in die Rechnung geht, auch über einen aufgerufenen Operator | kern 7 Nr. 8 und 12, E15 |  |
| Events direkt im Körper eines `every-when` zu lesen ist ein Fehler, auch über einen aufgerufenen Operator und eine Funktion von außen; `tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert | kern 7 Nr. 9, E14 | Probe F30, F31 `E-TAKT-01`; G05 |
| Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster; in einem Zweig friert sie ein, im Bildtakt wird sie unter Last langsamer; `check` gibt dafür einen Hinweis | kern 7 Nr. 11, W5 Regel 4 und 5 |  |
| Was eine Island liest, sind die „Eingänge des Ticks“: was in ihrem Kopf steht und was die Operatoren lesen, die sie aufruft; `check` nennt es je Island | kern 7 Nr. 12, N1 |  |
| Ein Operator sendet an Deklarationen, die Nachrichten annehmen, an `show` und an `system`, nicht an die Ports einer Island; Wirkungen folgen ihrer Stelle im Text; eine Wirkung, der ein Wert fehlt, bleibt aus | EFFECT-07, EFFECT-14, EFFECT-12 (ADR-0041) |  |

Welche dieser Sätze wortgleich Regeln werden, sagt Z1.

## Fragen mit Karte

| Nr | Frage | Empfehlung | hängt an |
| --- | --- | --- | --- |
| F1 | Wie sieht der Kopf einer Island aus? | A: Paare in beliebiger Folge, jedes Wort höchstens einmal, `:tick` Pflicht; bekannt sind die Wörter aus entschiedenem Text und `:replicate` mit `:exact` | kern 2 Nr. 8, FORM-01, 51 Köpfe |
| F2 | Welche Sendezeit trägt eine Nachricht aus einer Island auf dem Raster? | A: die Zeit des Ticks (ISLAND-02), im Sample-Takt die des Samples | kern 7 Nr. 6, E13 |
| F3 | Welcher Zeitpunkt ist „der Zeitpunkt des Rechnens“ im Bildtakt? | A: der Beginn des Rechnens | E15, ISLAND-05, ISLAND-07 |
| F4 | Welche feste Kennung ordnet die Islands (NR-46)? | Antwort 1: der Name | ISLAND-08, ADR-0041 |
| F5 | Was gilt an einem Wert-Port ohne Startwert? | A: Fehler beim Übersetzen, `E-PORT-02`; Deklarationen und Geräte sind Quellen | kern 7 Nr. 7, NE1 Punkt 2, kern 3 Nr. 8 |
| F6 | Was liest ein Control vor der ersten Nachricht aus `show`? | A: seinen `:default` | kern 7 Nr. 7 und 8, N11 |
| F7 | Was steht hinter `->`? | A: ein Ziel aus einem eigenen Namensraum | kern 2 Nr. 9, LET-08, EFFECT-07 |
| F8 | Gilt `:offset`, wo es nicht steht? | A: ja, eine Blocklänge | E13 |
| F9 | Dürfen zwei `send` an denselben Wert-Port in einem Tick gehen? | A: ja; `:latest` liest den letzten | kern 7 Nr. 7, E15, EFFECT-14 |

### F1 Wie sieht der Kopf einer Island aus?

**Empfehlung A:** Nach dem Namen stehen Paare aus einem Schlüsselwort und seinem Wert, in beliebiger Folge, jedes Schlüsselwort höchstens einmal, danach der Körper; `:tick` muss dabei sein. Bekannt sind die Wörter, die entschiedener Text an einer Island nennt, dazu `:replicate`, `:runs-on`, `:placement` und `:reanchor` aus dem Korpus. Jedes andere Wort ist `E-FORM-03`.

**Warum es offen ist.** kern 2 Nr. 8 zeigt die Form an einem Beispiel: „`(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`; `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `:tick (block 512 :of 48000)` (W10, E13, K20).“ FORM-01 (ADR-0014) verlangt: „Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.“ Das Kapitel muss also sagen, welche Schreibweisen es gibt. Entschiedener Text nennt an einer Island weitere Wörter: `:max-dt` (E13, kern 7 Nr. 4), `:on-overrun` mit `:catch-up` oder `:skip` (E13, kern 7 Nr. 5), `:max-catchup` (Nachtrag in kern 7 Nr. 5), „`:resume true` an der Island“ (kern 4.2 Nr. 4), „`:nan-guard false` an der Island“ (NE 6.5 Punkt 5) und `:phase` „an festen Takten“ (E15). An einem Eingang nennt er `:from` (kern 2 Nr. 8), `:init` (kern 7 Nr. 7), `:latest` und `:all` als Lese-Arten (E15) und `:offset` (E13). Wie eine Island `:exact` wird, sagt kern 7 Nr. 5 nicht; Korpus und Probe schreiben `:replicate :exact` (fünfmal im Korpus: `01-julia`, `11-zwei-rechner`, `38-ausfall`, `projekt/welt`, F07; in der Probe auch F36 mit `E-TAKT-02`). Dazu kommen im Korpus `:replicate :visual` (`11`, `38`), `:runs-on` (`38`), `:placement` und `:reanchor` (`11`). Diese Wörter nennt kein entschiedener Text; sie stammen aus v0.2 (`spec-v0.2.md`, „Determinismus-Klassen“). Über die Folge der Angaben sagt kein Text etwas. Alle 51 Köpfe in Korpus, Probe und Szenarien haben dieselbe: `:tick` zuerst, dann `:block`, `:replicate`, `:resume` und die Wörter für mehrere Rechner, dann `:in`, dann `:out`.

**Antworten.**

- **A** Paare in beliebiger Folge, jedes Wort höchstens einmal, `:tick` Pflicht. Bekannt sind `:tick`, `:block`, `:in` und `:out`; `:replicate`, dessen Wert `:exact` die Island exakt macht, während jeder andere Wert am Kasten `cluster` hält; `:max-dt` (Kasten `time-values`, weil sein Wert eine Zeit ist; ohne Angabe 100 ms), `:on-overrun` und `:max-catchup` (Kasten `overrun`), `:nan-guard` (Kasten `non-finite`), `:resume` (Kasten `journal`), `:phase` (Kasten `phase`), `:runs-on`, `:placement` und `:reanchor` (Kasten `cluster`). Jedes andere Wort, ein Wort zum zweiten Mal oder ein fehlendes `:tick` ist `E-FORM-03`.
- **B** Nur die Wörter aus entschiedenem Text. `:replicate`, `:runs-on`, `:placement` und `:reanchor` sind `E-FORM-03`, bis NL sie entscheidet; eine exakte Island lässt sich dann nicht schreiben.
- **C** Wie A, aber in fester Folge: Name, `:tick`, `:block`, die übrigen Angaben, `:in`, `:out`, Körper. Eine andere Folge ist `E-FORM-03`.

**Beispiele.**

| Kopf | A | B | C |
| --- | --- | --- | --- |
| `(defisland world :tick 120 :replicate :exact :in […] :out […] …)` aus `01-julia` | gültig, exakt | `E-FORM-03` an `:replicate` | gültig, exakt |
| `(defisland bild :tick :display :replicate :visual :runs-on :each-output …)` aus `38-ausfall` | gültig; hält am Kasten `cluster` | `E-FORM-03` | gültig; hält am Kasten `cluster` |
| `(defisland a :out [(n Int :init 0)] :tick 120 (send 1 -> n))` | gültig | gültig | `E-FORM-03` |
| ohne `:tick`; `:tick` zweimal; `(defisland a :tick :display :block 256 …)`; `(defisland a :tick 29.97 …)`; `(defisland a :tick 120 :farbe 3 …)` | `E-FORM-03` | `E-FORM-03` | `E-FORM-03` |

**Gründe für A.**

- Exakt wird eine Island nur über `:replicate :exact`, und daran hängt, ob `:max-dt` gilt (kern 7 Nr. 4), und später `E-TAKT-02` (E13, bei NI). Unter B ließe sich keine exakte Island schreiben, und fünf Programme des Korpus und neun Fälle der Probe wären Fehler (F32, F36, F45, F64, F65, F66, F67, W08, G14).
- Was NL einmal anders schreibt, hält bis dahin an einem Kasten; die Programme bleiben, was sie sind.
- Eine feste Folge trägt keine Bedeutung. Jedes Wort kann nur einmal stehen, also ist ein Kopf in jeder Folge eindeutig.

**Gegenposition.** B hält sich am engsten an FORM-01: Was kein entschiedener Text nennt, ist ein Fehler. `:replicate` ist ein Wort aus v0.2, und ob NL es so behält, ist offen; unter A wäre es schon eingeführt. C macht Köpfe gleich lesbar und ändert kein Programm.

**Folgen unter A (die du nicht genannt hast).**

1. Hinter `:tick` steht ein Literal: eine positive ganze Zahl, `:display` oder `(block n :of f)` mit positiven ganzen Zahlen n und f. Ein Ausdruck dort ist `E-FORM-03` (kern 3 Nr. 9: „eine Rastergröße ja, ein Typ oder ein Takt nein“), ebenso `:tick 29.97` (Lesart: kern 2 Nr. 8 zeigt nur ganze Zahlen).
2. `:block n` steht nur, wenn hinter `:tick` eine Zahl steht, mit einer positiven ganzen Zahl n. Eine solche Island heißt Island im Sample-Takt und rechnet in Blöcken (Z8).
3. Ein Eingang braucht kein `:from`: Sechs Eingänge im Korpus haben keines, alle Events (in `01-julia`, `projekt/welt`, F04, F08 und W06). Er bekommt dann nur, was Aktionen der Show an ihn senden (Kasten `sources`).
4. Der Körper ist eine Folge nach LET-05: Vor dem letzten Ausdruck steht, was den Typ `Unit` hat.
5. Wie die Einträge unter `:in` und `:out` aussehen, sagen N4 und P3.

### F2 Welche Sendezeit trägt eine Nachricht aus einer Island auf dem Raster?

**Empfehlung A:** die Zeit des Ticks, der sie sendet (ISLAND-02). In einer Island im Sample-Takt ist der Tick ein Sample, und jede Nachricht trägt die Zeit ihres Samples.

**Warum es offen ist.** Die Zustellung hängt an der Sendezeit: „erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist“ (kern 7 Nr. 6). Entschiedener Text sagt sie nur für den Bildtakt: „Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens.“ (E15). Für das Raster sagt es NF Abschnitt 6 Punkt 2, der vorgelegt und nicht entschieden ist; ISLAND-02 ist darum eine Deutung.

**Antworten.**

- **A** Die Zeit des Ticks; im Sample-Takt die des Samples.
- **B** Der Zeitpunkt des Rechnens, wie im Bildtakt; im Sample-Takt der Beginn des Blocks, für alle Samples darin.
- **C** Die spätere der beiden Zeiten.

**Beispiele.** Die Island `a` zählt ihre Ticks und sendet die Zahl; `c` liest sie mit 50 Hz als `(port a n)`.

```
(defisland a :tick 120
  :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)]
    (send k -> n)))
```

| Ablauf | A | B | C |
| --- | --- | --- | --- |
| Alles pünktlich. Tick 1 von `c` (20 ms) liest | 2 | 2 | 2 |
| `a` rechnet Tick 2 (16,667 ms) erst von 21,667 bis 22 ms, `c` beginnt Tick 1 (20 ms) erst um 23 ms. Tick 1 von `c` liest | 2 | 1 | 1 |
| Die Island `klang` mit `:tick 48000 :block 256` sendet in jedem Sample dessen Nummer an einen Wert-Port, alles pünktlich: Block 6 (Samples 1536 bis 1791) beginnt bei 32,0 ms. Eine Island mit 60 Hz liest in Tick 2 (33,333 ms) | 1599 | 1791 | 1599 |

In der zweiten Zeile trägt die Nachricht von Tick 2 unter A 16,667 ms; Tick 1 von `c` liegt danach und hat um 22 ms, als sie abgeht, noch nicht begonnen. Unter B und C trägt sie 21,667 ms; Tick 1 liegt davor, sie geht an Tick 2. In der dritten Zeile tragen unter A die Samples 1536 bis 1599 Zeiten bis 33,3125 ms; Sample 1600 liegt genau bei 33,333 ms, nicht davor, und geht an Tick 3. Unter B tragen alle 256 Nachrichten des Blocks 32,0 ms und gehen an Tick 2.

**Gründe für A.**

- Was ein Empfänger liest, hängt am Programm und an den Takten, nicht daran, wie schnell der Sender gerade rechnet. Eine Verspätung ändert die Lesung nur, wenn die Nachricht erst ankommt, nachdem der Tick des Empfängers begonnen hat.
- E13 sagt für Events an eine Klang-Island mit `:offset`: „stimmt ihr Abstand auf das Sample“. Das geht nur, wenn die Sendezeit am Tick hängt; unter B schwankt sie mit der Rechenzeit des Senders (F8).
- E13 sagt: „Innerhalb der Island ändert die Blockgröße nichts am Ergebnis; zwischen Islands bestimmt sie, wann Nachrichten ankommen.“ Unter B bestimmte sie auch, welche Werte ankommen (dritte Zeile).

**Gegenposition.** B ist dieselbe Regel wie im Bildtakt (E15), für jede Island eine. Unter A trägt die Nachricht einer verspäteten Island eine Zeit, die schon vorbei ist, wenn sie abgeht. C nimmt die Zeit des Ticks, solange die Island pünktlich ist, und sonst die wirkliche.

**Folgen unter A (die du nicht genannt hast).**

1. ISLAND-02 wird mit dem Merge entschieden, wie es ist.
2. ISLAND-06 folgt: Die Ticks einer Island liegen in der Folge ihrer Zeiten (Z3).
3. In einer Island im Sample-Takt ist jedes Sample ein Tick: Die Ticks eines Blocks beginnen zusammen mit dem Block, was ein Tick sendet, geht ab, wenn er fertig ist (ISLAND-07), und jede Nachricht trägt die Zeit ihres Samples (Z8).
4. Die Island `show` liegt auf dem Raster, mit 120 Hz; ihre Nachrichten tragen die Zeit ihres Ticks (Z9).

### F3 Welcher Zeitpunkt ist „der Zeitpunkt des Rechnens“ im Bildtakt?

**Empfehlung A:** der Beginn des Rechnens, also der Augenblick, in dem der Tick seine Eingänge liest (ISLAND-05).

**Warum es offen ist.** E15: „Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens.“ Rechnen dauert, ein Zeitpunkt ist ein Punkt. Was ein Tick sendet, geht ab, wenn er fertig ist (ISLAND-07); die Sendezeit kann der Beginn, das Ende oder etwas anderes sein. A und B verengen den Satz, C ändert ihn.

**Antworten.**

- **A** Der Beginn des Rechnens.
- **B** Das Ende des Rechnens, wenn die Nachrichten abgehen.
- **C** `now`, die Show-Zeit, für die das Bild gerechnet wird (E13). Das ändert E15.

**Beispiele.** `analyse` rechnet im Bildtakt, `licht` liest ihren Ausgang mit 80 Hz:

```
(defisland analyse :tick :display
  :out [(hell Float :init 0.0)]
  (send 0.5 -> hell))

(defisland licht :tick 80
  :out [(pegel Float :init 0.0)]
  (send (port analyse hell) -> pegel))
```

Das Bild für 16,667 ms (`now`) sendet 0.5. Welcher Tick von `licht` liest es?

| Ablauf | A | B | C |
| --- | --- | --- | --- |
| `analyse` rechnet von 11 bis 14 ms; `licht` beginnt Tick 1 (12,5 ms) pünktlich | Tick 2 | Tick 2 | Tick 2 |
| wie oben, aber `licht` beginnt Tick 1 erst um 15 ms | Tick 1 | Tick 2 | Tick 2 |
| `analyse` rechnet von 5 bis 8 ms; `licht` pünktlich | Tick 1 | Tick 1 | Tick 2 |

In der ersten Zeile liegt Tick 1 unter A nach der Sendezeit 11 ms, hat aber um 14 ms, als die Nachricht abgeht, schon begonnen; sie geht an Tick 2 (ISLAND-05). In der zweiten hat er um 14 ms noch nicht begonnen. Im Modell rechnet jeder Tick ohne Dauer zu seiner Zeit (siehe „Zeiten in den Beispielen“); dort geben alle drei Antworten dasselbe. Im Korpus hat keine Island im Bildtakt einen Ausgang, in der Probe zwei (F36, W08).

**Gründe für A.** Der Beginn ist der Augenblick, an dem feststeht, was der Tick liest (ISLAND-05). Eine Nachricht, die zu dieser Zeit gesendet heißt, trägt den Stand dessen, was sie gelesen hat. Unter B gewänne ein Empfänger nichts: Was er bekommt, ist nicht neuer, nur später datiert. C datiert nach vorn: Das Bild für 16,667 ms gälte als zu dieser Zeit gesendet, auch wenn es um 5 ms fertig ist, und `licht` bekäme es erst in Tick 2.

**Gegenposition.** B ist der Augenblick, in dem die Nachricht wirklich abgeht; zwischen Sendezeit und Abgang liegt dann nichts. C hängt nur an der Show-Zeit, nicht an der Last, wie A auf dem Raster.

**Folgen unter A (die du nicht genannt hast).**

1. Die Sendezeiten einer Island im Bildtakt steigen: Ein Tick beginnt erst, wenn der vorige fertig ist. ISLAND-06 gilt also auch für sie.
2. Im Modell ohne Bildschirm rechnet eine Island im Bildtakt mit Takt 60 auf dem Raster (Z15); ihre Sendezeit ist dort die Zeit ihres Ticks.

### F4 Welche feste Kennung ordnet die Islands? (NR-46)

**Empfehlung: Antwort 1,** der Name der Island, in der Folge seiner Zeichen (nach ihren Codepunkten).

**Warum es offen ist.** ISLAND-08 (ADR-0041 N9): „Ein Tick liest seine Nachrichten nach der Island des Senders geordnet und die einer Island in der Folge des Sendens.“ Nach welcher Kennung die Islands geordnet werden, fragt NR-46. ADR-0041 nimmt Antwort 1 von NR-16 an, und die verlangt „eine feste Kennung je Island, die einen Swap übersteht“. Der Name übersteht jeden Swap außer dem Umbenennen; die Empfehlung verengt also, was ADR-0041 verlangt. Zugleich trägt die Antwort jede Lesung von Nachrichten aus mehr als einer Island.

**Antworten** (wie in NR-46).

1. **Der Name der Island,** in der Folge seiner Zeichen. Er steht im Text, auch für `main`, `show` und `system`. Wer eine Island umbenennt (nach E16 mit Hinweis), ändert die Folge, in der andere Islands lesen.
2. **Die Stelle ihrer Definition im Text.** Wer zwei Definitionen vertauscht, ändert die Folge; `main`, `show` und `system` brauchen ihren Platz von anderswo.
3. **Ein Handle, den die Runtime beim ersten Lauf vergibt** und im Journal hält. Er übersteht jeden Swap; das Programm allein sagt die Folge nicht, und Islands, die zusammen zum ersten Mal laufen, brauchen dafür eine Folge, etwa nach Antwort 1.

**Beispiele.** `licht` und `ton` senden mit 120 Hz Events: `licht` die Nummer ihres Ticks, `ton` dieselbe plus 100. `main` liest `(merge (port licht e) (port ton e))`; `merge` kommt mit dem Paket Sammlungen. Tick 1 von `main` (16,667 ms) bekommt von beiden die Ticks 0 und 1.

```
(defisland licht :tick 120
  :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)]
    (send k -> e)))

(defisland ton :tick 120
  :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)]
    (send (+ k 100) -> e)))
```

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| wie oben, beim Start | 0, 1, 100, 101 | 0, 1, 100, 101 | 0, 1, 100, 101 (Handles beim Start nach Antwort 1) |
| nach einem Swap, der `ton` in `audio` umbenennt | 100, 101, 0, 1 | 0, 1, 100, 101 | 0, 1, 100, 101 |
| nach einem Swap, der die beiden Definitionen vertauscht | 0, 1, 100, 101 | 100, 101, 0, 1 | 0, 1, 100, 101 |

**Gründe für Antwort 1.** Das Programm allein sagt die Folge, ohne Journal; wer nachrechnet, braucht nichts außer dem Text. ND hält Identität über Fassungen schon an Namen (eine Stelle beginnt mit der Island, N8), und ein Umbenennen braucht nach E16 ohnehin einen Hinweis.

**Gegenposition.** Antwort 3 erfüllt ADR-0041 ohne Ausnahme: Kein Swap ändert, was andere Islands lesen. Dafür braucht, wer nachrechnet, das Journal, und für den ersten Start doch Antwort 1.

**Folgen unter Antwort 1 (die du nicht genannt hast).**

1. NR-46 ist beantwortet, und ISLAND-08 hält nicht mehr an: Das Modell ordnet nach dem Namen.
2. Dass ein Umbenennen die Folge ändert, in der andere Islands lesen, ist für den Hinweis aus E16 vorgemerkt (ND).
3. `main`, `show` und `system` ordnen sich mit ihrem Namen ein.

### F5 Was gilt an einem Wert-Port ohne Startwert?

**Empfehlung A:** Liest ein Programm einen Wert-Port einer Island, und steht weder am Leser noch am Port ein `:init`, ist das ein Fehler beim Übersetzen, `E-PORT-02`. Deklarationen und Geräte fallen nicht darunter: Sie sind Quellen und liefern immer einen Wert (NE1 Punkt 2). Das beantwortet NR9 mit Nein.

**Warum es offen ist.** kern 7 Nr. 7: „vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler.“ Welcher Fehler, sagt der Satz nicht: einer beim Übersetzen oder einer zur Laufzeit im ersten Tick. NR9 in `formal.md` fragt: „Gilt "sonst ist es ein Fehler" auch für Ports von Deklarationen und Geräten?“ NE1 Punkt 2 sagt dazu: „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz (`:else` an der Deklaration oder am Lesen), sonst den neutralen ihres Typs (durchsichtiges Bild, Stille, keine Events).“ Und im Korpus trägt kein Wert-Port und kein Leser ein `:init`; `formal.md` (Zeile 200) zählt 14 Stellen und nennt das „auch eine Frage an den Entwurf (NG)“. Unter A werden sie Fehler. Ob der Satz das so meint, ist der Zweifel.

**Antworten.**

- **A** Fehler beim Übersetzen, `E-PORT-02`: an jedem Lesen eines Wert-Ports einer Island ohne `:init` am Leser oder am Port, und an jedem Eingang im Kopf ohne `:init` am Eingang oder am Port. Deklarationen und Geräte sind Quellen nach NE1 Punkt 2 (Kasten `sources`).
- **B** Kein Fehler: Vor der ersten Nachricht gilt der neutrale Wert des Typs. Das ändert kern 7 Nr. 7.
- **C** Ein Fehler zur Laufzeit: Bis zur ersten Nachricht fehlt der Wert, wie nach einem Scheitern (NE 5.2b). Das widerspricht kern 3 Nr. 8: „Was Fuga-Code liest, steht im Tick fest und hat immer einen Wert.“

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| Probe F70: `leser` (60 Hz) hat den Eingang `(zahl Float :from welt)` ohne `:init`; `welt` (120 Hz) sendet 1.0, `leser` sendet das Doppelte | `E-PORT-02` am Eingang | sendet 0.0, dann 2.0 | sendet in Tick 0 nichts, dann 2.0 |
| Probe F40: `main` liest `(port welt zahl)` ohne `:init` | `E-PORT-02` | liest in Tick 0 den Wert 0.0 | in Tick 0 fehlt der Wert, die Ausgabe bleibt aus |
| Probe G15: `:init` am Eingang, `:init` am Port, ein Eingang mit Events | gültig; Tick 0 liest 0.0, 0.0 und keine Events | wie A | wie A |
| `01-julia`: `main` liest `(port world strokes)`, `strokes` hat kein `:init` | `E-PORT-02`; mit `:init (list Stroke)` am Port oder am Leser gültig | Tick 0 zeichnet eine leere Leinwand | in Tick 0 bleiben beide Ausgaben aus |
| SZ-02 `(port klang pegel)`, SZ-05 `(port logik naehe)` und `(port logik heute)`, SZ-07 `(port ablauf betrieb)` und `(port ablauf licht)`, alle in `main` | `E-PORT-02` an jeder Stelle | im ersten Tick neutrale Werte | im ersten Tick fehlen sie |
| `36-bedienung`: der Eingang `(finger (List TouchPoint) :from tisch)`, `tisch` ist ein Gerät | gültig; vor dem ersten Wert die leere Liste (Kasten `sources`) | wie A | wie A |

In G15 rechnet `leser` danach mit `+` über drei Argumente; dort hält das Modell am Kasten `signatures`.

**Gründe für A.** Es ist der Satz, wie er steht, und mit kern 3 Nr. 8 die einzige Art Fehler, die ihm nicht widerspricht. Der Fehler kommt, bevor etwas läuft, und nennt, was fehlt; die Probe meldet ihn schon so (F40, F70). Für Quellen sagt NE1 Punkt 2 ausdrücklich, was sie liefern; dort gibt es keinen ersten Tick ohne Wert.

**Gegenposition.** Der Korpus hält es anders: Kein einziges Programm schreibt ein `:init`, und `formal.md` fragt, ob der Entwurf das wollte. B lässt alle Programme gültig und gibt jedem Port einen Wert wie einer Quelle. C ließe sie gültig und machte den ersten Tick sichtbar unvollständig.

**Folgen unter A (die du nicht genannt hast).**

1. Event-Ports brauchen kein `:init`: Vor der ersten Nachricht kommen keine Events.
2. NR9 ist mit Nein beantwortet.
3. Ein Wert-Eingang ohne `:from` braucht ein `:init` am Eingang (F1 Folge 3).
4. Ein `:init` am Leser geht dem am Port vor.
5. Die 14 Stellen aus `formal.md` und die fünf in SZ-02, SZ-05 und SZ-07 werden erwartete Befunde (ADR-0037).

### F6 Was liest ein Control vor der ersten Nachricht aus `show`?

**Empfehlung A:** den `:default` seiner Deklaration.

**Warum es offen ist.** kern 7 Nr. 8: „Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz).“ E15: „mindestens ein eigener Tick später“. In ihrem ersten Tick hat also jede Island noch keine Nachricht aus `show`, und nach kern 7 Nr. 7 gälte der Startwert am Leser oder am Port, „sonst ist es ein Fehler“. Controls tragen kein `:init`, sondern `:default`: Alle 62 Deklarationen `Control` im Korpus haben einen, und keines der 69 Lesen `(control …)` in 35 Dateien hat ein `:init`. N11 trennt die beiden Wörter: „`:init`: womit etwas beginnt. Port vor der ersten Nachricht…“ und „`:default`: was gilt, solange nichts angegeben ist. Control ohne Beitrag…“. Dass der `:default` auch vor der ersten Nachricht gilt, sagt kein Satz; die Empfehlung macht eine Ausnahme von kern 7 Nr. 7.

**Antworten.**

- **A** Vor der ersten Nachricht aus `show` liest `(control c)` den `:default`; ein `:init` am Leser geht vor.
- **B** Wie jeder Port: Ohne `:init` am Leser ist es `E-PORT-02` (unter F5 A), an 69 Stellen in 35 Dateien des Korpus und an zehn in den Szenarien SZ-01 bis SZ-04 und SZ-06.
- **C** Der neutrale Wert des Typs.

**Beispiele.** `(Control helligkeit :default 0.8 :range [0 1])`. Der Fader steht beim Start auf 0.3, und `show` gibt das von ihrem Tick 0 an weiter.

| Leser von `(control helligkeit)` | A | B | C |
| --- | --- | --- | --- |
| `main`, Tick 0 und 1 | 0.8, 0.3 | `E-PORT-02`; mit `(control helligkeit :init 0.8)` 0.8, 0.3 | 0.0, 0.3 |
| eine Island mit 120 Hz, Tick 0, 1 und 2 | 0.8, 0.3, 0.3 | `E-PORT-02`; mit `:init 0.8` wie A | 0.0, 0.3, 0.3 |

**Gründe für A.** N11 sagt, wofür `:default` da ist: „was gilt, solange nichts angegeben ist“. Kein Programm muss sich ändern, und das Licht beginnt mit dem Wert, den die Deklaration nennt, statt mit Schwarz.

**Gegenposition.** B behandelt Controls wie jeden anderen Port, eine Regel ohne Ausnahme. Es kostet 69 Stellen, an denen ein `:init` neben dem `:default` steht, meist mit demselben Wert.

**Folgen unter A (die du nicht genannt hast).**

1. Ein `:init` am Leser geht dem `:default` vor.
2. Ein Control ohne `:default` fällt unter die Regel der Ports (F5); ob `:default` Pflicht ist, entscheidet NK.
3. Das Modell liest von einer Deklaration `Control` nur den Namen und `:default`; alles andere hält am Kasten `library` bis NK.

### F7 Was steht hinter `->`?

**Empfehlung A:** ein Ziel, und Ziele sind ein eigener Namensraum. Im Körper einer Island ist ein Ziel ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`. Namen aus einem `let`, Parameter und Eingänge sind keine Ziele und verdecken keines. Ein Ziel, das es nicht gibt, ist `E-PORT-04`. Auf oberster Ebene, in `main`, sagt das Paket nicht, was ein Ziel ist: Ob `main` Ports hat, die niemand deklariert, gehört zu NH (kern 10.3: „`main` und implizite Ports (K11, K12, P.3)“). Dort hält ein Ziel, das keine Deklaration ist und nicht `show` oder `system`, am Kasten `main-ports`. So bekommen die Beispiele von ADR-0041 und der EFFECT-Regeln, die auf oberster Ebene an ein nirgends deklariertes `p` senden, kein neues Urteil; sie halten nur an einem anderen Kasten.

**Warum es offen ist.** kern 2 Nr. 9: „`(send wert -> port)` (W10).“ LET-08 (Satz von ADR-0031): „Eine Bindung verdeckt im ganzen `let`, was derselbe Name ohne Bindung meint.“ Neunmal in acht Programmen des Korpus bindet ein `let` den Namen eines eigenen Ausgangs und sendet den Wert dorthin: `(send strokes -> strokes)` in `01-julia` (Zeile 49), `15-strich-leben`, `38-ausfall`, `projekt/welt` und W06, `(send betrieb -> betrieb)` in `16-abend`, `(send blobs -> blobs)` in `34-protokolle`, `(send karten -> karten)` und `(send name -> name)` in `36-bedienung`; dazu SZ-05 `(send heute -> heute)` und SZ-07 `(send betrieb -> betrieb)`. Ist das Ziel ein gewöhnlicher Name, verdeckt die Bindung den Ausgang. Die Empfehlung macht eine Ausnahme von LET-08.

**Antworten.**

- **A** Ziele sind ein eigener Namensraum, wie oben.
- **B** Hinter `->` steht ein gewöhnlicher Name, und LET-08 gilt: An den elf Stellen ist das Ziel der gebundene Wert und kein Ziel, `E-PORT-04`.
- **C** Ein `let` in einer Island darf den Namen eines eigenen Ausgangs nicht binden: `E-NAME-02` an der Bindung, an denselben elf Stellen.

**Beispiele.** Im Körper der Island `world` aus `01-julia`, mit dem Ausgang `strokes` und den Eingängen `pen` und `cmd`:

| Körper | A | B | C |
| --- | --- | --- | --- |
| `(let [strokes (fold …)] … (send strokes -> strokes))` | sendet die Liste an den Ausgang `strokes` | `E-PORT-04` | `E-NAME-02` an der Bindung |
| `(let [y (list Stroke)] (send y -> strokes))` | sendet die leere Liste | wie A | wie A |
| `(send (list Stroke) -> liste)`, es gibt kein Ziel `liste` | `E-PORT-04` | `E-PORT-04` | `E-PORT-04` |
| `(send (list Stroke) -> pen)`, `pen` ist ein Eingang | `E-PORT-04` | `E-PORT-04` | `E-PORT-04` |

**Gründe für A.** Kein Programm ändert sich. `->` trennt im Text schon, was ein Wert ist und was ein Ziel; ein Ziel ist nie ein Wert, den man rechnet. EFFECT-07 zählt die Ziele eines Operators schon als eigene Art auf: „an Deklarationen, die Nachrichten annehmen, an `show` und an `system`, nicht an die Ports einer Island.“

**Gegenposition.** B ist eine Regel weniger: Namen gelten überall gleich. Wer `(send strokes -> strokes)` liest, sieht nicht sofort, dass zweimal Verschiedenes gemeint ist; C erzwingt verschiedene Namen.

**Folgen unter A (die du nicht genannt hast).**

1. Unter `:in` steht ein Name höchstens einmal, unter `:out` auch (`E-NAME-02`). Ein Eingang und ein Ausgang dürfen gleich heißen: Eine Island, die einen Wert unter demselben Namen weitergibt, schreibt `(send x -> x)`.
2. Heißen ein Ausgang und eine Deklaration gleich (`wetter` in `34-protokolle`), ist das Ziel zweideutig; das wird die Frage NR-58 (NH).
3. In einem `defop` gilt EFFECT-07: Die Ports einer Island sind dort keine Ziele.
4. Hinter `->` steht ein Name, kein Ausdruck: `(send 1.0 -> (if c a b))` ist `E-FORM-03` (Lesart aus kern 2 Nr. 9).

### F8 Gilt `:offset`, wo es nicht steht?

**Empfehlung A:** Ja. Events an eine Island im Sample-Takt kommen ohne Angabe eine Blocklänge später an, und ihr Abstand stimmt auf das Sample; `:offset n` setzt n Samples, `:offset 0` rastert auf Blöcke.

**Warum es offen ist.** E13: „Events an eine Klang-Island: mit `:offset` (Standard eine Blocklänge) stimmt ihr Abstand auf das Sample, sonst sind sie auf Blöcke gerastert.“ Der Satz trägt zwei Lesarten. „Standard“ kann heißen, was gilt, wo nichts steht; so steht es in E13 und E15 überall sonst: `:max-dt` „(Standard 100 ms)“, `:latest` „(Standard, …)“, die Island `show` „(Standard 120 Hz)“, `:tick :display` als „Standard für `main`“. Oder es heißt, welchen Wert `:offset` hat, wenn es ohne Zahl steht, und „sonst“ meint: wo es nicht steht.

**Wie die Zustellung mit `:offset` geht, unter beiden Antworten.** Eine Nachricht mit der Sendezeit s geht an das erste Sample nach s plus Offset, dessen Block noch nicht begonnen hat (ISLAND-03 und ISLAND-05 für Blöcke, Z8).

**Antworten.**

- **A** Ohne Angabe gilt eine Blocklänge; `:offset n` setzt n Samples; `:offset 0` rastert.
- **B** Nur wo `:offset` steht: `:offset true` heißt eine Blocklänge, `:offset n` n Samples; ohne Angabe sind Events auf Blöcke gerastert.

**Beispiele.** `takt` (120 Hz) sendet in Tick 2 (16,667 ms, Sample 800) und Tick 4 (33,333 ms, Sample 1600) je eine Note an `klang` (`:tick 48000 :block 256`); alles pünktlich. Die Note erreicht `klang` bei:

| Angabe am Eingang von `klang` | A | B |
| --- | --- | --- |
| keine | Sample 1057 und 1857, Abstand 800 | Sample 1024 und 1792, Abstand 768 |
| `:offset 256` | 1057 und 1857 | 1057 und 1857 |
| `:offset 0` | 1024 und 1792 | 1024 und 1792 |
| `:offset 100` | 1024 und 1792: zu klein, der Block von Sample 901 hat um 16,667 ms schon begonnen | wie A |

Unter A gilt für die erste Note 800 plus 256 gleich 1056; das erste Sample danach ist 1057, in Block 4 (ab Sample 1024, 21,333 ms), der um 16,667 ms noch nicht begonnen hat. Unter B liegt Sample 801 in Block 3, der um 16,0 ms begonnen hat, also kommt sie mit dem ersten Sample von Block 4 an, 1024.

SZ-02 erwartet für eine Taste bei Sample 1000 (20,833 ms): „Ton setzt im selben Block ein“. Wie ein Gerät seine Events datiert, gehört zu NG. Trüge die Taste ihre Zeit als Sendezeit, käme sie unter A bei Sample 1257 an, unter B bei 1024, beide in Block 4; Block 3, in dem Sample 1000 liegt, hat um 16,0 ms begonnen. „Im selben Block“ geht unter keiner Antwort.

**Gründe für A.** „Standard“ heißt in E13 und E15 überall: was gilt, wo nichts steht. Unter A ist der Abstand zweier Noten eines Sequencers auf das Sample genau, ohne dass jemand daran denken muss; das kostet eine Blocklänge Verzögerung, 5,333 ms bei 256.

**Gegenposition.** B liest „sonst“ wörtlich. Für Tasten, die live gespielt werden, zählt die Verzögerung mehr als der Abstand; ohne Offset kommt eine Note im Mittel eine halbe Blocklänge früher an.

**Folgen unter A (die du nicht genannt hast).**

1. `:offset` steht nur an Events in eine Island im Sample-Takt, am Eingang im Kopf oder an `port`; anderswo ist es `E-FORM-03`. Wert-Ports bekommen keinen Offset.
2. Der Wert ist eine ganze Zahl von Samples, mindestens 0.
3. Die Zeile „Ton setzt im selben Block ein“ in SZ-02 wird mit dem Bau berichtigt (die Note setzt im nächsten Block ein).

### F9 Dürfen zwei `send` an denselben Wert-Port in einem Tick gehen?

**Empfehlung A:** Ja. `:latest` liest den letzten in der Folge der Wirkungen (EFFECT-14), `:all` jeden in dieser Folge.

**Warum es offen ist.** kern 7 Nr. 7: „Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele (E15, F20).“ F20 zeigt zwei Islands, die an denselben Port senden. Ob zwei `send` derselben Island in einem Tick zwei Schreiber sind, sagt der Satz nicht. ADR-0041 hat es ausdrücklich offengelassen („zwei `send` an denselben Wert-Port im selben Tick“) und gibt zugleich als Beispiel für die Folge der Wirkungen `(let [_ (send 1 -> p)] (send 2 -> p) (warne "x"))`, das „sendet 1, dann 2, dann die Warnung“. Im Korpus sendet keine Island zweimal an denselben Wert-Port.

**Antworten.**

- **A** Erlaubt; `:latest` liest den letzten, `:all` jeden in der Folge des Sendens.
- **B** Ein Fehler beim Übersetzen, `E-PORT-01`, wenn zwei `send` an denselben Wert-Port im selben Tick laufen können.
- **C** Erlaubt, aber `check` gibt einen Hinweis.

**Beispiele.** Der Ausgang `p` hat den Typ `Float`; ein Leser liest `:latest`, einer `:all`.

| Körper der sendenden Island | A | B | C |
| --- | --- | --- | --- |
| `(send 1.0 -> p)` und danach `(send 2.0 -> p)`, zwei Ausdrücke des Körpers (LET-05) | `:latest` 2.0; `:all` 1.0, 2.0 | `E-PORT-01` | wie A, mit Hinweis |
| `(if hoch (send 1.0 -> p) (send 0.0 -> p))` | je nach `hoch` 1.0 oder 0.0 | wie A | wie A, kein Hinweis |
| `(when hoch (send 1.0 -> p))` und danach `(when tief (send 0.0 -> p))`, beide wahr | `:latest` 0.0; `:all` 1.0, 0.0 | `E-PORT-01` | wie A, mit Hinweis |

**Gründe für A.** `:all` ist schon „ein Eintrag pro `send` seit dem vorigen eigenen Tick“ (E15); zwischen zwei Ticks eines langsamen Lesers liegen ohnehin viele `send`. Die Folge legt EFFECT-14 fest, also hält ZS-10. „Schreiber“ ist in F20 eine Island.

**Gegenposition.** B nimmt „genau einen Schreiber“ streng: Ein Wert-Port trägt je Tick einen Wert. Wer zweimal sendet, hat sich meist vertan; C sagt es ihm, ohne es zu verbieten.

**Folgen unter A (die du nicht genannt hast).**

1. „Schreiber“ in kern 7 Nr. 7 ist eine Island oder eine Quelle. `E-PORT-01` gilt, wenn zwei Islands an denselben Wert-Port senden; das geht nur über `:to` an einem Ausgang (F20), und `:to` hält am Kasten `sources`.

## Kleine Fragen

Jede dieser Fragen hat eine Antwort, die ich empfehle; keine bekommt eine Karte (siehe „Einteilung“). Die Hinweise aus kern 7 Nr. 11 und 12 standen in der ersten Fassung als P9 und P10; sie gehören jetzt zu den Hinweisen von `check` (siehe „Nicht in diesem Paket“). Willst du eine davon auf einer Karte, bekommt sie eine (ADR-0047 Satz 2).

| Nr | Frage | Empfehlung |
| --- | --- | --- |
| P1 | Wie darf eine Island heißen, und wo steht `defisland`? | nicht `main` oder `system` (`E-NAME-05`), `show` hält bei NL; zwei Islands mit einem Namen sind `E-NAME-02`; nur auf oberster Ebene (`E-FORM-04`) |
| P2 | Heißt ein Eingang wie der Ausgang seiner Quelle (NR8)? | ja; sonst `E-PORT-03` |
| P3 | Was bedeuten die Angaben eines Eingangs im Kopf? | dasselbe wie an `port`; `:read` und `:init` nur an Wert-Ports |
| P4 | Was darf in einem `:init` stehen? | am Leser, was im Startwert eines `prev` stehen darf; im Kopf nur, was umgebungsfrei ist (`E-FREI-01`) |
| P5 | Was ist `tick-dt` im ersten Tick einer Island? | die Zeit bis zu ihrem zweiten Tick |
| P6 | Was ist `tick-rate` außerhalb eines `every-when`? | überall der Kehrwert von `tick-dt` in Sekunden |
| P7 | Was ist `tick-dt` beim ersten Lauf eines `every-when`? | das äußere `tick-dt` dieses Ticks |
| P8 | Ein Takt, dessen Periode länger ist als `:max-dt` | Hinweis `W-HINWEIS-09` |

### P1 Namen von Islands

**Empfehlung.** Eine Island heißt nicht `main` oder `system`, sonst `E-NAME-05`. Eine Island `show` hält am Kasten `cluster`. Zwei Islands mit demselben Namen sind `E-NAME-02`, wie ein doppelter Name im `let`. `defisland` steht nur auf oberster Ebene, sonst `E-FORM-04`, wie `defop` (DEFOP-06).

**Warum.** `main` und `show` sind eingebaute Islands (kern 7 Nr. 1, 3 und 8), `system` ist ein Ziel von `send` (EFFECT-07), und unter F4 Antwort 1 ordnet der Name. Kein Satz sagt, ob ein Programm diese Namen neu vergeben darf, ob zwei Islands gleich heißen dürfen oder wo `defisland` steht. `11-zwei-rechner` schreibt `(defisland show :tick 60 :replicate :exact :placement :server …)` und meint damit wohl die eingebaute Island `show` auf dem Server. Ob man `show` so einrichten kann, gehört zu NL; bis dahin hält das Programm dort am Kasten `cluster` und bekommt kein Urteil.

**Beispiel.** `(defisland main :tick 60 …)` ist `E-NAME-05`; zweimal `(defisland a …)` ist `E-NAME-02` an der zweiten; `(let [x 1] (defisland a :tick 60 …))` ist `E-FORM-04`.

### P2 Der Name eines Eingangs (NR8)

**Empfehlung.** Ja: `(zahl Float :from welt)` liest den Ausgang `zahl` der Island `welt`. Hat die Quelle keinen Ausgang dieses Namens, ist es `E-PORT-03`, wie beim Lesen mit `port` (Probe F41).

**Warum.** NR8 fragt es (`formal.md` Zeile 191): „Heißt ein Eingang im Kopf einer Island wie der Ausgang seiner Quelle?“ kern 2 Nr. 8 schreibt `(n Typ :from quelle)` und nennt keinen zweiten Namen. Jeder Eingang aus einer Island in Probe und Szenarien heißt wie der Ausgang seiner Quelle (G15, F70, SZ-07); im Korpus kommen die `:from` von Geräten und Deklarationen, bis auf zwei, die eine Island nennen, die in der Datei nicht steht: `ton-fertig` aus `klang` in `16-abend` und `strokes` aus `world` in `35-speichern`. Islands aus anderen Modulen gehören zu NH; das Modell hält dort am Kasten `sources`.

**Beispiel.** In G15 liest der Eingang `fest` den Ausgang `fest` von `quelle`. Hieße er `fix`, wäre es `E-PORT-03`: „Island 'quelle' hat keinen Ausgang 'fix'“.

### P3 Die Angaben eines Eingangs

**Empfehlung.** Ein Eingang `(n Typ :from q angaben…)` liest in jedem Tick wie `(port q n angaben…)`, und sein Name steht im Körper für das Gelesene. Er kennt `:from`, `:init`, `:read` mit `:latest` oder `:all`, und `:offset` (F8). `:read` und `:init` stehen nur an Wert-Ports; an Events ist es `E-FORM-03`. `:read :interpolated` hält am Kasten `library`.

**Warum.** kern 7 Nr. 12 zählt, was im Kopf steht, zu den Eingängen des Ticks. E15 nennt die Lese-Arten am Port; `33-schritte` schreibt `(port physik seil :read :latest)`. Was die Angaben im Kopf bedeuten, sagt kein Satz.

**Beispiel.** `(zahl Float :from welt :read :all)` gibt im Körper unter `zahl` die Events, die `(port welt zahl :read :all)` gäbe. `(e (Events Int) :from welt :init 0)` ist `E-FORM-03`.

### P4 Was in einem `:init` stehen darf

**Empfehlung.** `:init` am Leser, `(port a n :init v)`, gilt wie der Startwert eines `prev`: rein, Lesen erlaubt (kern 9.1, Zeile „Startwert eines `prev`; `:init` einer Sammlung“). `:init` an einem Eingang oder Ausgang im Kopf steht vor jedem Tick fest und ist umgebungsfrei: Was dort liest, Zustand hat oder wirkt, ist `E-FREI-01`. Der Wert hat den Typ des Ports; ein Typfehler dort hält wie jeder andere am Kasten `signatures`.

**Warum.** Der Kopf gehört zu keinem Tick, und ein `:init` dort gilt, bevor ein Leser rechnet. ADR-0042 verlangt Umgebungsfreiheit an Stellen dieser Art: „Wo umgebungsfrei verlangt ist, in Methoden, `Migrate`, `:else` an Feldern und an `Stored` und in Delegates von `Test … :expect`: E-FREI-01“. Der Kopf einer Island ist dort nicht genannt; das ist die Lesart.

**Beispiel.** `(port a n :init (control start))` ist gültig und liest in Tick 0 das Control `start`. `:out [(n Float :init (control start))]` ist `E-FREI-01`. `:out [(n Float :init 0.5)]` ist gültig.

### P5 `tick-dt` im ersten Tick

**Empfehlung.** Im ersten Tick einer Island ist `tick-dt` die Zeit bis zu ihrem zweiten Tick: auf dem Raster die erste Periode, im Bildtakt ohne Bildschirm 1/60 s; außerhalb von `:exact` höchstens `:max-dt`.

**Warum.** kern 7 Nr. 4: „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island“. Im ersten Tick gibt es keinen vorigen, und der Satz sagt dort nichts. Null hieße, dass `tick-rate` unendlich ist; ein fehlender Wert ließe jeden ersten Tick ausfallen, der `tick-dt` braucht. Die Empfehlung kostet: Wer `tick-dt` aufsummiert, wie `alter` in SZ-01 mit `(+ (prev a 0.0) (seconds tick-dt))`, ist von Anfang an eine Periode voraus. Im Bildtakt mit Bildschirm ist die erste Periode die der Anzeige.

**Beispiel.** `tick-rate` im ersten Tick: bei `:tick 120` 120.0, bei `:tick 48000 :block 256` 48000.0, bei `:tick (block 512 :of 48000)` 93.75, im Bildtakt ohne Bildschirm 60.0.

### P6 `tick-rate`

**Empfehlung.** `tick-rate` ist überall der Kehrwert von `tick-dt` in Sekunden, ein `Float`, und nicht der Takt aus dem Kopf.

**Warum.** E14 sagt es für den Körper eines `every-when`: „`tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert.“ Außerhalb nennt `tick-rate` nur kern 3 Nr. 8, unter dem, was ein Operator lesen darf. Die andere Lesart wäre der Takt aus dem Kopf als feste Zahl.

**Beispiel.** Bei `:tick 165` ist die Periode 1.539.490.909 Einheiten und in jedem elften Tick eine mehr (Ticks 10, 21, …); `tick-rate` ist dann 165.00000000974347 oder 164.99999990256518, als Takt aus dem Kopf immer 165.0. Lässt eine Island mit 120 Hz einen Tick aus (Kasten `overrun`), ist `tick-rate` danach 60.0, als Takt aus dem Kopf 120.0. `18-klang` teilt durch `tick-rate` als Abtastrate und bekommt unter beiden 48000.0.

### P7 `tick-dt` beim ersten Lauf eines `every-when`

**Empfehlung.** Beim ersten Lauf ist `tick-dt` im Körper das äußere `tick-dt` dieses Ticks.

**Warum.** E14: „die Summe der äußeren `tick-dt` seit dem letzten Lauf“; beim ersten Lauf gibt es keinen letzten. Mit dieser Lesart bleibt ZS-20 wahr: `(every-when true p)` ist `p`, auch wenn `p` `tick-dt` oder `tick-rate` liest.

**Beispiel.** In einer Island mit `:tick 60` ergibt `(let [t (+ (prev t -1) 1)] (every-when (= (mod t 3) 0) tick-rate))` in den Ticks 0 bis 6: 60.0, 60.0, 60.0, 20.0, 20.0, 20.0, 20.0. Heute hält das Modell daran am Kasten `tick-dt` von `44-every-when`; derselbe Ausdruck mit `t` statt `tick-rate` ergibt dort 0, 0, 0, 3.

### P8 Ein Takt langsamer als `:max-dt`

**Empfehlung.** `check` gibt `W-HINWEIS-09`, wenn die Periode einer Island außerhalb von `:exact` länger ist als ihr `:max-dt`: Ihr `tick-dt` ist dann in jedem Tick kürzer als die Zeit zwischen ihren Ticks.

**Warum.** kern 7 Nr. 4: „Außerhalb von `:exact` gilt `:max-dt`“, E13: „(Standard 100 ms)“. Der Satz gilt auch hier; der Hinweis sagt, dass er jeden Tick trifft. Die langsamste Island im Korpus, `archiv :tick 10` in `35-speichern`, liegt mit 100 ms genau an der Grenze und bekommt keinen.

**Beispiel.** `(defisland langsam :tick 5 :out [(r Float :init 0.0)] (send tick-rate -> r))` sendet 10.0 und bekommt den Hinweis; mit `:replicate :exact` sendet sie 5.0, ohne Hinweis.

## Folgerungen zum Bestätigen

Diese Sätze folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde; wo es eine Lesart ist, steht es dabei. Sie werden Regeln mit Beispielen; die Beispiele stehen unter der Tabelle, die Sätze aus Z1 in einer eigenen Tabelle. Was das Modell an einer Stelle tut, die zu einem anderen Paket gehört, steht in der Spalte „Grund“ unter „Im Modell“ und ist kein Teil des Satzes. Keine bekommt eine Karte; du entscheidest sie mit dem Merge.

| Nr | Satz | Grund |
| --- | --- | --- |
| Z1 | Die entschiedenen Sätze in der Tabelle „Z1 im Einzelnen“ werden wortgleich Regeln, je mit Beispielen. Wo kern anders lautet als E13, E14 oder E15, wird deren Wortlaut die Regel. ISLAND-01, ISLAND-03, ISLAND-04 und ISLAND-08 bleiben, wie sie sind: Das Paket ändert ihren Stand nicht, sie bleiben `proposed`, bis du sie mit ihren Beispielen gesehen hast. | Vorrede von kern: „bei Abweichung gilt er“; AGENTS.md Regeln 8 bis 10; ADR-0043 Satz 8 und „Zusagen“; ADR-0041 zu den Regeln aus N1 bis N13 |
| Z2 | ISLAND-05 wird Regel, wie es ist: „Ein Tick gilt für die Zustellung als gerechnet, sobald er begonnen hat.“ | kern 7 Nr. 6 („der noch nicht gerechnet ist“). Die beiden anderen Lesarten widersprechen entschiedenem Text: „fertig“ verlöre eine Nachricht, die ankommt, während ein Tick rechnet, der seine Eingänge schon gelesen hat (NE 6.6 Punkt 3: „Kein Eingang geht dabei verloren“); „warten“ hielte den Empfänger auf (Punkt 10: „Eine Island hält keine andere auf.“) |
| Z3 | ISLAND-06 wird Regel, wie es ist: „Nachrichten derselben Island liest ein Tick in der Reihenfolge ihrer Sendezeit.“ | folgt unter F2 A und F3 A: Die Sendezeiten einer Island steigen mit ihren Ticks |
| Z4 | `:latest` liest von den Nachrichten, die diesem Tick zugestellt sind, die letzte in der Folge von ISLAND-08; ist ihm keine zugestellt, liest es, was es zuletzt gelesen hat, und vor der ersten Nachricht den Startwert. `:all` liest alle, die diesem Tick zugestellt sind, in dieser Folge, als Events. | E15 („letzter Wert vor dem eigenen Tick“, „ein Eintrag pro `send` seit dem vorigen eigenen Tick“) mit ISLAND-03; E13: „Die Bedeutung von Wert-Ports bleibt "letzter Wert vor dem Tick des Empfängers".“ |
| Z5 | Eine Island darf ihren eigenen Ausgang lesen; sie liest ihn wie jeder Leser, frühestens einen Tick später. | Lesart: kern 10.3 führt es als offen („Was eine Island liest, wenn sie ihren eigenen Port nennt“); kein Satz nimmt es aus, und mit ISLAND-03 und ZS-19 ist es die einzige Lesung ohne neue Regel |
| Z6 | Die Verzögerung summiert sich pro Station. | E15 |
| Z7 | Eine Island mit `:tick (block n :of f)` hat ihren Tick k bei ⌊k·n·254.016.000.000/f⌋, und ein Tick ist ein Block. | E13 („ein Tick ist ein Block als Wert“), ISLAND-01 mit dem Takt f/n; Lesart. Im Modell: Der Typ eines Blocks hält am Kasten `values` (K20) |
| Z8 | In einer Island mit `:tick f :block n` ist jedes Sample ein Tick; die n Ticks eines Blocks beginnen zusammen, wenn der Block beginnt, und was ein Tick sendet, geht ab, wenn er fertig ist. | E13: „Sample-Takt wird in Blöcken ausgeführt; das Gerät zieht nur die Ausführung. Innerhalb der Island ändert die Blockgröße nichts am Ergebnis; zwischen Islands bestimmt sie, wann Nachrichten ankommen.“ Mit ISLAND-05 und ISLAND-07 je Tick; dass die Ticks eines Blocks zusammen beginnen, ist Lesart |
| Z9 | `(control c)` liest wie `(port show c)`, mit `:latest`. `show` rechnet auf dem Raster mit 120 Hz, und ihre Nachrichten tragen die Zeit ihres Ticks. | kern 7 Nr. 8, E15 („eingebaute Island `show` mit festem Takt (Standard 120 Hz)“), F2 A |
| Z10 | Ein gesendeter Wert hat den Typ des Ports; gelesen wird der Typ des Ports, mit `:all` Events dieses Typs. | kern 2 Nr. 8 und 9, E15. Im Modell: Ein Typfehler hält am Kasten `signatures` |
| Z11 | Liest ein Programm mit `port` einen Ausgang einer Island, den es nicht gibt, ist es `E-PORT-03`. | `nd-abschluss.md` Zeile 379: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen, und der Swap wird abgelehnt.“ Probe F41. Im Modell: Ist der erste Name keine Island des Programms, hält es am Kasten `sources` (Geräte, Deklarationen, Islands aus anderen Modulen) |
| Z12 | Ein Event-Port liest die Events, die diesem Tick zugestellt sind, in der Folge von ISLAND-08; ist ihm keines zugestellt, liest er keine. | E2 („Events leben einen Tick, mit Position in der Tick-Ordnung“), E15 („Event-Ports wie in E2“), ISLAND-03 |
| Z13 | Ein Wert vom Typ Events, im Körper eines `every-when` gelesen, ist `E-TAKT-01`: vom Port, aus einem Eingang, über einen aufgerufenen Operator (F30), über eine Funktion, die Events liest oder einfängt (F31), und als Name, der außen gebunden ist. Was außen mit `gather` gesammelt oder zu einem Wert ohne Events gerechnet ist, darf hinein (G05). | kern 7 Nr. 9 mit dem Nachtrag vom 03.12.2026, E14 („außen sammeln, `gather`“). Dass ein außen gebundener Name dazugehört, ist Lesart: Er trägt nur die Events des laufenden Ticks hinein, und Events zwischen zwei Läufen gingen verloren. Im Modell: `gather` hält am Kasten `library`; der Kasten `events` in `44-every-when` löst sich auf |
| Z14 | In einem Zweig, der pausiert, steht die Zeit: Läuft er wieder, ist `tick-dt` dort das äußere `tick-dt` dieses Ticks. | kern 7 Nr. 10 („die Zeit steht“), E14. Im Modell: `tick-rate` rechnet, `tick-dt` als Wert hält am Kasten `time-values`; der Kasten `tick-dt` in `44-every-when` löst sich für `tick-rate` auf |
| Z15 | Eine Island im Bildtakt rechnet ohne Bildschirm mit festem Takt 60 auf dem Raster: Tick k bei ⌊k·254.016.000.000/60⌋. | E13 („ohne Bildschirm fester Takt 60“), ISLAND-01. Im Modell gibt es keinen Bildschirm |
| Z16 | Außerhalb von `:exact` ist `tick-dt` höchstens `:max-dt`, ohne Angabe 100 ms. | kern 7 Nr. 4, E13. Im Modell: Ein geschriebenes `:max-dt` hält am Kasten `time-values` |
| Z17 | Jede Island hat ihren eigenen Zustand. | kern 7 Nr. 1, W5 Regel 2 |
| Z18 | Der Prüfer nennt je Island ihre Eingänge des Ticks, wie NE 8.1 Punkt 3 sie aufzählt: „was von anderen Islands gelesen wurde; Werte und Status von Geräten und Quellen; Events; angekommene `readback`; `now`, `tick-dt`, Show-Zeit“, auch was die Operatoren lesen, die sie aufruft. | kern 7 Nr. 12, NE 8.1 Punkt 3 (`ne-abschluss.md` Zeile 1522). Im Modell: Geräte und Quellen halten am Kasten `sources`, `readback` am Kasten `library` |
| Z19 | Neue Zusage ZS-25: „Jede Nachricht liest höchstens ein Tick ihres Empfängers, und keine geht verloren: Beginnt der Empfänger nach ihrer Ankunft Ticks, deren Zeit nach ihrer Sendezeit liegt, liest einer davon sie.“ Der Treiber `islands.py` legt sie jeder Lesung vor, wie ZS-19. | kern 7 Nr. 6, NE 6.6 Punkt 3; AGENTS.md Regel 13 |
| Z20 | Eine Nachricht an eine Island im Sample-Takt geht an das erste Sample nach ihrer Sendezeit, dessen Block noch nicht begonnen hat; Events dazu mit dem Offset aus F8. | Z8 mit ISLAND-03 und ISLAND-05 |

### Z1 im Einzelnen

Jeder Satz hier steht in entschiedenem Text, wie zitiert, und wird eine Regel. Was schon eine Regel ist, nennt die Spalte „Regel“. kern 2 Nr. 8 und 9 zeigen Schreibweisen und keine Sätze; was sie zeigen, sagen N1 bis N7 und N16, und die Regeln dort zitieren sie.

| Nr | Wortlaut | Quelle | Regel | Beispiel |
| --- | --- | --- | --- | --- |
| Z1.1 | „Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen).“ | W5 Regel 2 (kern 7 Nr. 1) | neu | Z17; ein `prev` auf oberster Ebene liegt in `main` (TICK-01) |
| Z1.2 | „Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60).“ | E13 (kern 7 Nr. 2) | neu | `(defisland a :tick 120 :tick :display …)` ist `E-FORM-03` (N1) |
| Z1.3 | „Die Formel "Tick k bei ⌊k·254.016.000.000/f⌋" gilt für das Raster.“ | E13 | ISLAND-01 | Tick 3 bei 120 Hz liegt bei 25 ms |
| Z1.4 | „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island.“ | E13 (kern 7 Nr. 4) | neu | `tick-rate` in Tick 1 einer Island mit 120 Hz: 120.0 |
| Z1.5 | „Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms).“ | E13 (kern 7 Nr. 4) | neu (Z16) | P8: `langsam` sendet 10.0, mit `:replicate :exact` 5.0 |
| Z1.6 | „Zustellregel: erster Empfänger-Tick nach der Sendezeit, der noch nicht gerechnet ist“ | E13 (kern 7 Nr. 6) | ISLAND-03 | F2, erste Zeile |
| Z1.7 | „Kein Lesen im selben Tick zwischen Islands“ | E15 (kern 7 Nr. 6) | ZS-19 | Z19 |
| Z1.8 | „Verzögerung summiert sich pro Station“ | E15 | neu (Z6) | Z6 |
| Z1.9 | „Islands rechnen parallel.“ | E15 | ISLAND-04 | F2, zweite Zeile |
| Z1.10 | „Wert-Ports haben im Kern zwei Lese-Arten: `:latest` (Standard, letzter Wert vor dem eigenen Tick) und `:all` (ein Eintrag pro `send` seit dem vorigen eigenen Tick, als Events mit Sendezeit).“ | E15 (kern 7 Nr. 7) | neu (mit Z4) | Z4 |
| Z1.11 | „vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler.“ | kern 7 Nr. 7; E15 sagt noch `:start`, was N11 in `:init` geändert hat | neu (mit N11 bis N13) | F5 |
| Z1.12 | „Mehrere Schreiber: Wert-Port Fehler, Event-Port erlaubt.“ | E15 (kern 7 Nr. 7) | neu (mit N22) | F20 und G07 halten am Kasten `sources` (`:to`); F9: zwei `send` einer Island sind ein Schreiber |
| Z1.13 | „Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz). Ein Control zu lesen ist Port-Lesen (`:latest`, mindestens ein eigener Tick später; `:interpolated` für Zahlen).“ | E15 (kern 7 Nr. 8) | neu, zwei Regeln (mit Z9) | Z9; `:interpolated` hält am Kasten `library` |
| Z1.14 | „Keine automatische Glättung“ | E15 (kern 7 Nr. 8) | neu | `main` liest den Fader in Tick 3 mit dem neuen Wert, ohne Zwischenwert (Z9) |
| Z1.15 | „`tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert.“ | E14 (kern 7 Nr. 9) | neu (mit P7) | Z14, zweite Folge |
| Z1.16 | „Events direkt im Körper zu lesen ist ein Fehler (außen sammeln, `gather`).“ Dazu kern 7 Nr. 9: „Der Fehler gilt durch Operatoren hindurch (ein aufgerufener Operator, der Events liest) und für eine Funktion von außen, die Events liest oder einfängt und im Körper aufgerufen wird.“ | E14, kern 7 Nr. 9 (Nachtrag vom 03.12.2026) | neu, zwei Regeln (mit Z13) | Probe F30, F31; Z13 |
| Z1.17 | „`if`/`match`/`hold-when` sind Pause (Zeit steht); `every-when`/`every` sind gröbere Schritte (Zeit läuft als Summe weiter)“ | E14 (kern 7 Nr. 10), soweit es `tick-dt` betrifft | neu (mit Z14) | Z14; `hold-when` und `every` halten am Kasten `library` |
| Z1.18 | „Was eine Island liest, sind die "Eingänge des Ticks" aus N1: was in ihrem Kopf steht und was die Operatoren lesen, die sie aufruft (NF Schritt 2, 03.12.2026).“ | kern 7 Nr. 12, erster Satz | neu (mit Z18) | Z18 |

### Beispiele zu den Folgerungen

Alle von Hand gerechnet, alles pünktlich, wo nichts anderes steht.

- **Z2.** `a` (60 Hz) rechnet Tick 0 von 0 bis 12 ms und sendet ein Event; `b` (120 Hz) rechnet Tick 1 von 8,333 bis 13 ms. Unter ISLAND-05 hat Tick 1 um 12 ms begonnen und gilt als gerechnet; das Event liest Tick 2. Hieße „gerechnet“ „fertig“, ginge es an Tick 1, der seine Eingänge schon gelesen hat, und wäre verloren. Hieße es „warten“, begänne Tick 1 erst um 12 ms.
- **Z3.** `a` aus F2 sendet in Tick 0, 1 und 2 die Zahlen 0, 1 und 2. `(port a n :read :all)` liest in Tick 1 von `c` (50 Hz) die Events 0, 1, 2 in dieser Folge.
- **Z4.** `a` aus F2 und `c` mit 50 Hz: `(port a n)` ergibt in den Ticks 0, 1 und 2 von `c` −1, 2 und 4; `(count (port a n :read :all))` ergibt 0, 3 und 2.
- **Z5.** `(defisland a :tick 60 :out [(n Int :init 0)] (send (+ (port a n) 1) -> n))` sendet 1, 2, 3.
- **Z6.** `a`, `b` und `c` mit 120 Hz; `b` sendet weiter, was es von `a` liest, `c`, was es von `b` liest. Was `a` in Tick 0 sendet, liest `b` in Tick 1 und `c` in Tick 2.
- **Z7.** `(block 512 :of 48000)`: Ticks alle 2.709.504.000 Einheiten, 10,667 ms; `tick-rate` 93.75.
- **Z8 und Z20.** SZ-02 nennt für Tick 1 von `show` (8,333 ms, Sample 400) Sample 401 von `klang`, gerechnet ohne Blöcke. Mit Blöcken von 256 hat Block 1 (Samples 256 bis 511) um 5,333 ms begonnen; das Control liest Sample 512 (10,667 ms). Die Zeile in SZ-02 wird mit dem Bau berichtigt. Was `klang` in Block 6 sendet, trägt die Zeiten der Samples 1536 bis 1791 (F2, dritte Zeile).
- **Z9.** Ändert sich der Fader in Tick 5 von `show` (41,667 ms), liest `main` den neuen Wert in Tick 3 (50 ms).
- **Z10.** Hat der Ausgang `n` den Typ `Float`, ist `(send 1 -> n)` ein Typfehler (im Modell am Kasten `signatures`); `(count (port a n :read :all))` aus Z4 zählt Events vom Typ `Int`.
- **Z11.** Probe F41: `(port welt zahlen)`, wo `welt` nur `zahl` hat: `E-PORT-03`, „Island 'welt' hat keinen Ausgang 'zahlen'. Es gibt: zahl.“
- **Z12.** `licht` aus F4 sendet in jedem Tick ein Event. `(count (port licht e))` ergibt in `main` in Tick 0, 1 und 2: 0, 2 und 2.
- **Z13.** `(every-when c (count (port ohr beat)))` ist `E-TAKT-01`; ebenso `(let [b (port ohr beat)] (every-when c (count b)))`. `(let [n (count (port ohr beat))] (every-when c n))` ist gültig.
- **Z14.** In einer Island mit `:tick 60` und `t` wie in P7: `(if (< (mod t 4) 2) tick-rate 0.0)` ergibt 60.0, 60.0, 0.0, 0.0, 60.0, 60.0, 0.0, 0.0; `(every-when (< (mod t 4) 2) tick-rate)` ergibt 60.0, 60.0, 60.0, 60.0, 20.0, 60.0, 60.0, 60.0.
- **Z15.** Eine Island im Bildtakt hat im Modell Ticks bei 0, 16,667 und 33,333 ms.
- **Z16.** P8: Die Island `langsam` mit 5 Hz sendet `tick-rate` 10.0.
- **Z17.** Zwei Islands mit `:tick 120` und demselben Körper `(let [k (+ (prev k -1) 1)] (send k -> n))` zählen jede für sich 0, 1, 2.
- **Z18.** In SZ-02 nennt der Prüfer für `klang` den Eingang `noten`, das Control `cutoff` und `tick-rate` (gelesen in `huelle`, das `klang` aufruft); für `main` die Ports `pegel` und `anschlag` von `klang`, das Control `helligkeit` und `tick-dt`.
- **Z19.** Im Automaten von `60-islands`: `a` mit 120 Hz sendet in Tick 0 und 1, `c` mit 50 Hz liest. Beide Nachrichten liest Tick 1 von `c`, keine ein zweiter Tick, keine fehlt.

## Neue Codes

| Code | wann | zu |
| --- | --- | --- |
| `E-NAME-05` | eine Island heißt `main` oder `system` | P1 |
| `E-PORT-04` | ein Ziel hinter `->` im Körper einer Island, das es nicht gibt | F7 |
| `W-HINWEIS-09` | eine Periode länger als `:max-dt` außerhalb von `:exact` | P8 |

Aus der Probe, wie sie dort heißen: `E-PORT-01` (zwei Schreiber, F20; hält am Kasten `sources`), `E-PORT-02` (F5), `E-PORT-03` (P2, Z11), `E-TAKT-01` (Z13). Schon im Modell: `E-FORM-03`, `E-FORM-04`, `E-NAME-02`, `E-FREI-01`. Neue Frage: NR-58, ein Ausgang und eine Deklaration mit demselben Namen (F7 Folge 2). Neue Kästen: `main-ports` (F7), `offline` (Bildtakt und `:exact`), `time-values` und `cluster`; `phase`, `journal`, `overrun`, `non-finite`, `library`, `signatures`, `values`, `warnings` und `sources` gibt es schon oder unter diesem Namen in anderen Kapiteln.

## Nicht in diesem Paket

| Punkt | wohin |
| --- | --- |
| kern 7 Nr. 3: `main` als Island des Wurzelmoduls; ob `main` Ports hat, die niemand deklariert (kern 10.3: „`main` und implizite Ports (K11, K12, P.3)“), und damit, was ein Ziel hinter `->` auf oberster Ebene ist (F7) | NH; Kasten `main-ports` |
| kern 7 Nr. 5, erster Satz, mit E13: „eine Island im Bildtakt ist nie `:exact` (außer beim Rechnen ohne Echtzeit)“, und `E-TAKT-02` (Probe F36): Ob eine Show ohne Echtzeit gerechnet wird, sagt erst NI | NI; Kasten `offline` |
| kern 7 Nr. 11 und der Hinweis aus Nr. 12: woran `check` „Logik mit Zustand über Nachrichten“ erkennt (W5 Regel 4 und 5) und wann ein Zahlen-Control im Sample-Takt „ungeglättet“ ist (E15). Beides braucht ein Merkmal, das kein Satz nennt | Hinweise von `check` (kern 9.3, 10.3); Kasten `warnings` |
| kern 7 Nr. 13 bis 20: was gerechnet wird, wann und wie oft | eigenes Paket |
| Rückstand und Last: der Rest von kern 7 Nr. 5, `:on-overrun`, `:max-catchup`, ausgelassene Ticks, Hänger, NE 6.6, NF Abschnitt 6 (die Arbeits-Island), N19 Punkt 2 | Paket Last; Kasten `overrun` |
| das Journal: kern 7 Nr. 6 zweiter Teil und sein Nachtrag (NE 8.2), was kern 7 Nr. 12 über Journal und Swap sagt, `:resume` (kern 4.2 Nr. 4; SZ-05, SZ-07) | ND; Kasten `journal` |
| „`tick-dt` hängt nie an der Zeit einer Timeline.“ (E13) | NI, mit den Timelines |
| Geräte und Deklarationen als Quellen und Ziele: `:from` an einem Gerät, `:on :down` (`36-bedienung`), `:to` an einem Ausgang (`18-klang`, F20, G07) und damit `E-PORT-01`, Status `ok?`, `ready?` und `age`, `:else` an einer Quelle, wie ein Gerät seine Events datiert (SZ-02); ob der Kopf vollständig sein muss (kern 7 Nr. 12: „entscheidet NG (K12)“) | NG; Kasten `sources` |
| Aktionen der Show, die an Eingänge ohne `:from` senden; die Deklaration `Control` über Name und `:default` hinaus; ob `:default` Pflicht ist; der Takt von `show` als Einstellung | NK, Venue |
| mehrere Rechner: `:replicate :visual` und `:authoritative`, `:runs-on`, `:placement`, `:reanchor`; „Bei mehreren Ausgängen mit verschiedenen Bildraten gibt einer den Takt.“ (E13); welche Uhr Meister der Show-Zeit ist; ob man `show` mit einem Kopf einrichtet (`11-zwei-rechner`) | NL; Kasten `cluster` |
| `:exact` mit eigener deterministischer Mathematik: nativer Code und GPU in einer exakten Island (F07, F32, F45) | Raster und GPU, NJ |
| `:nan-guard` | Scheitern; Kasten `non-finite` |
| `:read :interpolated`, `:lag`, `smooth`, `gather`, `pulse-every`, `every`, `hold-when`; Samples an langsamere Islands als Block (`history` außen, E15) | NM; Kasten `library` |
| die Zeit als Wert: `tick-dt` und `now` als Werte, `seconds`, ein geschriebenes `:max-dt`, `now` im Bildtakt („die Show-Zeit, für die es gerechnet wird“, E13) | NM; Kasten `time-values` |
| `:phase` an festen Takten (E15): Ob sein Wert eine Dauer ist oder ein Teil der Periode, sagt kein Satz, und kein Programm schreibt es. Der Wert ist eine Zeit und gehört deshalb zur Zeit als Wert | NM; Kasten `phase` |
| ein Ausgang und eine Deklaration mit demselben Namen (`wetter` in `34-protokolle`) | NH; Frage NR-58 |
| Ports von Islands aus anderen Modulen (`35-speichern` liest `world`, `16-abend` liest `klang`) | NH; Kasten `sources` |
| der Typ eines Blocks, `(Block Float 512)` (`04-audio`, `projekt/klang`) | K20, Raster und GPU; Kasten `values` |
| „Übertragen wird nur, was ein Leser sehen kann.“ (E15) | Laufzeit und Blueprint |

## Belege

- Korpus und Probe: 161 Dateien `.fuga`, 82 unter `korpus/` (mit `korpus/fehler` und `korpus/projekt`) und 79 unter `probe/v2/neu`, dazu die Programme der Szenarien. Gezählt mit einem Leser für die Klammern, Kommentare ausgenommen.
- Köpfe: 22 `defisland` in 19 Dateien des Korpus, 25 in 22 der Probe, 4 in den Szenarien, zusammen 51; alle in der Folge `:tick`, weitere Angaben, `:in`, `:out`. `:tick :display` zweimal im Korpus (`11`, `38`), `:block` einmal (`18-klang`), der Block-Takt zweimal (`04-audio`, `projekt/klang`). `:replicate :exact` fünfmal, `:visual` zweimal; `:max-dt`, `:on-overrun`, `:max-catchup`, `:nan-guard`, `:phase` und `:offset` nirgends; `:resume` nur in SZ-05 und SZ-07. Die langsamste Island: `archiv :tick 10` in `35-speichern`.
- Einträge im Korpus: 25 unter `:in`, 19 mit `:from`, 6 ohne (alle Events), keiner mit `:init`; 26 unter `:out`, 4 Events, 3 mit `:to`, keiner mit `:init`. In der Probe: 4 unter `:in` (einer mit `:init`), 32 unter `:out` (19 mit `:init`). `(port …)` im Korpus 36-mal in 28 Dateien, keines mit `:init`, eines mit `:read` (`33-schritte`). `send` 35-mal in 21 Dateien; keine Island sendet zweimal an denselben Wert-Port. `(control …)` 69-mal in 35 Dateien, dazu zehnmal in SZ-01 bis SZ-04 und SZ-06; 62 Deklarationen `Control` in 31 Dateien, alle mit `:default`. `(send x -> x)` mit `x` aus einem `let` und als Ausgang: neunmal in acht Dateien, dazu SZ-05 und SZ-07.
- Szenarien: Islands haben SZ-02, SZ-05 und SZ-07. SZ-01, SZ-03, SZ-04 und SZ-06 laufen ganz in `main`; sie lesen Controls (F6) und Geräte (Kasten `sources`), aber keinen Port einer Island.
- `tick-dt` 14-mal in 14 Dateien, `tick-rate` 7-mal in 3 Dateien (viermal in `18-klang` als Abtastrate), `now` 13-mal in 8 Dateien.
- `spec.py run` auf dem Stand von `main` 0358b5c: `(defisland a :tick 120 :out [(n Int :init 0)] (send 1 -> n))` ergibt „not determined library: Form defisland in Zeile 1“; `(port a n)`, `(control c)` und `(send 1 -> n)` „not determined library: Operator …“; `tick-rate`, `tick-dt` und `now` „not determined library: Name …“; `(every-when true tick-dt)` „not determined tick-dt: tick-dt im Körper von every-when, Zeile 1“; `(let [t (+ (prev t -1) 1)] (every-when (= (mod t 3) 0) t))` die Werte 0, 0, 0, 3; `(+ 1 2 3)` „not determined signatures: + mit 3 Argumenten“.
- Zeiten: 254.016.000.000 / 120 = 2.116.800.000, / 60 = 4.233.600.000, / 80 = 3.175.200.000, / 50 = 5.080.320.000, / 48000 = 5.292.000; 512 Samples bei 48 kHz sind 2.709.504.000 Einheiten. Bei 165 Hz: ⌊(k+1)·S/165⌋ − ⌊k·S/165⌋ ist 1.539.490.909, für k = 10 und 21 aber 1.539.490.910; S geteilt durch beide ergibt 165.00000000974347 und 164.99999990256518.
- Checks auf diesem Branch bei 2ceaf08: `python model/spec.py check` „Result: ok“; `python model/spec.py risk --base origin/main` „Class: A“, 903058 Fälle, kein Urteil neu, geändert oder zurückgenommen. `mutation.py` lief nicht, weil sich kein Modellcode änderte. `main` bei 0358b5c auf GitHub: `check` (Linux, Python 3.10; Windows, Python 3.13), `mutation` und `recheck` grün.
- Review der Einteilung vor der ersten Karte (ADR-0047 Satz 3): Ein Agent mit frischem Kontext hat am 11.12.2026 jeden Punkt der Fassung 2ceaf08 gegen den entschiedenen Text gehalten, die Zeiten und Samples nachgerechnet (alle stimmten) und 16 Einwände gebracht, 11 davon zwingend. Eingearbeitet: Der erste Satz von kern 7 Nr. 5 mit der Ausnahme aus E13 geht nach NI (Kasten `offline`); ISLAND-08 und die anderen Regeln auf `main` bleiben `proposed` (Z1); Z1 nennt jeden Satz mit Wortlaut, Quelle und Beispiel; was ein Ziel auf oberster Ebene ist, bleibt bei NH, damit die Beispiele von ADR-0041 und den EFFECT-Regeln kein neues Urteil bekommen; Z18 nach NE 8.1 Punkt 3; Z13 nennt den außen gebundenen Namen als Lesart; Z8 folgt ISLAND-07 je Tick; die Hinweise aus kern 7 Nr. 11 und 12 (vorher P9 und P10) gehen zu den Hinweisen von `check`, weil kein Satz ihr Merkmal nennt; die Zusagen nennen F4 und F7 als Konflikte mit versiegelten Entscheidungen; `E-NAME-05` gilt nicht für `show`; neue Sätze N13, N15 und N22; N4 nennt `:to` und `:on`; N16 sagt „der Name eines Ziels“; Z21 entfällt (EFFECT-09, -12, -17 sagen es); Beispiele zu Z3, Z10 und Z12; P2, P5, F6 und F9 berichtigt.

## Was danach passiert

Die Karten kommen eine nach der anderen in der Reihenfolge der Einteilung, jede mit ihren Beispielen. Jede Wahl schreibe ich sofort mit deinen Worten, Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich an diesem Dokument nur noch sein Ende: Was eine Wahl anders macht als hier, steht in einem Nachtrag mit Datum und Uhrzeit. Danach bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0056 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; die Regeln in `60-islands` und einem neuen Kapitel `61-ports` mit ihren Beispielen; den Code für den Kopf, für mehrere Islands in einem Lauf, für `port`, `control` und `send`, für `tick-rate`, die Codes und den Hinweis und ZS-25 im Automaten. Was zu anderen Paketen gehört, hält an den Kästen aus „Neue Codes“; wo dieses Dokument für ein solches Beispiel ein Ergebnis nennt, nennen die Entscheidung und „For Johannes“ es als Abweichung. Beispiele, die heute an `send` halten (ADR-0041, EFFECT-Regeln), halten danach an `main-ports`; auch das nennt die Entscheidung. Gebaut wird nach dem Paket Sammlungen (#151: `merge`, `fold`, `count`) und nach dem Bau von ADR-0041 (Kasten `effects`: `send`, `when`, Körper als Folge), weil die Beispiele darauf rechnen. SZ-02 bekommt dabei die beiden berichtigten Zeilen (F8 Folge 3, Z8). Der Pull Request ist Klasse C. Mit deinem „merge PR n“ für ihn ist das Paket entschieden, und seine Regeln sind `decided` (ADR-0043 Satz 8 und 9).

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Wählst du auf einer Karte eine andere Antwort, steht der neue Wortlaut in einem Nachtrag am Ende, bevor gebaut wird. Die Spalte „mehr als in der Empfehlung“ nennt, was ein Satz über die Empfehlung hinaus festlegt; die letzte Spalte ein Beispiel mit Ergebnis, von Hand gerechnet. Die Folgerungen Z1 bis Z20 stehen schon als Sätze in ihren Tabellen.

| Nr | zu | Satz | mehr als in der Empfehlung | Beispiel |
| --- | --- | --- | --- | --- |
| N1 | F1 | Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein. |  | `(defisland a :out [(n Int :init 0)] :tick 120 (send 1 -> n))` ist gültig |
| N2 | F1 | Hinter `:tick` steht eine positive ganze Zahl, `:display` oder `(block n :of f)` mit positiven ganzen Zahlen n und f. | kein Ausdruck, keine Kommazahl (F1 Folge 1) | `:tick 29.97` und `:tick (* 2 60)` sind `E-FORM-03` |
| N3 | F1 | `:block n` mit einer positiven ganzen Zahl n steht nur an einer Island, hinter deren `:tick` eine Zahl steht. | F1 Folge 2 | `(defisland a :tick :display :block 256 …)` ist `E-FORM-03` |
| N4 | F1 | Unter `:in` und `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`; ein Eingang kennt die Angaben `:from`, `:init`, `:read`, `:offset` und `:on`, ein Ausgang `:init` und `:to`. | `:on` und `:to` halten am Kasten `sources` | `(n Int :from a :farbe 3)` ist `E-FORM-03`; F20 und G07 halten am Kasten `sources` |
| N5 | F1 | Eine Island kennt außerdem `:replicate`, `:max-dt`, `:on-overrun`, `:max-catchup`, `:nan-guard`, `:resume`, `:phase`, `:runs-on`, `:placement` und `:reanchor`; was sie bewirken, sagen andere Pakete. | die Kästen aus F1 A | `:runs-on :all` in `38-ausfall` hält am Kasten `cluster` |
| N6 | F1 | `:replicate :exact` macht eine Island exakt. | wie kern 7 Nr. 5 `:exact` schreibt | `01-julia`: `world` ist exakt |
| N7 | F1 | Ein anderes Schlüsselwort, ein Schlüsselwort zum zweiten Mal und ein fehlendes `:tick` meldet der Prüfer mit `E-FORM-03`. | der Code aus FORM-01 | `(defisland a :tick 120 :farbe 3 …)` ist `E-FORM-03` |
| N8 | F2 | „Eine Nachricht aus einer Island auf dem Raster trägt als Sendezeit die Zeit des Ticks, der sie sendet.“ | Wortlaut von ISLAND-02; im Sample-Takt ist der Tick ein Sample (Z8) | F2, erste und zweite Zeile unter A |
| N9 | F3 | Die Sendezeit einer Island im Bildtakt ist der Beginn des Rechnens ihres Ticks. |  | F3, Tabelle unter A |
| N10 | F4 | Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen. | nach Codepunkten | F4: 0, 1, 100, 101 |
| N11 | F5 | Liest ein Programm einen Wert-Port einer Island mit `:latest`, und steht weder am Leser noch am Port ein `:init`, meldet der Prüfer `E-PORT-02`, ebenso an einem Eingang im Kopf, wenn weder er noch der Port seiner Quelle ein `:init` trägt. | `:all` braucht kein `:init`: Vor der ersten Nachricht liest es keine Events | Probe F40 und F70; `(count (port welt zahl :read :all))` in F40 ist gültig und ergibt in Tick 0 den Wert 0 |
| N12 | F5 | `E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten. | beantwortet NR9 | `36-bedienung`: `finger` ist gültig |
| N13 | F5 | Steht am Leser und am Port ein `:init`, gilt das am Leser. | F5 Folge 4 | `(port welt name :init "neu")` in G04 liest in Tick 0 "neu", nicht "leer" |
| N14 | F6 | Vor der ersten Nachricht aus `show` liest `(control c)` den `:default` der Deklaration, außer am Leser steht ein `:init`. | `:init` geht vor | F6: `main` liest 0.8, dann 0.3 |
| N15 | F6 | Hat ein Control keinen `:default`, gilt vor der ersten Nachricht aus `show` dasselbe wie an einem Wert-Port. | F6 Folge 2 | `(Control c)` ohne `:default`, gelesen als `(control c)` ohne `:init`: `E-PORT-02` |
| N16 | F7 | Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`. | ein Name, kein Ausdruck (F7 Folge 4); auf oberster Ebene Kasten `main-ports` | `(send 1.0 -> (if c a b))` ist `E-FORM-03` |
| N17 | F7 | Ein Name aus einem `let`, ein Parameter oder ein Eingang verdeckt kein Ziel. |  | `(send strokes -> strokes)` in `01-julia` sendet an den Ausgang |
| N18 | F7 | Ein Ziel im Körper einer Island, das es nicht gibt, meldet der Prüfer mit `E-PORT-04`. | der Code | `(send 1.0 -> pen)` mit dem Eingang `pen` ist `E-PORT-04` |
| N19 | F8 | Events an eine Island im Sample-Takt gehen an das erste Sample nach ihrer Sendezeit plus `:offset` Samples, dessen Block noch nicht begonnen hat; ohne Angabe ist `:offset` eine Blocklänge. | wie die Zustellung mit Offset geht | F8: Samples 1057 und 1857 |
| N20 | F8 | `:offset` steht nur an Events in eine Island im Sample-Takt, mit einer ganzen Zahl von mindestens 0; anderswo, auch an einer Island im Block-Takt, meldet der Prüfer `E-FORM-03`. | F8 Folge 1 und 2; eine Island im Block-Takt ist keine Klang-Island im Sinn von E13 | `(port a pegel :offset 256)` an einem Wert-Port ist `E-FORM-03` |
| N21 | F9 | Sendet ein Tick mehrmals an denselben Wert-Port, liest `:latest` den letzten Wert in der Folge des Sendens. | `:all` liest jeden (Z4) | F9: 2.0 |
| N22 | F9 | Schreiber eines Wert-Ports ist eine Island; senden zwei Islands an denselben Wert-Port, meldet der Prüfer `E-PORT-01`. | F9 Folge 1; das geht nur über `:to` | F20 hält am Kasten `sources`; F9, erste Zeile, ist gültig |
| N23 | P1 | Eine Island heißt nicht `main` oder `system`; sonst meldet der Prüfer `E-NAME-05`. | `show` hält am Kasten `cluster` | `(defisland main :tick 60 …)` ist `E-NAME-05` |
| N24 | P1 | Zwei Islands mit demselben Namen meldet der Prüfer mit `E-NAME-02`. |  | zweimal `(defisland a …)` |
| N25 | F7 | Unter `:in` steht ein Name höchstens einmal, unter `:out` auch; sonst meldet der Prüfer `E-NAME-02`. | ein Eingang und ein Ausgang dürfen gleich heißen | `:out [(x Int) (x Float)]` ist `E-NAME-02`; `:in [(x Int :from a :init 0)] :out [(x Int)]` ist gültig |
| N26 | P1 | `defisland` steht nur auf oberster Ebene; sonst meldet der Prüfer `E-FORM-04`. | wie DEFOP-06 | `(let [x 1] (defisland a :tick 60 …))` |
| N27 | P2 | Ein Eingang `(n Typ :from q)` liest den Ausgang `n` der Island `q`; hat `q` keinen, meldet der Prüfer `E-PORT-03`. | beantwortet NR8 | G15: `fest` liest `fest` |
| N28 | P3 | Ein Eingang im Kopf liest in jedem Tick, was `(port q n)` mit denselben Angaben liest, und sein Name steht im Körper dafür. |  | P3 |
| N29 | P3 | `:read` und `:init` stehen nur an Wert-Ports; an Events meldet der Prüfer `E-FORM-03`. |  | `(e (Events Int) :from welt :init 0)` |
| N30 | P4 | Ein `:init` im Kopf einer Island ist umgebungsfrei; was dort liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`. | am Leser gilt kern 9.1 | `:out [(n Float :init (control start))]` |
| N31 | P5 | Im ersten Tick einer Island ist `tick-dt` ihre erste Periode: die Zeit bis zu ihrem zweiten Tick, im Bildtakt die Periode der Anzeige. | außerhalb von `:exact` höchstens `:max-dt` | `tick-rate` im ersten Tick bei `:tick 120`: 120.0 |
| N32 | P6 | `tick-rate` ist der Kehrwert von `tick-dt` in Sekunden. | ein `Float`, überall | P6: 165.00000000974347 |
| N33 | P7 | Beim ersten Lauf eines `every-when` ist `tick-dt` im Körper das äußere `tick-dt` desselben Ticks. |  | P7: 60.0, 60.0, 60.0, 20.0 |
| N34 | P8 | Ist die Periode einer Island außerhalb von `:exact` länger als ihr `:max-dt`, gibt `check` den Hinweis `W-HINWEIS-09`. |  | `langsam` mit 5 Hz |
