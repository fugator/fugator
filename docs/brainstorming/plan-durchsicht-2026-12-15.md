# Plan aus der Durchsicht vom 15.12.2026

Arbeitspapier zu [Issue #225](https://github.com/fugator/fugator/issues/225). Johannes hat am 15.12.2026 um 13:59 UTC im Projekt-Thread „Plan aus der Durchsicht ausarbeiten“ eine Durchsicht von außen (`review-stand-2026-12-15.md`, geprüft an `main` bei d0547fa) und sieben Punkte daraus geschickt, mit der Bitte: „schätze mal ein ... und lass das diskutieren“. Um 14:28 UTC kam eine Frage dazu: „die alten fuga programme wurden ja geschrieben ... als noch kein Model existierte ... waren zum testen was alles geht ... sollten wir die Programme nicht einfach neu schreiben?“ Auf den Vorschlag, die alten als Archiv liegen zu lassen, die neuen von seinen Szenarien her zu schreiben und den Fortschritt daran zu messen, wie viele der neuen das Modell bestimmt, antwortete er um 14:29 UTC mit „OK“. Diese Richtung ist hier gesetzt; ihre Einzelheiten stehen zur Entscheidung.

Das Papier schätzt jeden Punkt ein, widerspricht, wo ich es anders sehe, und schlägt eine Reihenfolge vor. Es entscheidet nichts (AGENTS.md Regel 7). Geprüft an `main` bei 9492a70 und am Zweig von PR 191 (Typen, Records und `match`) bei 4988474, der gerade gemergt wird; alle Läufe mit `python model/spec.py run`. Was ich von Hand aus den Sätzen gerechnet habe, steht dabei.

## 0 Kurz

1. Der Maßstab 01-julia ist richtig. Ich würde ihn in vier Stufen messen (J0 bis J3, Abschnitt 1.3), weil „das Modell bestimmt 01-julia“ zwei große Dinge verdeckt: Ohne ein Drehbuch für die Eingaben bleibt die Leinwand leer, und nach ADR-0054 muss das Modell dann auch die Pixel des Bildes auf das Bit festlegen.
2. Das erste neue Programm ist 01-julia selbst, als Szenario SZ-16 „Malen mit dem Tablett“: Zwei Änderungen genügen, und es hat keinen Befund mehr. Die alten Programme werden nicht nachgezogen; was sie heute zeigen, ist Stoff für die neuen (Abschnitt 1.5).
3. Deine Reihenfolge passt für den Korpus. Für 01-julia fehlen darin Module (entschieden, nicht gebaut) und ein Paket „Quellen und Drehbuch“. Die Leinwand `world` braucht außerdem Zeit, die Deklaration eines Controls und `Curve` als Datentyp früher, als deine Liste sie bringt.
4. Von den vier Paketen, deren Karten beantwortet und die noch nicht gebaut sind, bringt nur Module 01-julia weiter.
5. P1 und die Ordnung der Islands nach dem Namen hast du schon selbst auf Karten entschieden (ADR-0036 F2 am 10.12., ADR-0056 F4 am 11.12.). Eine Karte jetzt öffnet diese Antworten wieder. Bei P1 empfehle ich, es so zu lassen, wegen des Zustands beim Swap; die Karte kommt, sobald PR 191 auf `main` ist.
6. Punkt 6 ändert ADR-0047 und braucht eine neue Entscheidung, und sie muss vor dem Paket der Reparaturen kommen: Nach ADR-0047, wie es gilt, bräuchte dieses Paket rund sechs Karten.
7. Der Prüfstein von Punkt 6 muss schärfer sein als „ein Programm zeigt einen Unterschied“, sonst begrenzt er nichts. Ein Entwurf der Sätze steht in Abschnitt 6.
8. Punkt 7 lässt eine Lücke. Abschnitt 7 schlägt eine genaue Regel vor.
9. Die Vorschläge 3, 5 und 6 der Durchsicht fehlen in deinem Prompt; meine Sicht steht in Abschnitt 8. Was ich von dir brauche, steht in Abschnitt 10.

## 1 Maßstab: 01-julia

### 1.1 Was das Modell heute sagt

| Stand | Befunde | Halte |
| --- | --- | ---: |
| `main` 9492a70 | `E-PORT-02` Zeile 52 | 25 |
| PR 191 4988474 | `E-TYP-07` Zeile 44, `E-PORT-02` Zeile 52 | 32 |

Mit PR 191 hält das Modell nicht mehr an `defrecord`, `defenum`, `match` und `|>`, dafür an den Typen der Bibliothek, und es meldet einen zweiten Befund: In Zeile 44 hängt `append` ein einzelnes `Stroke` an, wo eine Liste stehen muss (COLL-27 nennt die Zeile selbst).

### 1.2 Die heutige Fassung

Zwei Änderungen genügen:

```
-  :out [(strokes (List Stroke))]
+  :out [(strokes (List Stroke) :init (list Stroke))]

-  (append acc (Stroke :id s.id :curve s.curve :width s.width
-                      :color (control brush-color) :born now))
+  (append acc (list (Stroke :id s.id :curve s.curve :width s.width
+                            :color (control brush-color) :born now)))
```

Mit beiden meldet der Prüfer auf PR 191 nichts mehr, und `spec.py run` hält an 32 Stellen. Der Prüfer nennt von einem verschachtelten Ausdruck nur die äußerste Form der Bibliothek; was „dahinter“ steht, habe ich aus dem Text gelesen.

| Teil | Stellen in 01-julia | Paket | Stand |
| --- | --- | --- | --- |
| Module | `module`, `use` (Zeilen 5, 6) | Module (PR 212) | Karten beantwortet, nicht gebaut |
| Typen der Bibliothek | `Vec2`, `Color`, `StrokeId`, `ShowTime`, `PenEvent` mit dem Fall `Committed`, `(Curve PenSample)` | Bibliothek Teil 1 | offen |
| Operatoren der Bibliothek | `merge` (EACH-33 ist entschieden, der Code fehlt), `remove-where`, `rgb`; dahinter `smoothstep`, `noise2`, `shift-hue`, `fade`, `=` auf `StrokeId` | Bibliothek Teil 1 und 2 | offen |
| Zeit | `now` (Kasten `time-values`), `seconds`, `ShowTime`; `:born now` steht schon in `world` | Bibliothek Teil 1 | offen |
| Quellen | `pen :from huion`, `cmd` ohne `:from` (Kasten `sources`) | Quellen und Drehbuch (fehlt in deiner Liste) | offen, Gruppe NG |
| Controls | die Angaben `:range`, `:slew`, `:owner` (Zeilen 25 bis 28); `world` liest `(control brush-color)` | Quellen und Drehbuch | offen |
| Zeichnen | `draw-strokes` mit `:grow`, `:offset`, `:color`; `paper-grain`, `over`, `pen-overlay` | Zeichnen und Kurven | offen |
| Ausgänge | `output` zweimal (Kasten `outputs`) | Deklarationen und Geräte (`Output` der `Venue`) | offen |
| Geräte | `Venue` mit `Output`, `Pen` mit `OneEuro` und `FitCurve` | Deklarationen und Geräte | offen, Gruppen NG, NJ |
| Show | `Presets`, `Cues` mit `:recall`, `:fade`, `:then` und `Send`, `Bindings` mit `midi-cc`, `key`, `Go`, `Panic` | Show-Engine | offen, Gruppen NK, NI |

01-julia braucht keinen der Grundoperatoren `>`, `and`, `min` und `sin`; der übrige Korpus braucht sie (Abschnitt 2.2).

### 1.3 Was „bestimmt“ heißen soll

Zwei Dinge stecken in dem Satz, die man vorher sehen sollte:

- **Eingaben.** Der Treiber des Korpus rechnet vier Ticks ohne Eingaben (`model/drivers/korpus.py`). Ohne Stift-Events bleibt die Leinwand leer; auch ein vollständiges Modell bestimmte 01-julia dann nur so, dass nichts geschieht. Der Maßstab braucht ein Drehbuch: welche Events in welchem Tick kommen, etwa ein Strich in Tick 1, ein zweiter in Tick 2 und das Clear aus Cue 3 in Tick 3. Wie ein Beispiel das schreibt, ist eine Frage an die Werkzeuge, wie sie Karte T1 von Speichern und Laden für `;; === swap k` beantwortet hat (ADR-0076; sie gilt mit dem Merge von PR 211). Was eine Quelle liefert und wo ihre Events im Tick stehen, ist Sprache (Gruppe NG in kern 10.3, Kasten `sources`).
- **Bilder auf das Bit.** Nach ADR-0054 Satz 2 gibt die Engine dieselben Werte wie das Modell, auf der CPU auf das Bit. Bestimmt das Modell den Ausgang `wall`, legt es die Pixel von `draw-strokes` und `paper-grain` fest: wie ein Strich ein Texel deckt, ob mit Kantenglättung, welche Bits `noise2` gibt (NR-77). Das geht, auf kleinen Rastern mit einer Formel je Texel, aber es ist eine Wurzel des Pakets Zeichnen und keine Kleinigkeit.

Ich schlage vier Stufen vor:

| Stufe | Was dann gilt | Was es braucht |
| --- | --- | --- |
| J0 | SZ-16 mit der heutigen Fassung von 01-julia hat keinen Befund, und ein Treiber prüft das | die Seite SZ-16 und ein Treiber der Szenarien (1.4) |
| J1 | `world` ist bestimmt: Aus einem Drehbuch mit Strichen und Kommandos rechnet das Modell die Liste `strokes` in jedem Tick | Module; Bibliothek Teil 1 mit Zeit und `Curve` als Datentyp; Quellen und Drehbuch mit den Deklarationen der Controls |
| J2 | `main` ist bestimmt bis auf die Pixel: was `main` an `draw-strokes` gibt, mit `smoothstep`, `noise2`, `shift-hue`, `fade` und den Delegates | Bibliothek Teil 2, Zeichnen Teil 1 |
| J3 | Das Bild ist bestimmt, auf das Bit, und der Prüfer prüft Deklarationen und Show | Zeichnen, Geräte, Show-Engine |

**Empfehlung:** J1 als nächstes Ziel. J1 ist die Leinwand als Daten, der Kern von Julias Show; Blueprint v4 nennt sie als Spike S6 („Leinwand als Funktion der Striche“).

### 1.4 Den Korpus neu schreiben

**Gesetzt** (dein „OK“ um 14:29 UTC): Die alten Programme bleiben als Archiv liegen. Die neuen werden von den Szenarien her geschrieben, vom Ziel auf der Bühne, nicht danach, was das Modell schon kann. Fortschritt heißt: wie viele der neuen das Modell bestimmt. Das hält den Maßstab außen; schriebe man vom Modell her, mäße er wieder nur, was das Modell selbst sagt.

**Zur Entscheidung:**

- **Wo die neuen Programme liegen.** Vorschlag: auf den Seiten der Szenarien unter `docs/product/`, je Seite ein Programm, geprüft von einem Treiber unter `model/drivers/`, wie das PRD ihn schon vorsieht („durchgespielt werden sie von einem Treiber unter `model/drivers/`“). Heute tragen die Fuga-Blöcke der Szenarien keine Angaben und werden nicht geprüft (PRD, Abschnitt Szenarien). Der Treiber meldet je Szenario: Fehler, bestimmt oder nicht bestimmt mit dem ersten Halt; ein Fehler lässt `check` scheitern. Die andere Möglichkeit, ein neuer Ordner unter `korpus/`, trennte das Programm von seiner Seite.
- **Welche zuerst.** SZ-16 mit der heutigen Fassung von 01-julia, dann die Szenarien des MVP (Abschnitt 4): SZ-01, SZ-06, SZ-08 und die Teile von SZ-05 und SZ-07, die das MVP braucht.
- **Wie geschrieben wird.** In heutigem Fuga, wo eine Regel es sagt; wo keine Regel etwas sagt, so, wie die Szene es braucht. Die Halte zeigen dann, was fehlt. Jedes neue Programm bekommt einen eigenen Modulnamen: 01-julia erklärt `(module kopffarben.painting)`, 35-speichern und 38-ausfall benutzen es, und nach dem Dokument von Module wären zwei Module desselben Namens `E-NAME-02`.
- **Was mit den alten geschieht.** Nichts. Ihre erwarteten Befunde (ADR-0037) bleiben, und sie werden nicht nachgezogen. Damit entfällt „die anderen sieben ebenso nachziehen“ aus Punkt 1.

SZ-16 ist eine Seite unter `docs/product/` und damit Klasse C; der Treiber ist ein Werkzeug, Klasse B, mit einer Entscheidung im Bereich `tooling` (Regel 18). Das sind zwei Issues verschiedener Art, nicht eines, das geteilt wird, um die Klasse zu senken.

**Malen mit dem Tablett.** SZ-07 hat einen Akt „Malen“, aber dort malt die Rückkopplung mit Kamera, kein Stift. SZ-16 bekäme die nächste freie Nummer nach PR 224 (dort SZ-08 bis SZ-12 und die Vorschläge SZ-13 bis SZ-15): Julia malt auf dem Huion, Striche wachsen, Wobble und Farbton kommen über MIDI, Cue 3 löst die Leinwand auf und leert sie, die Wand und Julias Display zeigen dasselbe Bild mit und ohne Stift-Overlay. Programm ist die heutige Fassung von 01-julia, der Ablauf ist ihr Drehbuch.

### 1.5 Was die alten Programme heute zeigen

Mit PR 191 bekommen 15 Programme des Korpus einen Fehler. Die Durchsicht zählte acht an `main` bei d0547fa; sieben kommen mit PR 191 dazu (17, 18, 20b, 24, 26, 31 und `projekt/welt`), und PR 191 erwartet sie nach ADR-0037. Nachgezogen werden sie nicht mehr (1.4); die Tabelle zeigt, was beim Neuschreiben beißt.

| Programm | Fehler auf PR 191 | so ginge es heute | Art |
| --- | --- | --- | --- |
| 01-julia | `E-TYP-07` Z. 44, `E-PORT-02` Z. 52 | wie 1.2 | umschreibbar |
| 04-audio | `E-PORT-02` Z. 25 | `:init` am Port `bands` | umschreibbar |
| 15-strich-leben | `E-TYP-07` Z. 63, `E-PORT-02` Z. 101 | wie 01-julia | umschreibbar |
| 16-abend | `E-PORT-02` Z. 105 | `:init` | umschreibbar |
| 17-rauch | `E-TYP-03` Z. 54, `(List Emitter :max 8)` | `(List Emitter)` am Parameter und `(bounded es 8)` am Aufruf; `bounded` ist eine Funktion auf Werten, kein Typ | umschreibbar |
| 18-klang | `E-TYP-07` Z. 63; `E-TYP-09` Z. 72: der `Int`-Zähler `off-for` wird mit einer `Float`-Zeit verglichen | `(list …)`; das Feld als `Float` | umschreibbar |
| 20b-hotswap-nachher | `E-FORM-03` Z. 10: `:default` an einem Feld von `defrecord` | gehört zur Migration beim Swap (ND); ohne `:default` verliert das Programm seinen Zweck | wartet auf „Rest des Hot-Swap“ |
| 23-auswege | `E-FORM-03` Z. 14 und 25: `:wgsl`, `:wgsl-pass` | der Ausweg nach WGSL gehört zu `defnative` (NJ), offen | wartet auf eine Entscheidung |
| 24-delegates | `E-TYP-03` Z. 22: `(Op [Voice] Float)` | `(Fn [Voice] Float)`; einen Typ `Op` gibt es nicht (NF) | umschreibbar |
| 26-schwarm | `E-AUFRUF-01` Z. 36, 37: `mean` mit Projektion und `:empty` | `(mean (for-each [o nb] o.pos) :else b.pos)`, wie COLL-09 es nennt; eine Projektion mit `:else` wäre `E-SAMMLUNG-07` (COLL-46) | umschreibbar |
| 31-daten | `E-AUFRUF-02` Z. 22: `Branch` mit Namen | Payload nach Position | umschreibbar |
| 33-schritte | `E-TYP-09` Z. 17: `(* 0.02 i)` mit `i` aus `(range 40)`; `E-PORT-02` Z. 49 | `:init`; statt `range` etwa `(iterate-all 0.9 39 (fn [s i] (- s 0.02)))`, umständlich, aber ohne Fehler (auf PR 191 gerechnet) | umschreibbar |
| 36-bedienung | `E-PORT-02` Z. 50, 51 | `:init` | umschreibbar |
| 38-ausfall | `E-PORT-02` Z. 38 | `:init` | umschreibbar |
| projekt/welt | `E-TYP-07` Z. 22 | `(list …)` | umschreibbar |

Was davon beim Schreiben beißt: `:init` an jedem gelesenen Wert-Port (acht Programme), `(list x)` statt `x` an `append` (vier), `Int` gegen `Float` (18, 33), der Ausweg nach WGSL (23) und Standardwerte für die Migration (20b). Solche Stellen spürt man beim Schreiben; sie sind gute Kandidaten für Karten nach Punkt 6.

## 2 Reihenfolge (Punkt 2)

### 2.1 Was die beantworteten, ungebauten Pakete bringen

| Paket | PR | bringt 01-julia | sonst |
| --- | --- | --- | --- |
| Typen, Records, `match` | 191 | ja | wird gerade gemergt |
| Module | 212 | ja: `module`, `use` | alle 41 Programme unter `korpus/` beginnen mit `module` |
| Übergänge | 199 | nein: `:fade` am Cue und Presets mit Morph bleiben im Kasten `show-engine` (NK) | SZ-01, `xfade`, `retain` |
| Restfragen | 206 | nein: an keiner seiner zwölf Fragen hält die heutige Fassung an | 73 Beispiele der Spezifikation |
| Speichern und Laden | 211 | nein, 01-julia hat kein `Stored`; aber Grundlage für den Rest des Hot-Swap (Kapitel 69-swap) | 35-speichern, 20a/20b, SZ-06 |
| Kern-Verweise | 221 | nein, es zählt nur | pausiert |

Ihre Karten sind beantwortet; bauen kostet dich nur noch den Merge, liegen lassen kostet später neues Lesen. Ich würde sie deshalb weiter bauen, mit Module vorn, weil nur Module den Maßstab bewegt: Module und Übergänge zuerst, dann Restfragen und Speichern und Laden. So hast du es um 14:39 UTC schon gesagt.

### 2.2 Deine Reihenfolge, an 01-julia gehalten

1. **Bibliothek.** Richtig als Erstes, aber 01-julia braucht einen anderen Teil als `>`, `and`, `min`, `sin`. Ich würde teilen. Teil 1 bringt, was `world` braucht: `merge`, `remove-where`, `rgb`, die Typen `Vec2`, `Color`, `StrokeId`, `ShowTime`, `Curve` als Datentyp (gezeichnet wird er erst im Paket Zeichnen), `now` und `seconds`; dazu die Grundoperatoren des übrigen Korpus, `>`, `<=`, `and`, `or`, `min`, `max`, `abs`, `floor`, `sqrt`, `lerp`, `clamp`, `str`, und als Bequemlichkeit einen Operator von `Int` nach `Float` (33-schritte geht ohne ihn, aber umständlich). Teil 2 bringt `smoothstep`, `noise2`, `shift-hue`, `fade`, `sin` und die anderen transzendenten Funktionen. Darin steckt eine Wurzel, die man auf der Bühne nicht spürt: welche Bits `sin` und `noise2` geben (NR-77, ADR-0054).
2. **Quellen und Drehbuch** fehlen in deiner Liste. Ohne sie ist J1 leer. Das Paket sagt, was ein Gerät und die Show an einen Port liefern, wo diese Events in der Ordnung des Ticks stehen (mit EACH-33 und ISLAND-08, Abschnitt 3.3), was die Deklaration eines Controls mit `:range`, `:slew` und `:owner` liefert, und wie ein Beispiel ein Drehbuch schreibt. Das ist die Gruppe NG aus kern 10.3 und der Teil von NK, der `Send` in einem Cue betrifft. Hier wird entworfen, nicht übertragen; Karten sind wahrscheinlich.
3. **Zeichnen und Kurven.** Richtig an dieser Stelle. Wurzeln: der 2D-Raum auf 16:9 (Abschnitt 3.2), wie ein Strich ein Texel deckt, wie eine `Curve` gezeichnet wird. `OneEuro` und `FitCurve` stehen in 01-julia am `Pen`; ob sie zur Bibliothek oder zum Gerät gehören, sagt das Paket.
4. **Deklarationen und Geräte.** Groß und fast ganz offen: NG, NJ, NK und NI stehen in kern 10.3 unter „Offen, in den Gruppen“. Ich würde teilen: (a) `Pen`, `Venue`, `Output`, also was 01-julia erklärt; (b) die Show-Engine mit `Presets`, `Cues`, `Bindings` und Arbitration. Hier spürt man die Antworten auf der Bühne am meisten; die meisten Karten kommen von hier.
5. **Fehler** (`catch`, `try`). Entschieden in `ne-abschluss.md` (5.2b und 6.x), also vor allem Übertrag mit wenigen Karten. 01-julia braucht es nicht; 19-fehler und 23-auswege brauchen es.
6. **Rest des Hot-Swap** (Umbenennen, Migration, Plan, Bewährungszeit). Entschieden in `nd-abschluss.md`; braucht Speichern und Laden vorher (Kapitel 69-swap). 20a/20b und SZ-06 brauchen es, 01-julia nicht.

### 2.3 Vorschlag

1. PR 191 wird gemergt (läuft); danach die Karte zu P1 (Abschnitt 3.1).
2. Die Entscheidung zu Punkt 6 als Vorschlag (Abschnitt 6); dein Merge entscheidet.
3. Daneben, klein: SZ-16 und der Treiber der Szenarien (J0); Schritt 1 des Werkzeugs zur Mutation (Abschnitt 7).
4. Nach der Entscheidung zu Punkt 6: das Paket der Reparaturen (Abschnitt 5).
5. Bau der beantworteten Pakete, zwei zugleich: Module und Übergänge, dann Restfragen und Speichern und Laden.
6. Dokument und Bau von Bibliothek Teil 1, dann Quellen und Drehbuch. Ziel J1.
7. Bibliothek Teil 2, Zeichnen und Kurven. Ziel J2, dann das Bild für J3.
8. Deklarationen und Geräte, Show-Engine. Ziel J3.
9. Fehler, Rest des Hot-Swap.

Fehler und Hot-Swap stehen hinten, weil der Maßstab sie nicht braucht. Das MVP braucht sie (Abschnitt 4); weil beide vor allem entschiedenen Text übertragen und dich wenig Zeit kosten, können sie neben Schritt 7 und 8 laufen, wenn das Budget reicht. Dokumente eines Schritts können neben den Bauten eines früheren laufen (ADR-0077 Satz 1).

## 3 Drei Stellen an echten Programmen (Punkt 3)

### 3.1 Paket Typen, P1: `(prev a 0)`

| Programm | `main` | PR 191 |
| --- | --- | --- |
| `(let [a 1.5 b (prev a 0)] b)` | nicht bestimmt (`signatures`) | `E-TYP-05`: 'a': erwartet Int, ist Float |
| `(let [a 1.5 b (prev a 0.0)] b)` | 0.0, 1.5, 1.5, 1.5 | ebenso |
| `(let [a 1.5 b (+ a 1)] b)` | nicht bestimmt (`signatures`) | 2.5, 2.5, 2.5, 2.5 |

**Warum.** NUM-08: Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird; deshalb geht `(+ a 1)`. Im Startwert gilt das nicht: PREV-07 sagt, der Startwert allein bestimmt den Typ der Zelle, und PREV-08, ein Zahlliteral ohne Punkt als Startwert ist ein `Int`. PREV-12 erwartet dann an `a` den Typ der Zelle, und das ist `E-TYP-05`.

**Das hast du schon entschieden.** Die Frage stand am 10.12. auf deiner Karte F2 des Pakets Werte und Typen: „Wirkt eine Erwartung in den Startwert eines `prev`? A der Startwert allein; B wie jede Stelle“. Du hast A gewählt (ADR-0036, versiegelt); daraus kommen PREV-07 und PREV-08, die PR 191 auf `decided` setzt. P1 hat mit PR 191 nur noch den Code des Fehlers festgelegt (NR-45, ADR-0063, PREV-12). Eine Karte jetzt öffnet also deine eigene Antwort wieder. Das geht: Wählst du B, folgt ein Vorschlag nach dem Skill `propose-decision`, der Teile von ADR-0036 und ADR-0063 ersetzt.

**Im Korpus.** Kein Programm schreibt `(prev x 0)` für einen `Float`; jede `Float`-Zelle beginnt mit `0.0`, etwa 04-audio Zeile 27 `(prev kick 0.0)`, 18-klang Zeile 22, 20a Zeile 12. Die Karte zeigt deshalb 04-audio mit `0` statt `0.0`; das Modell hält dort heute früher an (`seconds`, `exp`, `max`), die Werte der Karte sind also von Hand gerechnet. Die Fehler in 33-schritte und 18-klang sind verwandt, kommen aber aus NUM-05 („Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.“); B änderte an ihnen nichts.

**Was man spürt.** Beim Schreiben ist B bequemer. Auf der Bühne hängt mit B der Typ einer Zelle an dem, was in sie geschrieben wird. Ändert ein Swap diesen Ausdruck von `Float` zu `Int`, ändert sich der Typ der Zelle, und ein gehaltener Stand trägt seinen Typ (`nd-abschluss.md` N18, „Typ-Hash“); die Zelle verlöre ihren Wert mitten in der Show. Mit A bekommt derselbe Swap `E-TYP-05`, wird nicht übernommen, und der Wert bleibt.

**Empfehlung:** A, so wie am 10.12. Die Karte kommt, wie du sie verlangt hast, sobald PR 191 auf `main` ist: „Soll `(prev a 0)` ein Fehler bleiben, wenn `a` ein `Float` ist?“, mit A „Ja, wie am 10.12. entschieden“ und B „Nein, neu vorschlagen“.

### 3.2 Der 2D-Raum von 0 bis 1 auf 16:9

RASTER-12 (entschieden auf deiner Karte F5 des Pakets Raster und GPU, ADR-0058): „In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; …“. Auf einem Ausgang mit 1920 × 1080 Pixeln heißt das:

| Angabe im Raum | waagrecht | senkrecht |
| --- | ---: | ---: |
| Breite 0.01 | 19.2 px | 10.8 px |
| Kreis mit Radius 0.1 | 192 px | 108 px |

Ein Pinsel, dessen Breite in diesem Raum steht, ist eine liegende Ellipse im Verhältnis 1.78 zu 1, ein Kreis ebenso. In 01-julia trägt jeder Strich `:width s.width` aus dem `PenEvent`.

Mögliche Antworten im Paket Zeichnen, nicht jetzt:

- a: RASTER-12 bleibt, `draw` misst Breiten und Radien in Einheiten der Höhe. Runde Pinsel; Orte bleiben 0 bis 1.
- b: Für `draw` geht `y` von 0 bis 1 und `x` von 0 bis 16/9. Quadratische Einheiten; ändert RASTER-12 und braucht eine neue Entscheidung.
- c: Breiten in Pixeln des Ausgangs. Rund, aber dieselbe Show sieht auf zwei Ausgängen mit verschiedener Auflösung verschieden aus.

**Plan:** die erste Karte des Pakets Zeichnen, mit einem Bild desselben Strichs unter a, b und c auf 16:9, gerechnet bevor eine Regel darauf baut; Programm ist SZ-16.

### 3.3 Die Ordnung nach dem Namen der Island

Was gilt: ISLAND-08 (`proposed`): „Ein Tick liest seine Nachrichten nach der Island des Senders geordnet und die einer Island in der Folge des Sendens.“ ISLAND-25 (entschieden auf deiner Karte F4 des Pakets Islands am 11.12., ADR-0056): „Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“ EACH-33 (entschieden): „`merge` führt Events jeder Herkunft in der Tick-Ordnung zusammen; stehen zwei an derselben Position, kommt zuerst das aus dem früheren Argument.“ Die Kosten standen schon in NR-46 bei Antwort 1: Wer eine Island umbenennt, „ändert die Reihenfolge, in der andere Islands ihre Nachrichten lesen, ohne deren Code zu ändern“.

**In 01-julia, wie es dasteht,** entscheiden ISLAND-08 und ISLAND-25 nichts. Der Strich kommt vom Gerät `huion` (Port `pen`, `:from huion`), das Clear aus Cue 3 (`:then [(Send world cmd (Clear))]`); beides ist keine Island. Wo Events eines Geräts und Aktionen der Show in der Ordnung des Ticks stehen, sagt kein Text (Kasten `sources`, Gruppe NG). Stünden beide an derselben Position, nähme EACH-33 den Stift zuerst, weil er das frühere Argument von `merge` ist: Der Strich kommt dazu, dann leert das Clear die Leinwand, und `strokes` ist leer. Stünde das Clear vorn, bliebe ein Strich.

**Eine Variante, in der die Namen entscheiden:** Das Clear sendet eine Island `pult`, die Striche reicht eine Island `stift` weiter; beides kommt im selben Tick bei `world` an.

| Absender | Folge im Tick | `strokes` danach |
| --- | --- | --- |
| `pult` und `stift` | `pult` vor `stift`: Clear, dann der Strich | ein Strich |
| `pult` heißt jetzt `zpult` | `stift` vor `zpult`: der Strich, dann Clear | leer |

Von Hand gerechnet aus ISLAND-08, ISLAND-25 und EACH-33; das Modell hält an `merge` (Kasten `library`). Wer eine Island umbenennt, ändert also das Bild einer anderen, ohne deren Code zu ändern. Das spürt man auf der Bühne.

**Plan:** eine Karte im Paket Quellen und Drehbuch, mit SZ-16 und dieser Variante. Sie öffnet deine Antwort vom 11.12. wieder; Antworten etwa: der Name wie heute; eine feste Kennung, die einen Swap übersteht, wie NR-16 sie verlangte; die Folge im Text. ISLAND-25 zu ändern braucht eine neue Entscheidung.

## 4 PRD (Punkt 4)

Ein Entwurf aus Blueprint v4 Abschnitt 1 und 15 und Spezifikation v0.2 „Zweck und Leitprinzipien“. Das PRD schreibst du; der Text kommt erst nach deinem Wort in `docs/product/PRD.md`, in einem eigenen Pull Request (Klasse C), und erst nach PR 224, der dieselbe Datei ändert.

**Zweck.** Fugator ist eine Engine für GPU-Live-Coding, Shows und Installationen, die ein LLM genauso bedienen kann wie ein Mensch. Fuga ist ihre Sprache: Lisp-artig, mit Nebenläufigkeit, Verteilung, Bedienung und Inhalten als Teil der Sprache. Der erste Bau trägt Projection Painting live auf einem Rechner.

**Für wen.** Kein Abschnitt nennt die Personen; gelesen aus Blueprint v4 Abschnitt 1, 8 und 15 und v0.2 Leitprinzip 9:
- wer die Show baut und live ändert, am Text oder im Graph;
- wer auf der Bühne malt, mit Stift und eigenem Display (Julia);
- wer die Show fährt, am Pult mit Cues, Bindings und Panic;
- das LLM als Mitarbeiter, über dieselben IDs, Typen und Bilder wie die Menschen.

**Ziele.**
1. Projection Painting läuft live auf einem Rechner, mit mehreren Ausgängen an einer GPU.
2. Die letzte gute Revision läuft weiter: kein schwarzes Bild, keine Exception auf der Leinwand.
3. Struktur ändert sich live, und der Zustand bleibt (Hot-Swap).
4. Nichts wird geraten: Ein Fehler ist lokal und trägt Ursache und Vorschlag.
5. Live und Bake sehen gleich aus.
6. Ein LLM arbeitet über dieselben Wege wie ein Mensch: Delta, `check`, Bild.
7. Messbar für die Spezifikation: wie viele Programme der Szenarien das Modell bestimmt, zuerst SZ-16 (J1 bis J3).

**Nicht-Ziele, für das MVP.** Timeline-Editor; 3D-Maus; Strömungs-Operatoren; Cluster mit Log-Replikation, Failover und SoftSync; verteilte Actors; `defstream` jenseits einer Kamera; Forks; Previz der Venue; CMS und Kunden-UI; Showbook; WASM-Editor und WASM-Plugins; Bevy als Fundament; Hardware-Framelock. Grundsätzlich: Die Sprache misst und begrenzt keine Bildinhalte (v0.2 Leitprinzip 7). Klang steht in keiner Liste des MVP; ob er dazugehört, sagt der Blueprint nicht.

**Zuschnitt des MVP.** Wie Blueprint v4 Abschnitt 15 „Im MVP“: Sprache mit Parser, Printer, IDs, Typcheck, Codegen, Hot-Swap mit Zustand; Journal mit Replay und Snapshots; Graph-Editor mit Inspector; Stiftschicht für Huion mit `one-euro`, `fit-curve` und Pen-Overlay; Presets mit Morph, eine Cue-Liste, Bindings, Arbitration, Ausgangsstufe mit Panic; mehrere Fenster an einer GPU mit Warp und Blend; MCP. Dazu ein Satz für die Spezifikation: Für das MVP braucht Fuga, was die Szenarien des MVP schreiben, zuerst SZ-16, dazu Hot-Swap mit Zustand und Fehler; alles andere kommt danach. Dass Hot-Swap und Fehler in Abschnitt 2.3 hinten stehen, widerspricht dem nicht: Sie sind entschieden und müssen vor allem übertragen werden; sie können neben den Paketen des Maßstabs laufen.

**Szenarien.**

| Seite | Titel | MVP oder später | Grund |
| --- | --- | --- | --- |
| SZ-16 (neu) | Malen mit dem Tablett | MVP | der erste Bau |
| SZ-01 | Cues und Takt | MVP | Cue-Liste, Bindings |
| SZ-02 | Klang treibt Bild | später | Klang steht nicht im MVP |
| SZ-03 | Partikel | später | Projection Painting braucht es nicht |
| SZ-04 | Rückkopplung | später | ebenso |
| SZ-05 | Ausfall, Springen und Neustart | teils | Neustart und Springen über Journal und Snapshots im MVP; Ausfall eines Rechners mit dem Cluster |
| SZ-06 | Live ändern | MVP | Hot-Swap mit Zustand |
| SZ-07 | Ein Abend | teils | Pult, Cues, Panic im MVP; die Klang-Island später |
| SZ-08 | Projection Mapping | MVP | Warp und Blend auf einem Rechner |
| SZ-09 | Generative GPU-Simulation | später | Strömungs-Operatoren nach dem MVP |
| SZ-10 | Bibliothek für mehrere Shows | später | Module braucht schon 01-julia; Bibliotheken über Shows hinweg kommen danach |
| SZ-11 | Timeline mit Spuren | später | Timeline-Editor nach dem MVP |
| SZ-12 | Garten aus reinen Funktionen | später | |
| SZ-13 bis SZ-15 | Touch-App, Game, Editor (Vorschläge) | später | der Graph-Editor des MVP ist Werkzeug, nicht Sprache |

Die Spalte „MVP oder später“ ist meine Lesart des Blueprint; wo „teils“ steht, entscheidest du.

## 5 Reparaturen (Punkt 5)

| Nr. der Durchsicht | Stelle | stimmt | was es braucht |
| --- | --- | --- | --- |
| 1 | PREV-01 („`prev` ist die einzige Zustandsform“) gegen GPU-54 („`readback` ist Zustand“), PURE-01 | ja, beide entschieden | ein neuer Satz für PREV-01 oder GPU-54: neue Entscheidung |
| 2 | CYCLE-01 nennt nur `prev`, LET-03 seit ADR-0058 `prev` und `readback`; DEFOP-05 (`proposed`) ebenso nur `prev` | ja | CYCLE-01 entschieden: neue Entscheidung; DEFOP-05 mit dem Merge |
| 3 | LET-04 nennt nur `prev`; die Meldung zu `E-NAME-03` sagt fest „(prev …)“, auch bei `readback` (Code in LET-04) | ja | Wortlaut: neue Entscheidung; Meldung: Modellcode |
| 4 | zwölf Paare entschieden, drei `proposed`, alter und neuer Satz nebeneinander; EACH-20 gegen EACH-24 widerspricht sich | ja | den alten Satz je Paar auf `dropped`; das gibt nur Johannes, also mit dem Merge |
| 6 | etwa 50 Wortlaute ohne ganzen Satz, 34 entschieden (GPU-26 bis GPU-41 und andere) | ja | ein ganzer Satz je Regel; das Zitat ist versiegelt, also neue Entscheidung |
| 7 | COLL-33 spricht vom Python-Modell | ja | `dropped`, der Inhalt in die Prosa |
| 12 | Kopfzeile „69 open questions“ | ja: `spec.py` zählt jede Frage als offen, auch die beantworteten | Werkzeug, Klasse B |
| 13 | `docs/index.md` „Stand vom 09.12.“ | ja | Text |
| 14 | Werte in SZ-01 bis SZ-07 | ja | nicht hier: Der Treiber der Szenarien (1.4) und ihr geplanter Durchlauf nach den Bauten rechnen sie ohnehin neu; jetzt von Hand wäre es doppelt |

Damit ist der größere Teil keine Reparatur, sondern eine kleine Entscheidung: Der Wortlaut entschiedener Regeln ändert sich nur durch eine neue Entscheidung (AGENTS.md Regel 4), und ein Erratum gilt nur für Tippfehler und falsche Verweise (ADR-0044).

**Vorschlag:** ein Issue, wie du es willst, als kleines Paket (ADR-0043): ein Dokument, eine Entscheidung, die Kopfzeile und `index.md` im selben Pull Request. Klasse C.

**Karten.** Nach ADR-0047, wie es gilt, bekommt jeder Punkt eine Karte, an dem die Empfehlung entschiedenen Text ändert (Satz 1, auch AGENTS.md Regel 14). Das wären rund sechs: PREV-01 mit GPU-54, CYCLE-01, LET-04, die alten Sätze der Paare, COLL-33, die Bruchstücke. Nach dem Entwurf in Abschnitt 6 bekäme keiner eine, weil man keinen beim Schreiben oder auf der Bühne spürt. Deshalb kommt das Paket nach der Entscheidung zu Punkt 6.

Nicht in deiner Liste und nur zur Kenntnis: Nr. 10 der Durchsicht ist mit PR 191 erledigt (`(if true 1 0.5)` gibt 1.0). Nr. 15, die fehlende Lizenzdatei, ist deine Sache; AGENTS.md Regel 27 verlangt eine Liste erlaubter Lizenzen vor der ersten fremden Crate. Nr. 8, die Prüfung von ZS-10, trifft den Satz nicht; das wäre ein eigenes Issue.

**Entwurf des Issues** (wird erst nach deinem Ja angelegt):

```
Title: package: repairs from the outside review of 15.12. (Reparaturen)

### Which part
The findings 1 to 4, 6, 7, 12 and 13 of section 5 of the outside review of 2026-12-15
(docs/brainstorming/plan-durchsicht-2026-12-15.md, section 5): PREV-01 against GPU-54 and
PURE-01; CYCLE-01, LET-04 and DEFOP-05 naming only prev where LET-03 names prev and readback,
and the message of E-NAME-03; the twelve decided and three proposed pairs of an old and a new
sentence (EACH-01/06, 07/10, 20/21, 25/26, 30/31; COLL-02/03, 16/17, 23/24, 31/32, 36/37,
48/49, 55/56; PURE-03/54, 05/36, 15/55) and EACH-20 against EACH-24; the wordings that are no
whole sentence (GPU-26, 27, 29 to 38, 40, 41, DEFOP-03, ENTER-07, PURE-34, EACH-19, PORT-28,
GPU-52 and the rest of the review's list); COLL-33; the head line of spec.py that counts every
question as open; the section "Stand" of docs/index.md.
Not here: the values of SZ-01 to SZ-07 (the scenario driver and run), ZS-10, the licence.

### Done when
The package document lists each point with its new sentence or its status and says which
points get a card under the card rule in force when it is written (ADR-0047, or the decision
on point 6 of the plan); one decision with the next free ADR id names each point (ADR-0047
sentence 4); the rules, the message of E-NAME-03 and the head line are changed; check,
mutation and selftest end in Result: ok.

Depends on: #189 (PR 191), the decision on point 6 of the plan
Weight: heavy
```

## 6 Karten (Punkt 6)

Das ist der wichtigste der sieben Punkte, und ich halte ihn für richtig: Er macht die Karten weniger, statt sie nur unsichtbar zu machen, und er bindet jede Karte an ein Programm, an dem du die Antwort siehst. Fünf Dinge dazu:

1. **Er braucht eine neue Entscheidung.** ADR-0047 ist versiegelt; Satz 1 gibt Wurzeln und Konflikten je eine Karte, Satz 2 jedem Zweifel. Punkt 6 ändert das, und was entschieden ist, ändert sich nur durch eine neue Entscheidung (AGENTS.md Regel 4). Ich lege die Sätze als Vorschlag vor; dein Merge entscheidet. Mit ihnen ändern sich AGENTS.md Regel 14 und die Skills `run-package` und `review-change`, die ADR-0047 wiedergeben. Die nächste freie Nummer ist heute ADR-0079.
2. **Der Prüfstein muss schärfer sein als „ein Programm zeigt einen Unterschied“.** Fast jede Wahl ändert irgendeinen Wert: Welche Bits `sin` gibt (NR-77), ändert die Werte von 01-julia im letzten Bit, und ein Agent kann zu fast jeder Frage ein Programm schreiben, das die Antworten trennt. Spüren heißt deshalb: Ein Mensch bemerkt den Unterschied ohne Messung, als Fehler, wo er keinen erwartet, oder als anderes Bild, anderen Klang oder anderen Ablauf. Und das Programm ist von der Bühne her geschrieben, nicht für die Karte.
3. **Ohne ein solches Programm keine Karte,** außer du verlangst sie. P1 ist so ein Fall: Kein Programm des Korpus schreibt `(prev x 0)`; du hast die Karte ausdrücklich verlangt, also bekommt sie eine.
4. **Auch Konflikte mit entschiedenem Text gehen dann ohne Karte,** auch wo eine Empfehlung eine Antwort ändert, die du selbst auf einer Karte gegeben hast. ADR-0047 Satz 4 bleibt: Die Entscheidung des Pakets und „For Johannes“ nennen jeden solchen Punkt einzeln, und dein Merge entscheidet ihn. Willst du, dass das Ändern einer deiner Kartenantworten immer eine Karte bekommt, wäre das ein Satz mehr; ich würde ihn nicht empfehlen, weil die Reparaturen dann wieder Karten bräuchten.
5. **Die Durchsicht bleibt damit zur Hälfte offen.** Ihr Befund 4.1 war, dass `decided` eine Festigkeit behauptet, die es nicht gibt. Punkt 6 macht die Entscheidungen weniger; dass eine Regel ohne Karte entschieden ist, sieht man ihr aber weiter nicht an. Abschnitt 8 schlägt dafür etwas Billiges vor.

**Entwurf der Sätze:**

> 1. Eine eigene Karte bekommt ein Punkt eines Pakets nur, wenn man seine Antwort beim Schreiben oder auf der Bühne spürt: wenn ein Programm eines Szenarios oder des Korpus unter den Antworten einen Fehler bekommt oder nicht, oder anders aussieht, klingt oder abläuft.
> 2. Ein Unterschied, den nur eine Messung zeigt, etwa im letzten Bit einer Zahl, zählt dafür nicht.
> 3. Das Programm ist von der Bühne her geschrieben, nicht für die Karte; die Karte zeigt es und was jede Antwort daraus macht.
> 4. Jeder andere Punkt, auch eine Wurzel, ein Zweifel oder ein Konflikt mit entschiedenem Text, bekommt keine Karte; das Dokument des Pakets nennt ihn mit der empfohlenen Antwort und ihrem Grund, Wurzeln und Konflikte in einem eigenen Abschnitt.
> 5. Verlangt Johannes für einen Punkt eine Karte, bekommt er eine.
> 6. Diese Sätze ersetzen ADR-0047 Satz 1 und 2; Satz 3 und 4 gelten weiter.

## 7 Prüfung (Punkt 7)

**Was heute geschieht.** `mutation.py` macht jede Änderung einzeln, lädt dafür das ganze Modell neu und rechnet alle Beispiele. An `main` bei 9492a70 sind das 3 249 Änderungen; je Änderung lädt das Modell in 0,31 s und rechnet seine 2 479 Beispiele in 3,78 s (hier gemessen, vier Kerne). Bei GitHub läuft das seit PR 223 in vier Teilen, zusammen 41 Minuten.

**Die Lücke in „nur die geänderten Notizen“.** Eine Änderung in einer Notiz, die der Pull Request nicht anfasst, kann trotzdem neu überleben:
- wenn er Code ändert, den die Beispiele dieser Notiz mitbenutzen, etwa einen Helfer in `20-expressions`, der den Unterschied jetzt verschluckt;
- wenn er ein Beispiel ändert oder streicht, das als einziges diese Änderung bemerkt hat; Beispiele einer Notiz prüfen oft Code einer anderen;
- wenn er `model/spec.py` oder Code ändert, der beim Laden läuft (Registrierungen, Dekoratoren, Code außerhalb einer Funktion).

**Eine genaue Regel.** Ein Lauf mit Spur (wie `check` ihn schon für die Abdeckung macht, nur je Beispiel) sagt, welche Zeilen jedes Beispiel erreicht. Alle Beispiele laufen aber in einem Prozess, in fester Folge, und können Zustand hinterlassen: Der Zwischenspeicher `EVENTS` in `48-for-each` legt die Klasse einer Art von Events nur beim ersten Beispiel an, das nach ihr fragt; spätere benutzen sie, ohne die Zeile zu erreichen. Genau gilt deshalb: Eine Änderung an Zeile L kann nur das erste Beispiel bemerken, das L erreicht, und jedes, das danach läuft. Daraus folgen zwei Schritte:

1. **Je Änderung nur die Beispiele ab dem ersten, das ihre Zeile erreicht.** Das gibt dasselbe Ergebnis wie heute; Code, der beim Laden läuft, rechnet weiter alle. Wie viel es spart, hängt davon ab, wie spät in der Folge eine Zeile zuerst erreicht wird; das zeigt erst eine Messung. Mehr spart es, wenn das Modell zwischen Beispielen keinen Zustand behält; dann genügen die Beispiele, die die Zeile erreichen. Das müsste `check` prüfen, mit dem Fall `EVENTS` als Defekt im Selbsttest. Beides senkt den Aufwand, ohne die Abdeckung zu senken; die Durchsicht bemängelte, dass bisher jede Antwort auf die Dauer die Abdeckung senkte (4.5).
2. **Je Pull Request nur die Änderungen, die er berühren kann:** jede Zeile einer Notiz, deren Python sich geändert hat; jede Zeile, die ein Beispiel erreicht, das neu, geändert oder gestrichen ist oder geänderten Code erreicht, mit derselben Vorsicht für Zustand wie in Schritt 1 (Spur an `main` und am Zweig). Den vollen Lauf braucht ein Pull Request, der `model/` ändert oder Code, der beim Laden läuft.

**Die Nacht.** Ein geplanter Lauf auf `main` um 01:00 UTC (02:00 in Berlin) macht alle Änderungen. Überlebt eine, scheitert der Lauf und legt ein Issue an oder ergänzt das offene: „mutation: n survivors on main at <commit>“, mit der Liste, Art `bug`. Der Skill `check-model` sieht zu Beginn einer Sitzung danach.

**Was sich an den Regeln der Arbeit ändert.** AGENTS.md Regel 16 verlangt heute, dass `mutation.py` keinen Überlebenden meldet, wenn Modellcode sich geändert hat. Mit Schritt 2 heißt das: der Lauf des Pull Request. Das ist eine Änderung dessen, was geprüft wird, also ein Vorschlag wie eine Entscheidung (Regel 18, Bereich `tooling`), mit einem Defekt im Selbsttest.

**Empfehlung:** erst Schritt 1 (gleiches Ergebnis, schneller), dann Schritt 2 mit dem Lauf in der Nacht. Ob Schritt 2 danach noch nötig ist, zeigt die Messung nach Schritt 1.

**Entwurf des Issues** (wird erst nach deinem Ja angelegt):

```
Title: tool: mutation runs only the examples a change can reach, and per pull request only
the changes it can touch, with a full run every night

### Which check
1. mutation.py records, in one traced run, which lines of the notes each example reaches,
   and runs each change only against the examples from the first one that reaches its line
   on (examples share one process and may leave state, such as the cache EVENTS in
   48-for-each); a change in code that runs at load time runs every example. The result must
   equal today's. Measure whether the model can be held free of state between examples, so
   that only the examples reaching the line need to run.
2. On a pull request, mutation.py makes only the changes it can touch: every line of a
   note whose Python changed, and every line reached by an example that is new, changed or
   removed or that reaches changed code, with the same care for state (traces of main and
   of the branch). A change under model/ or to code that runs at load time makes the full run.
3. A scheduled workflow runs the full mutation on main every night at 01:00 UTC; with a
   survivor it fails and opens or updates one issue "mutation: n survivors on main at
   <commit>" (kind:bug). check-model looks for it at the start of a session.
AGENTS.md rule 16 then reads that the mutation run of the pull request reports no survivor.
A decision with the next free ADR id, area tooling (AGENTS.md rule 18).

### Done when
Step 1 gives the same survivors as today on main and on one branch with a known survivor,
and the time before and after is in the pull request; selftest.py has a defect for steps
1 and 2 (a change only a later example notices through left state, and a change only an
example in another note notices, must still be found); check, mutation and selftest end in
Result: ok.

Weight: heavy
```

## 8 Was in deinem Prompt fehlt

Die Durchsicht macht sieben Vorschläge. Deine sieben Punkte nehmen 1, 2, 4 und 7 auf. Es fehlen 3, 5 und 6. Lässt du sie mit Absicht weg?

**Vorschlag 3, ein Maßstab für den Status.** Auf `main` sind 228 Regeln `proposed`, nach PR 191 noch 189; die meisten tragen einen Satz einer versiegelten Entscheidung, die du schon getroffen hast. Sie warten nach Regel 10 darauf, dass du jede Notiz mit ihren Beispielen siehst; der Thread „Vorgeschlagene Regeln kapitelweise durchsehen“ ist pausiert. Meine Sicht: Wenn du Einzelheiten dem Agenten überlässt („Details entscheidest du“), passt dazu, diese Regeln kapitelweise mit einem Merge auf `decided` zu setzen, wie ein Paket es mit seinen Regeln tut, ohne Lesefassung. Die Regeln aus `kern.md` und dem alten Bestand blieben `proposed`, bis ein Paket oder der Maßstab sie berührt. Damit man sieht, wie eine Regel entschieden ist, genügt in jeder Entscheidung die Liste „auf einer Karte“ und „mit dem Merge“; ein neues Feld an jeder Notiz wäre teurer, als es bringt. Das änderte Regel 10 und braucht eine Entscheidung.

**Vorschlag 5, die Spikes S1 bis S3** (Latenz des Stifts, Hot-Swap auf Vulkan, Ausgänge). Sie prüfen, woran das Vorhaben hängt, und brauchen keine Spezifikation. Zwei Hürden: wgpu ist eine fremde Crate, also vorher die Liste erlaubter Lizenzen (Regel 27); und S1 braucht deinen Rechner mit dem Huion unter Windows, das läuft nicht in der Cloud. Meine Sicht: lohnend, aber neben der Spezifikation, auf deinem Rechner, wenn du Zeit dafür hast. Wo der Code liegt, muss die Karte der Ordner in AGENTS.md sagen; ein Ordner `spikes/` gehört heute nirgends hin.

**Vorschlag 6, ADR-0054 Satz 4.** Die Engine schweigt, wo das Modell nicht bestimmt ist. Meine Sicht: jetzt nicht anfassen. Mit dem Maßstab wächst das Modell dort, wo die Engine es zuerst braucht, und die Spikes fallen nicht unter ADR-0054, weil sie nicht die Engine unter `engine/` sind. Neu ansehen, wenn das erste Issue der Art `engine` an Satz 4 hängen bleibt.

## 9 Kosten, grob

Geschätzt, nicht gemessen. Grundlage: Vom Wochenbudget, das am Sonntag um 17:00 neu beginnt, waren am Dienstag um 13:10 UTC 44 % verbraucht, tagsüber mit sechs bis acht Threads etwa 1,4 Prozentpunkte je Stunde. Ein Paket mit Dokument, Karten und Bau hat bisher ein bis zwei Tage eines Threads gebraucht, dazu bei GitHub je Lauf etwa 45 Minuten `check` und 41 Minuten Mutation.

| Schritt | Threads | deine Zeit | grob vom Wochenbudget |
| --- | --- | --- | --- |
| Entscheidung zu Punkt 6 | 1, ein halber Tag | Merge | 2 bis 3 % |
| SZ-16 und Treiber der Szenarien (J0) | 1, ein Tag | eine Entscheidung, zwei Merges | 4 bis 6 % |
| Paket Reparaturen | 1, ein Tag | Merge | 4 bis 6 % |
| Werkzeug Mutation, Schritt 1 und 2 | 1, ein Tag | eine Entscheidung, Merge | 4 bis 6 % |
| Bau Module, Übergänge, Restfragen, Speichern | je 1, je ein bis zwei Tage | je ein Merge | je 5 bis 10 % |
| Bibliothek Teil 1 | 1, zwei Tage | wenige Karten, Merge | 8 bis 12 % |
| Quellen und Drehbuch | 1, zwei bis drei Tage | Karten, Merge | 10 bis 15 % |
| Bibliothek Teil 2, Zeichnen | je 1, je zwei bis drei Tage | Karten, Merge | je 10 bis 15 % |
| Geräte, Show-Engine | je 1, je drei Tage | die meisten Karten | je 12 bis 18 % |

So gerechnet ist J1 in ein bis zwei Wochen erreichbar, J3 in vier bis sechs. Wenn das Budget knapp wird, würde ich zuerst die Bauten von Übergängen und Restfragen schieben, weil sie den Maßstab nicht bewegen.

## 10 Was ich von dir brauche

Antworten in Worten genügen, je Punkt ein Wort. Die Karte zu P1 kommt von selbst, sobald PR 191 auf `main` ist.

1. Maßstab in Stufen J0 bis J3, J1 als nächstes Ziel?
2. Die neuen Programme auf den Seiten der Szenarien, mit einem Treiber; SZ-16 zuerst (1.4)?
3. Die Reihenfolge aus 2.3, mit dem neuen Paket „Quellen und Drehbuch“?
4. Punkt 6 mit den Sätzen aus Abschnitt 6 als Entscheidung vorlegen; dein Merge entscheidet?
5. Das Paket der Reparaturen danach (Abschnitt 5)?
6. Das Issue zur Mutation (Abschnitt 7), erst Schritt 1?
7. Den PRD-Entwurf aus Abschnitt 4 übernehmen, ganz, mit Änderungen oder gar nicht?
8. Die Vorschläge 3, 5 und 6 der Durchsicht: weglassen, oder 3 als Entscheidung vorbereiten?

## 11 Deine Antworten

Nachtrag vom 15.12.2026, 15:20 UTC. Johannes hat die Fragen aus Abschnitt 10 auf Karten im Thread beantwortet, nachdem er um 15:08 UTC geschrieben hatte: „Dann lass die offen Fragen entscheiden“.

| Frage | Antwort auf der Karte | Zeit (UTC) | Issue |
| --- | --- | --- | --- |
| 4: Punkt 6 als Entscheidung | „A: Ja, wie im Entwurf“ | 15:09:29 | #227 (ADR-0079) |
| 1: Maßstab in Stufen | „A: Ja, Stufen J0 bis J3“ | 15:09:50 | #229 |
| 2: Wo die neuen Programme liegen | „B: In einem neuen Korpus-Ordner“ (nicht die Empfehlung) | 15:11:03 | #229 |
| 3: Reihenfolge aus 2.3 | „A: Ja, wie in 2.3“ | 15:11:48 | |
| 5: Paket der Reparaturen | „B: Ja, gleich, mit Karten“ (nicht die Empfehlung): gleich nach PR 191, unter ADR-0047, wie es gilt | 15:12:43 | #228 (ADR-0080) |
| 6: Mutation | „A: Erst Schritt 1“ | 15:13:17 | #230 |
| 7: PRD-Entwurf | „A: Ja, als eigener PR“ | 15:13:43 | #231 |
| 8: Vorschläge 3, 5, 6 der Durchsicht | „B: 3 und die Spikes (5)“ (nicht die Empfehlung) | 15:15:00 | #232 (ADR-0082), #233 (ADR-0083) |

Mit Frage 2 gilt für 1.4: Die neuen Programme liegen als Dateien in einem neuen Ordner unter `korpus/`, getrennt von ihren Seiten; der Treiber des Korpus prüft sie mit. Ein Treiber der Szenarien entfällt. Die Karte zu P1 (Abschnitt 3.1) kommt, sobald PR 191 auf `main` ist.
