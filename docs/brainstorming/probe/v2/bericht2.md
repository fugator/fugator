---
status: draft
date: 2026-12-03
---
# Probe, Fassung 2: aktuelle Analyse

Gebaut im Arbeitsbereich des Chats "Fugator" am 03.12.2026, an einer Kopie des Korpus (seit dem 02.12. unverändert). Im Ordner ist dafür nur `formal.md` geändert. Ausgangspunkt ist die Probe vom 02.12. (`bericht.md`, `fuga_check.py`, `gegenprobe.py`). Dateien dieser Fassung: `fuga_check.py`, `gegenprobe.py`, `mutation.py`, `zeilenprobe.py`, `vorgelegt.py`, `wortlaut_stand.json`, 63 neue Fehlerfälle, 16 Gutfälle, dieser Bericht.

Zur Lesart: Diese Fassung hat derselbe Chat nachgezogen, der die Regeln mit entschieden hat. Was das für die Belege heißt, steht in Abschnitt 8. Alle Codes sind Vorschläge. Entschieden ist mit diesem Bericht nichts.

## 1 Ergebnis

Die Probe folgt jetzt den Entscheidungen bis zum 03.12. (NE Schritt 1 bis 5, NF Schritt 1 bis 3 erster Teil), soweit sie statische Regeln sind. Aus 42 Regeln sind 64 geworden, jede mit Kennung, Quelle, Wortlaut, Fall und Reparatur; eine hängt an der offenen Frage R1.

- Im Korpus, neu und nicht in `kern.md` 10.4: Alle 14 Wert-Ports, die ein Programm aus einer Island im selben Programm liest, haben keinen Startwert (`kern.md` 7 Nummer 7: "sonst ist es ein Fehler"). Und `17` liest eine Liste direkt in einem GPU-Körper; nach E11 geht das über `(bounded liste n)`.
- Im Text: 13 Fragen, an denen der Code eine Antwort brauchte, die der Text nicht gibt (Abschnitt 5.2). R1 bis R6 aus dem ersten Bericht sind weiter offen.
- Wiedergefunden, ohne hinzusehen: drei Posten aus `kern.md` 10.4 (`Op` in `24`, eine Funktion im Record in `25`, Payload nach Namen in `31`) und alle 17 Funde der ersten Fassung.
- An der Probe selbst: Als alle Gegenproben grün waren, habe ich gegen die Tabellen 9.1 und 9.2 gezählt. In 9 von 29 Zeilen fehlte etwas oder war etwas falsch (Abschnitt 4). Das ist der wichtigste Befund für die Methode.

## 2 Was nachgezogen wurde

| Anlass | Was sich an der Probe geändert hat |
| --- | --- |
| NF Schritt 1 (Funktionen sind Programm) | vier Regeln zu Funktionswerten (aus einer Form; als Datum in Liste, Record, Zelle, Port; Typvariable; Vergleich); der Typ `Op` ist ein Fehler; der Sonderfall für einen übergebenen Operator vom Typ `Op` entfällt; `:run` mit einem Körper darf Zustand haben; Hinweis, wenn eine Funktion Kontext liest und woanders aufgerufen wird |
| NF Schritt 2 (rein, umgebungsfrei, lesen) | "liest" und "sendet" als abgeleitete Eigenschaften durch Aufrufe hindurch; umgebungsfrei verlangt an Methoden, `Migrate`, `:else` an Feld und `Stored`, `Test … :expect`; Events im `every-when`-Körper auch über einen Operator und über eine Funktion von außen; `:read :interpolated` zählt als Zustand; `:exact` durch Operatoren hindurch; nativer Code in `:exact` |
| NF Schritt 3, erster Teil | W05 gilt nicht, wenn im Körper etwas je Element stehen bleibt; `:const` gibt es nicht |
| NE Schritt 1 | `try` und `catch` sind Formen; `(try e :hold s)` ist eine Zelle; nichts, was scheitern kann, steht in einem GPU-Körper |
| ND | Port, den es nicht gibt; `readback` ohne `:delay` in einer replizierten `:visual`-Island; `:start` am Port heißt `:init` |
| schon am 02.12. entschieden, ohne Regel in Fassung 1 | Name zweimal im selben `let`; Zustand oder `send` in einer Deklaration; Bildtakt mit `:exact`; Rekursion und nativer Operator im GPU-Körper; Wert-Port ohne Startwert; Zahl der positionellen Argumente; Payload eines Enum-Falls; Record vollständig; `readback` zählt für Kreise wie `prev`; ein Pool trägt Records fester Größe |
| aus der Prüfung in `formal.md` (KR6) | jede Regel trägt den Wortlaut, auf den sie sich stützt (81 Belege in `kern.md`, `nd-abschluss.md`, `nf-abschluss.md`); ein Lint prüft, dass er noch dasteht und dass sich sein Absatz nicht geändert hat |
| aus dem Gegenzählen (Abschnitt 4) | Startwert, Rekursion, `:pure`, Abbruch nach GPU-Daten, Listen, Strings und Events im GPU-Körper, `(texture x)` als Raster, `(entered?)` nur im eigenen Zweig als Zustand |
| Kennungen | 15 Regeln ohne Code haben einen bekommen |

## 3 Zahlen

| | Fassung 1, heute nachgerechnet | Fassung 2 vor dem Gegenzählen | Fassung 2 |
| --- | --- | --- | --- |
| Regeln | 42 (26 mit Code) | 63 | 64 (63 mit Code): 55 Fehler, 5 Warnungen, 4 Hinweise |
| Fehlerfälle | 26: 24 genau, 2 mit zweitem Fund | 78: 76 und 2 | 89: 87 genau, 2 mit zweitem Fund (dieselben, F16 und F18) |
| Gutfälle (müssen ohne Fund durchgehen) | keine | 8 | 16, alle ohne Fund |
| Programme (56 Dateien) | 17 Funde in 9 Dateien | 35 in 22 | 36 Funde in 23 Dateien |
| Gegenprobe Reparatur | 26 von 26 | 78 von 78 | 89 von 89 |
| Gegenprobe Umbenennen | 82 Dateien, 278 Bindungen, 0 Abweichungen | 142, 355, 0 | 161 Dateien, 383 Bindungen, 0 Abweichungen |
| Gegenprobe Einstreuen (neu) | | 744 von 744 | 6 Verstöße an jedem der 93 `let`, 2 an jedem der 93 `fn` der Programme: 744 von 744 gefunden |
| Gegenzählen gegen 9.1 und 9.2 (neu) | | 67 Proben, 12 ohne Fund | 83 Proben zu allen 29 Zeilen: 73 gefunden, 7 zu Recht ohne Fund, 2 offen, 1 nicht gebaut |
| Mutationstest (neu) | 145 von 171 bemerkt (85 %) | 256 von 293 (87 %) | 277 von 311 bemerkt (89 %) |
| Lint Wortlaut (neu) | | 63 Regeln, 75 Belege, 0 | 64 Regeln, 81 Belege, 0 Befunde |
| Umfang | 1286 und 120 Zeilen | | 2204 und 273 Zeilen, dazu 90, 427 und 129 |

## 4 Gegenzählen gegen 9.1 und 9.2

Vor diesem Schritt war alles grün: 78 Fälle, 78 Reparaturen, 744 eingestreute Verstöße, 87 % im Mutationstest. In der ersten Niederschrift dieses Berichts stand: "9.1 (13 Zeilen, alle gebaut, eine nur zum Teil)". Dann habe ich je Zeile der beiden Tabellen die naheliegenden Verstöße hingeschrieben, auch die ohne Fall im Fehlerkorpus, und daneben, was nach dem Wortlaut erlaubt bleibt (`zeilenprobe.py`).

Erster Lauf: 67 Proben, 12 ohne Fund. Davon:

- 1 bekannt (`sample` mit Filter, braucht Typen).
- 2 waren meine Erwartung, nicht die Probe: `prev` auf einen äußeren Namen ist im `fn` erlaubt (`kern.md` 3 Nummer 4); ob `smooth` über ein Raster generisch ist oder geliftet, hängt an seiner Signatur.
- 9 waren echt. Mit den weiteren Proben danach sind es zehn Mängel in 9 der 29 Zeilen:

| Zeile | Was fehlte oder falsch war |
| --- | --- |
| 9.1, Startwert | Gefunden wurde nur ein Operator mit Zustand. `send`, `every-when`, `try … :hold` und ein `prev` über einem Ausdruck im Startwert gingen durch. |
| 9.1, rekursive Operatoren | Gefunden wurde nur Zustand. Ein rekursiver Operator, der sendet, ging durch. |
| 9.1, `:pure` | `send` wurde nur direkt im Körper gefunden, nicht über einen aufgerufenen Operator. |
| 9.1, jeder Delegate | Zu viel: Ein Operator, der `(entered?)` nur in einer Bedingung liest, galt als Operator mit Zustand und gab im `fn` einen falschen Fund. Zustand ist es nur im eigenen Zweig (3 Nummer 1). |
| 9.2, Schrittzahl oder Abbruch | Nur die Schrittzahl war gebaut. Der Abbruch eines `iterate-until` über Raster nach GPU-Daten ging durch. |
| 9.2, anlegen im GPU-Körper | Nur "`Seq` in ein Feld" war gebaut. `(list …)` im GPU-Körper ging durch. |
| 9.2, Strings, Maps, Listen | Ein String im GPU-Körper (`format`, Literal) ging durch; ebenso eine Liste, ein String oder Events von außen, dort gelesen. Für einen Pool mit einem Record wechselnder Größe (5.1) gab es keine Regel. |
| 9.2, `if` über ein Raster; Operator mit Zustand geliftet | `(texture x)` hatte in der Probe keine Art. Alles, was daraus folgt, sah keine Regel über Raster. |

Alle zehn sind behoben, mit 11 neuen Fehlerfällen (F71 bis F81) und 8 Gutfällen (G09 bis G16). Eine der neuen Regeln fand sofort etwas im Korpus (`17`, Abschnitt 5.1), und eine war zuerst falsch: Sie meldete auch `(bounded feinde 10)` in `26`, das E11 ausdrücklich erlaubt. Das zeigte der Lauf über die Programme.

Was das heißt:

- Keinen dieser Mängel hatten Fälle, Einstreuen oder Mutationstest gezeigt. Ein Zweig, der fehlt, hat keine Mutante, und meine Fälle kamen aus meinen Regeln.
- Dass jede Regel Funktion, Fall und Reparatur hat, war erfüllt und sagt darüber nichts. Es fehlt die andere Richtung: je Satzteil des Wortlauts eine Probe, gezählt gegen eine Liste, die vor dem Code da ist.
- Gezählt ist nur gegen 9.1 und 9.2. Die Regeln aus den Abschnitten 2 bis 7 von `kern.md`, aus K1 und aus den Abschluss-Dateien haben keine solche Tabelle. Dort ist mit derselben Quote zu rechnen.

## 5 Befunde

### 5.1 In den Programmen

| Code | Zahl | Wo | Bekannt? |
| --- | --- | --- | --- |
| E-PORT-02, Wert-Port ohne Startwert | 14 | `01`, `04`, `15`, `16`, `33`, `34`, `36` (2), `38`, Projekt (5) | neu; nicht in `kern.md` 10.4 |
| E-GPU-04, Liste von außen im GPU-Körper | 1 | `17` Zeile 57 | neu; nicht in 10.4. `17` trägt die Grenze noch im Typ (`(List Emitter :max 8)`, Befund V4); E11 hat dafür `(bounded liste n)` entschieden. `26` schreibt es schon so. |
| E-FORM-01, Form gibt es nicht | 7 | `21`, `27`, `39` | ja (10.4, 1.5) |
| E-SAMMLUNG-01, Aggregat | 6 | `26` (4), `32`, Projekt | `26` ja; `:empty` statt `:else` in `26` und `mean` ohne `:else` hängen an R2 |
| E-REIN-01, Zustand im `fn` von `:run` | 2 | `08`, Projekt | ja (10.4, seit NF Schritt 1) |
| E-GPU-13, `readback` ohne Startwert | 1 | `02` | ja (10.4) |
| E-GPU-03, `String` im GPU-Slot | 1 | `36` | ja (N36.6) |
| E-AUFRUF-02, Payload nach Namen | 1 | `31` | ja (10.4); von der neuen Regel wiedergefunden |
| E-FUNKTION-02, Funktion im Record | 1 | `25` | ja (10.4); wiedergefunden |
| E-TYP-03, Typ `Op` | 1 | `24` | ja (10.4); wiedergefunden |
| W-HINWEIS-01 | 1 | `24` Zeile 23 | Folge von `Op`; entfällt mit `per-voice` |

Zu den Ports: Die Programme lesen an 31 Orten mit `(port …)`. 3 sind Event-Ports, 14 gehören zu einer Island, die nicht im Programm steht (Geräte, Deklarationen, andere Programme), 14 sind Wert-Ports einer Island im Programm. Von diesen 14 hat keiner `:init`, weder am Leser noch am Port. Es fehlt an 10 Ausgängen. Dazu kommen 21 Eingänge im Kopf einer Island. 19 nennen mit `:from` eine Quelle außerhalb des Programms, 2 sind Event-Eingänge ohne `:from`; keiner liest eine Island desselben Programms. 7 sind Werte ohne `:init`. Ob die Regel dort gilt, ist NR9.

Dass im ganzen Korpus kein einziger Port einen Startwert trägt, ist auch ein Zeichen für den Entwurf: Entweder ist die Pflicht gewollt, dann sind 10 Ausgänge nachzuziehen, oder die Regel passt nicht dazu, wie man schreibt. Das gehört nach NG.

Zu NF Schritt 1 und 2 gibt es außer den drei wiedergefundenen Posten keinen Fund. Der Korpus enthält dazu fast nichts: kein `every-when`, kein `catch`, kein `Migrate`, zwei `try`, drei `defnative`, keinen Pool mit `:domain :cpu`.

### 5.2 Im Text

Jede Zeile ist ein Ort, an dem der Code eine Antwort brauchte, die der Text nicht gibt.

| Nr | Ort | Frage |
| --- | --- | --- |
| NR1 | `kern.md` 2 Nr. 4 | Darf der Payload eines Enum-Falls ohne Feldnamen stehen? Der Text zeigt `(Erase (id StrokeId))`; `01`, `15` und das Projekt schreiben `(FromPen PenEvent)`. |
| NR2 | 4.1 Nr. 4 gegen Nr. 5 | Vorwärtsverweise gibt es nur in `prev`; ein Kreis darf aber durch `readback` laufen. Ein Kreis nur durch `readback` lässt sich im `let` nicht schreiben, ohne dass ein Name vor seiner Definition steht. Ist der Verweis im ersten Argument von `readback` erlaubt? Die Probe meldet E-NAME-01. |
| NR3 | K1 Regel 1 | Darf das Keyword eines benannten Parameters anders heißen als der Name im Eintrag (`:gewicht (w Float)`)? Das Beispiel zeigt nur gleiche Namen. Die Probe nimmt das Keyword als den Namen nach außen. |
| NR4 | 7 Nr. 14 gegen Nr. 15 | Ist ein `generate` mit fester Arbeit je Texel klein (Nr. 15: "auf der GPU feste Arbeit je Texel oder je Element"), oder nicht klein, weil es über ein Raster rechnet (Nr. 14)? Davon hängt ab, ob der Hinweis aus 9.3 ("läuft in jedem Tick wegen eines einzelnen Eingangs") jedes animierte Raster trifft. Der Hinweis ist nicht gebaut. |
| NR5 | 10.4 | "13 fehlende Fälle im Fehlerkorpus nach 9.1 und 9.2": 9.1 und 9.2 zählen heute 15 Zeilen mit "fehlt". |
| NR6 | 9.1, Zeile zu Deklarationen | "umgebungsfrei, wo der Host außerhalb eines Ticks auswertet": Welche Einträge welcher Deklarationen das sind, steht nirgends. Gebaut ist es nur für `Stored`, `Test … :expect` und `Migrate`. |
| NR7 | 3 Nr. 8 | Die Liste der Leseformen gehört NG (K22). Die Probe nimmt die an, die der Korpus und `kern.md` nennen. |
| NR8 | 2 Nr. 8 | Heißt ein Eingang im Kopf einer Island (`(n Typ :from quelle)`) wie der Ausgang der Quelle? Die Probe nimmt es an. |
| NR9 | 7 Nr. 7 | Gilt "sonst ist es ein Fehler" auch für Ports von Deklarationen und Geräten? Die Probe prüft sie nicht. Gälte es, kämen 7 Eingänge im Kopf dazu (`03`, `04`, `16`, `33`, `35`, `36`, Projekt) und bis zu 14 Orte, an denen ein fremder Port gelesen wird. |
| NR10 | 9.4, 3 Nr. 8 | Ein Operator kann senden ("sendet" ist abgeleitet), aber "Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar". Worauf sendet er? |
| NR11 | 4.2 Nr. 1 | Darf im Startwert ein `prev` auf einen äußeren Namen stehen, wie im `fn` (3 Nr. 4)? Der Text sagt "ohne eigenen Zustand". Die Probe lässt es durch. |
| NR12 | E11, V4 | Gibt es die Grenze im Typ noch (`(List Emitter :max 8)` in `17`), oder nur `(bounded liste n)`? |
| NR13 | 9.2, 9.4, 6.1 Nr. 3 | 9.2 nennt "Listen wechselnder Länge", 9.4 "Listen, Strings und Events", 6.1 nennt "Uniform oder Upload" für einen CPU-Wert im GPU-Körper. Die Probe liest es so: Eine Liste von außen geht im GPU-Körper nur über `bounded`; angelegt wird dort keine. |

Kleiner: 4.4 Nummer 5 verbietet `(entered?)` im eigenen Zweig eines Texel-Operators. Ein Operator mit `(entered?)` im eigenen Zweig hat Zustand und ist damit keiner (6.2 Nummer 3). Die Probe meldet deshalb das Liften (E-LIFT-02), nicht die Definition.

Dazu aus `formal.md` Abschnitt 10, von Hand gefunden: Die "Tick-Ordnung" aus E2 ist nirgends bestimmt.

### 5.3 Im Fehlerkorpus

P1 bis P7 aus dem ersten Bericht gelten weiter; F16 und F18 tragen weiter einen zweiten Fehler. Neu als Vorschlag: 63 Fehlerfälle (F21 bis F81, W07, W08) und 16 Gutfälle (G01 bis G16). Von den 15 Zeilen in 9.1 und 9.2, bei denen "fehlt" steht, haben 14 jetzt einen Fall; offen bleibt `sample` mit Filter. Dazu die Fälle, die `kern.md` 10.4 für NF Schritt 1 und 2 verlangt, und `:pure`. Ohne Fall bleiben `:gpu`, "Sammlung statt Element", `xfade` ohne `Lerp` und die beiden Hinweise aus NF Schritt 3.

Gutfälle gab es bisher nicht. Ohne sie bemerkt niemand eine Regel, die zu viel meldet.

### 5.4 Fehler der Probe selbst, und was sie gefunden hat

| Fehler | Gefunden durch |
| --- | --- |
| Definitionen galten über den ganzen Korpus. `bloom`, `Go`, `Blob`, `Line` heißen in verschiedenen Programmen Verschiedenes. Am fertigen Code nachgemessen: 13 falsche Funde. Jetzt gilt das Programm: die Datei, beim Projekt alle seine Dateien. | Ansehen der Funde in den Programmen |
| Die neue Regel für Listen im GPU-Körper meldete auch `(bounded liste n)`. | Ansehen der Funde in den Programmen (`26`) |
| Bei benannten Parametern galt der Name im Eintrag statt des Keywords davor (führt zu NR3). | Reparatur: Der reparierte Fall F42 wurde weiter gemeldet |
| Der Aufruf einer Funktion an einem Namen war kein Verweis auf den Namen. | Umbenennen: ein Fund in F31 verschwand |
| Zehn Mängel an Regeln (Abschnitt 4). | Gegenzählen gegen 9.1 und 9.2 |
| Eine Regel ohne hinterlegten Wortlaut (die neue zum Pool). | Lint |
| 34 Änderungen an der Logik, die kein Fall bemerkt (Abschnitt 8). | Mutationstest |

Jede Prüfung fand etwas, das keine andere fand.

## 6 Was die Probe selbst festlegen musste

1. Was "lesen" heißt: `control`, `port`, `texture`, `track`, `content`, `pen-overlay`, `current`, `state-of`, `stored`, `random`, `new-id`, `rel`, `(entered?)`, `now`, `tick-dt`, `tick-rate` (NR7).
2. Ein Funktionswert ist: ein `fn`, der bloße Name eines Operators des Programms, ein Parameter vom Typ `(Fn …)`, das Ergebnis eines Operators mit `-> (Fn …)`. Was durch ein Feld, ein Muster oder einen Operator der Bibliothek geht, sieht sie nicht.
3. Ein Programm ist eine Datei; im Ordner `projekt` sind es alle Dateien zusammen.
4. Ein Eingang im Kopf liest den gleichnamigen Ausgang der Quelle (NR8).
5. Ports von Islands außerhalb des Programms werden nicht geprüft (NR9).
6. "Nicht klein" grob: `fold`, `iterate`, `filter`, Aggregat, `format`, Ergebnis Raster, Liste, Pool, `Seq` oder String, nativer Code (NR4).
7. Jeder `fn` direkt in einer `Migrate`-Deklaration ist die Umrechnung.
8. Was in einer Deklaration nicht unter `:run` als Körper steht, gilt als Ausdruck in einer Deklaration (NR6).
9. Scheitern kann, was `raise` heißt oder auf `!` endet.
10. Angaben an `defnative` wie in `23`: `:deterministic true`, `:state`, `:snapshot true`.
11. Der Payload eines Enum-Falls darf ohne Feldnamen stehen (NR1).
12. Das Keyword eines benannten Parameters ist sein Name nach außen (NR3).
13. Im Startwert bleibt `prev` auf einen äußeren Namen ohne Fund (NR11).
14. Eine Liste von außen ist im GPU-Körper nur über `(bounded liste n)` lesbar (NR13).
15. Ein Pool trägt Records fester Größe, auch mit `:domain :cpu` (5.1; E11: "Gleiche Bedeutung auf CPU und GPU").
16. `(texture x)` liefert ein Raster; `format` liefert einen String.
17. Dazu weiter die Annahmen der ersten Fassung: 62 Operatoren der Bibliothek, 42 Rechenzeichen. 199 Köpfe im Korpus haben keine Signatur.

## 7 Was nicht gebaut ist

| Regel | Warum nicht |
| --- | --- |
| Sammlung statt Element (W4); `xfade` ohne `Lerp` (W9); Typ der Zweige eines `if`; `sample` mit Filter auf `Int`, `Bool`, Enum | braucht Typen |
| Längen bei `for-each` ohne `:wrap` (W4) | braucht Längen |
| Logik für Geräte im Zweig oder im Bildtakt (W5); Cue mit `:fade` setzt ein Enum (W9) | braucht, was eine Deklaration bedeutet (NJ, NK) |
| `:gpu` verletzt | die Teilmenge für WGSL ist nicht bestimmt |
| Hinweise aus NF Schritt 3: nicht klein und läuft in jedem Tick; nicht klein in einer Funktion, die nativer Code je Element aufruft | NR4; Signaturen nativer Operatoren mit Funktionsparameter fehlen |
| Abbruch nach GPU-Daten, wenn der Zustand ein Record aus Rastern ist (wie in `06`) oder die Bedingung ein Name statt eines `fn` | braucht Typen und den Fluss von Funktionen |
| Funktionsargument im rekursiven Aufruf (3 Nr. 4, letzter Satz) | braucht den Fluss von Funktionen durch Parameter |
| dasselbe Gerät unter zwei Deklarationen (E18 Regel 2) | braucht, welches Feld ein Gerät benennt |
| alle Hinweise des Preflight (NE) | hängen an Messungen und an Deklarationen |
| `:key` am CPU-Pool | R1 ist offen; die Regel ist da, ohne Code und ohne Fall |

## 8 Kritische Bewertung

Was die Analyse trägt:

- Die 14 Ports und die Liste in `17` sind echte Funde nach geltendem Wortlaut, an Programmen, die vor den Regeln geschrieben wurden.
- Die drei wiedergefundenen Posten aus 10.4 zeigen, dass Regeln aus dem Text dasselbe finden wie das Lesen von Hand.
- Das Einstreuen prüft acht Regeln an 93 Orten, für die niemand einen Fall geschrieben hat, auch in GPU-Körpern, Deklarationen und Operatoren.
- Der Mutationstest gibt eine Zahl dafür, wie fest die Fälle die Regeln halten: 89 %, bei der unabhängig gebauten ersten Fassung 85 %.
- Der Lint hält die Regeln am Text. An zwei erfundenen Änderungen an einer Kopie von `kern.md` schlägt er richtig an (ein umformulierter Satz, ein angehängter Nachtrag), und er hat die neue Regel ohne Wortlaut gemeldet.

Was sie nicht trägt:

1. Derselbe Autor. Die 63 neuen Fälle habe ich aus den Regeln heraus geschrieben. Dass 87 von 89 genau treffen, sagt deshalb wenig. Abschnitt 4 ist der Beleg dafür: grün, und doch fehlten zehn Dinge. Unabhängig sind der Korpus, das Einstreuen, das Umbenennen, der Mutationstest und das Gegenzählen, weil es vom Text ausgeht und nicht vom Code.
2. Das Gegenzählen deckt 29 Zeilen. Der Rest von `kern.md` ist nicht gegengezählt.
3. Dünn belegt ist genau das Neue. Zu NF Schritt 1 und 2 hat der Korpus fast keine Programme. Die Regeln dazu sind grün, aber ihr einziger Beleg sind meine eigenen Fälle. In den Graden aus `formal.md`: Grad 0 bis 1.
4. Arten statt Typen. An 18 % der Bedingungen, 13 % der Sammlungen im `for-each`, 4 % der Zellen und 22 % der Ergebnisse von Aufrufen in den Programmen kennt die Probe keine Art. Jede Regel, die an der Art hängt, schweigt dort, und sie sagt nicht, dass sie schweigt. `(texture x)` war so ein Fall.
5. Annahmen über die Bibliothek. 199 Köpfe ohne Signatur; was an ihren Eigenschaften hängt, ist geraten. Die Signaturen-Datei (NM) bleibt die Vorbedingung.
6. Der Mutationstest zeigt 34 Änderungen, die kein Fall bemerkt. Eine ändert nur den Text einer Meldung. Der Rest sind Zweige ohne Fall: die Bedingungen von W02, W06, F13 und F53, die an genau einem Fall entwickelt sind (7); ein Operator mit GPU-Zustand in einer `:exact`-Island (4); Felder wechselnder Größe außerhalb eines Slots (3); Funktionen in einer Zelle (3); nativer Code in `:exact` (2); die Zahl der Argumente (3); `:key` am CPU-Pool (2, hängt an R1); die Einzelheiten von "nicht klein" (2); Kreise und Vorwärtsverweise (3); einzelne weitere (4). Und er ändert nur den Teil mit den Regeln (778 Zeilen). Der Durchgang über den Baum (1028 Zeilen), in dem ein Teil der Logik steht, ist nicht dabei.
7. Der Lint prüft, dass ein Satz noch dasteht und sein Absatz gleich ist. Er prüft nicht, ob die Funktion den Satz richtig umsetzt, und er sieht keine neue Regel, die an anderem Ort dazukommt. Dass 10.4 "13" sagt und 9.1 und 9.2 "15" zählen, hat das Nachzählen gefunden.
8. Es ist die einfachste Sorte. Nichts hier sagt etwas über die Bedeutung (`prev`, Aktivierung, fehlende Werte), über den Swap oder über Abläufe. Von den 18 Zusagen in `formal.md` trifft diese Analyse keine.
9. Die Probe ist an ihrer Grenze. Von 1286 auf 2204 Zeilen für 22 Regeln; der Durchgang über den Baum trägt inzwischen ein Dutzend Sonderlisten. Für ein echtes `check` braucht es Typen und eine Zwischenform. Als Werkzeug für den Entwurf reicht sie.

## 9 Durchgespielt

| Was | Ergebnis |
| --- | --- |
| Der offene Vorschlag aus NF Abschnitt 6, Punkt 2 (`:work`), als Regeln außerhalb der Probe (`vorgelegt.py`) | Die vier Fehler (mit `:exact`, im Bildtakt, mit `:catch-up`, im Sample-Takt) und zwei der drei Hinweise (`output` dort, Pass auf der GPU dort) lassen sich hinschreiben. "Logik für Geräte" nicht ohne Lesart; die Probe nimmt: Events von außen, in Zustand gefaltet. Das gehört vor der Entscheidung geschärft. |
| `bau` aus Abschnitt 6 mit `(port bau baum :init (Leaf))` | geht durch. Ohne `:init` meldet E-PORT-02. |
| `35` mit `:work true` an `archiv` | kein Fehler, kein Hinweis |
| Die drei Skizzen aus Abschnitt 6 (Punkt 10, Punkt 11, Beispiele) | kein Fund |
| Rückblick: die doppelte Teilung in der ersten Skizze zu Punkt 11 (Y43) | hätte die Probe nicht gefunden. Das ist Bedeutung und Zeit, nicht Form. |
| Rückblick: E15 und N11 (Startwert am Port, 30.11. und 01.12.) mit dieser Regel am selben Tag | 14 Funde sofort. So blieb es drei Tage unbemerkt, durch alle Gruppen hindurch. |
| Rückblick: E11 (`bounded`, 30.11.) mit dieser Regel am selben Tag | `17` sofort. |
| Rückblick: NF Schritt 1 mit diesen Regeln am selben Tag | dieselben zwei Programme, die von Hand in 10.4 kamen (`24`, `25`); nichts darüber hinaus |
| Vorschau: NR9 wird mit "gilt auch für Geräte" beantwortet | 7 Eingänge im Kopf mehr, dazu bis zu 14 Orte mit fremden Ports; die Probe nennt sie, sobald eine Zeile geändert ist |
| Vorschau: Morgen ändert sich ein Satz in `kern.md` | Der Lint nennt die Regel und die Nachbarn im selben Absatz. |
| Vorschau: Jemand schreibt eine Regel falsch oder halb | Vier eigene Fehler dieser Fassung fanden der Lauf über die Programme (2), die Reparatur und das Umbenennen. Zehn halbe Regeln fand erst das Gegenzählen. Etwa jede neunte kleine Änderung an der Logik bliebe unbemerkt. |

## 10 Folgerungen

1. Der statische Checker lohnt sich: 15 neue Funde im Korpus und 13 Fragen an den Text aus einem Arbeitsgang.
2. Die niedrigste Frucht ist das Register. Die meisten Mängel waren fehlende Teile von Regeln, und die findet nur, wer gegen eine Liste zählt, die es vor dem Code gab. Zu Funktion, Fall und Reparatur gehören deshalb: je Satzteil des Wortlauts eine Probe, daneben Gutfälle, und der Mutationstest als Zahl.
3. Ein Checker muss sagen, wo er nicht urteilen kann. Schweigen sieht aus wie Zustimmung.
4. Dass das Modell baut, wer nur den Text hat, bestätigt sich von der anderen Seite: Diese Fassung hat gebaut, wer die Regeln kannte, und sie hatte die Mängel aus Abschnitt 4.
5. Der nächste Gewinn liegt nicht in mehr statischen Regeln, sondern darin: die 15 Funde und NR1 bis NR13 entscheiden; die neuen Regeln und Fälle von jemandem gegenlesen lassen, der nur den Text hat; den Rest von `kern.md` gegenzählen; dann Interpreter und Planer.

## Aufruf

```
python3 fuga_check.py <korpus-ordner> [--json datei]
python3 fuga_check.py --lint <ordner mit kern.md> [--stand wortlaut_stand.json]
python3 gegenprobe.py <korpus-ordner>
python3 zeilenprobe.py <korpus-ordner>
python3 mutation.py <korpus-ordner> [anzahl] [seed]
python3 vorgelegt.py <korpus-ordner> <nf-abschluss.md>
```

Gerechnet ist an einer Kopie des Korpus, in der die neuen Fälle aus `neu/fehler/` unter `fehler/` und die Gutfälle aus `neu/gut/` unter `gut/` liegen. `--lint` braucht nur die `.md`-Dateien.
