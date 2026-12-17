# Der alte Korpus nach heutigem Regelsatz

Arbeitspapier zu [Issue #229](https://github.com/fugator/fugator/issues/229). Johannes am 16.12.2026 um 23:19 UTC im Projekt-Thread „Korpus nach heutigem Regelsatz neu schreiben“: „Wir hatten doch mal überlegt den Korpus daraufhin zu überprüfen was schon baubar ist, und das dann neu nach dem aktuellen Regelsatz zu bauen und dadurch abzuschätzen wie weit wir schon sind und was wir noch brauchen“. Das Papier zählt, was das Modell heute zu jeder Datei des alten Korpus und zu den Programmen der Szenarien sagt, und schätzt daraus, was noch fehlt. Es entscheidet nichts (AGENTS.md Regel 7) und wird nicht nachgezogen; wer später neu zählt, schreibt ein neues.

Gerechnet am 16.12.2026 auf `main` bei d130351 (mit Module und Übergängen), mit dem Treiber des Korpus (`model/drivers/korpus.py`: jede Datei als Wurzelmodul samt den Modulen, die sie über `use` erreicht). Dazu die Zweige von Restfragen (PR 206 bei 5b0a095) und Speichern und Laden (PR 211 bei 1abf35b).

## Kurz

1. Bestimmt ist heute keine der 56 Dateien des alten Korpus (41 Programme und 15 Dateien des Projekts; die Fehlerfälle unter `fehler/` zählen hier nicht) und keines der 13 Programme der Szenarien SZ-01 bis SZ-12 (SZ-10 hat zwei).
2. 29 Dateien haben heute keinen Fehler. 12 werden mit kleinen Änderungen fehlerfrei; sie liegen jetzt in `korpus/neu/`. 13 brauchen einen Umbau, weil sie ganze Shows als Module benutzen ([[MOD-25]]). 2 warten auf eine Entscheidung (20b, 23).
3. Jede Datei hält zuerst an Bibliothek 1 an: alle beginnen mit `(use core …)`, und fast alle rufen `seconds`, `rgb`, `max` oder ähnliches. Dahinter kommen Quellen und Controls (48 von 56), Geräte und Ausgänge (46), Zeichnen (40) und Bibliothek 2 (33).
4. Die Formen der Sprache tragen: Was die Programme an `defisland`, Ports, `prev`, `fold`, `match`, Records, `fn`, `defop`, Modulen und Übergängen schreiben, nimmt der Prüfer heute an, soweit er es liest (Abschnitt 1), bis auf die Stellen unter Punkt 2. Es fehlt die Welt drumherum.
5. Restfragen ändert am Korpus nichts. Speichern und Laden nimmt in 35-speichern den Halt an `Stored` weg und in SZ-05, SZ-07 und SZ-11 die Halte an `:resume`, `Stored` und `Save`.
6. Das erste bestimmte Programm kommt frühestens mit Bibliothek 1 und Quellen und Drehbuch; mit Bibliothek 2, Zeichnen, Geräten und der Show-Engine dazu würden höchstens 14 der 56 frei (Abschnitt 4).

## 1 Wie gezählt wurde

Der Treiber gibt jeder Datei ein Urteil: ein Fehler, bestimmt (das Modell rechnet vier Ticks ohne Eingaben), oder nicht bestimmt mit der Stelle, an der es anhält. Der Prüfer nennt alle Stellen, an denen er nicht weiter liest, mit einem Kasten oder einer offenen Frage. Diese Stellen habe ich nach dem Paket geordnet, das sie bringen müsste, wie Abschnitt 2.2 von `plan-durchsicht-2026-12-15.md` die Pakete schneidet. Die Zuordnung ist meine Lesart, keine Entscheidung.

| Bereich | was dazu zählt |
| --- | --- |
| Bibliothek 1 | die Module der Bibliothek (`use core`, `input`, `stage`, `show`, Kasten `library-modules`), Grundoperatoren wie `>`, `and`, `max`, `clamp`, `mix`, `merge`, `remove-where`, Operatoren mit mehr als zwei Argumenten, die Typen `Vec2`, `Vec3`, `Color`, `StrokeId`, `ShowTime`, `Curve`, Zeit (`now`, `seconds`, `tick-dt`, Kasten `time-values`) |
| Quellen | die Eingänge der Islands (Kasten `sources`), die Angaben der Deklaration `Control`, `Trigger`, `fired?`, Stift-Events wie `PenEvent` und `Committed` |
| Bibliothek 2 | `sin`, `exp`, `pow`, `smoothstep`, Rauschen, Zufall, Farbe (`gradient-map`, `luma`, `shift-hue`), Felder (`curl-noise`, `laplace`) |
| Zeichnen | `fill`, `over`, `draw-*`, `paper-grain`, `blur`, `texture`, die Typen `Texture` und `Volume`, 3D (`orbit-camera`, `render`) |
| Geräte | `Venue`, `Pen`, `Camera`, `AudioIn`, `Media`, `Stream`, `Tracker`, `OscIn`, `DmxOut`, `Group` und die anderen Geräte, `output` (Kasten `outputs`) |
| Show-Engine | `Cues`, `Presets`, `Bindings`, `Go`, `Panic`, `Timeline`, `Schedule`, `StateMachine`, `Clock`, `Modulator`, `Panel` |
| Fehler | `try`, `or-else`, `is-nan`, `parse-json`, die Fälle `Ok` und `Err` |
| Speichern | `Stored`, `Save`, `:resume` (PR 211) |
| Audio | `rms`, `fft`, `onset-detect`, `band-energies`, `level`, Abspielen |
| Cluster | `Cluster`, `:runs-on`, `:placement` |
| Tests | `Test` |
| offene Fragen | Fragen ohne Antwort (NR-41, NR-54, NR-89, NR-96) und Formen ohne Regel: `defprocess`, `defsignal`, `defnative`, `defop-`, Interfaces der Bibliothek, Zerlegen im Binder, die Kästen `smallness` und `raster-signatures` |
| Szenenteile | Namen, die das Programm ruft, aber nirgends definiert, etwa `partikel-szene` in 07 oder `intro-bild` in SZ-01 |

Zwei Grenzen hat die Zählung. Unter einem Kopf, den der Prüfer nicht kennt, liest er nicht weiter; was dort steht, zählt hier nicht, und die Liste je Datei ist eine untere Grenze dessen, was fehlt. Und bestimmt heißt hier, was der Treiber rechnet: vier Ticks ohne Eingaben. Für den Maßstab braucht es ein Drehbuch der Eingaben (Plan 1.3, Stufe J1).

## 2 Je Datei

„Halte“ ist die Zahl der Stellen, an denen der Prüfer nicht weiter liest; „braucht“ sind ihre Bereiche nach Abschnitt 1.

| Datei | Fehler heute | Art | Halte | braucht |
| --- | --- | --- | ---: | --- |
| `01-julia` | E-TYP-07 Z. 44, E-PORT-02 Z. 52 | kleine Änderung, neu als `neu/SZ-16-malen-mit-dem-tablett.fuga` | 34 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine |
| `02-partikel` | keiner | ohne Fehler | 16 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte |
| `03-foyer` | keiner | ohne Fehler | 18 | Bibliothek 1, Quellen, Geräte, Show-Engine, offene Fragen |
| `04-audio` | E-PORT-02 Z. 25 | kleine Änderung, neu als `neu/04-audio.fuga` | 13 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Audio |
| `05-raymarch` | keiner | ohne Fehler | 23 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte |
| `06-reaktion` | keiner | ohne Fehler | 16 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte |
| `07-szenen` | E-MODUL-03 Z. 6 | Umbau (Module) | 34 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Show-Engine, Szenenteile |
| `08-smooth` | keiner | ohne Fehler | 7 | Bibliothek 1, Bibliothek 2, Tests, offene Fragen |
| `09-licht` | keiner | ohne Fehler | 14 | Bibliothek 1, Bibliothek 2, Zeichnen, Geräte, Show-Engine |
| `10-video` | E-MODUL-03 Z. 6 | Umbau (Module) | 23 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine |
| `11-zwei-rechner` | E-MODUL-03 Z. 6 | Umbau (Module) | 18 | Bibliothek 1, Quellen, Geräte, Cluster, Szenenteile |
| `12-kunde` | keiner | ohne Fehler | 28 | Bibliothek 1, Quellen, Geräte, Show-Engine, offene Fragen |
| `13-geraet` | keiner | ohne Fehler | 7 | Bibliothek 1, Zeichnen, Geräte, Show-Engine |
| `14-kamera` | keiner | ohne Fehler | 11 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte |
| `15-strich-leben` | E-TYP-07 Z. 63, E-PORT-02 Z. 101 | kleine Änderung, neu als `neu/15-strich-leben.fuga` | 42 | Bibliothek 1, Quellen, Zeichnen, Geräte, offene Fragen |
| `16-abend` | E-PORT-02 Z. 105 | kleine Änderung, neu als `neu/16-abend.fuga` | 26 | Bibliothek 1, Quellen, Zeichnen, Geräte, Szenenteile |
| `17-rauch` | E-TYP-03 Z. 54 | kleine Änderung, neu als `neu/17-rauch.fuga` | 50 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| `18-klang` | E-TYP-07 Z. 63, E-TYP-09 Z. 72 | kleine Änderung, neu als `neu/18-klang.fuga` | 21 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Audio |
| `19-fehler` | keiner | ohne Fehler | 23 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Show-Engine, Fehler |
| `20a-hotswap-vorher` | keiner | ohne Fehler | 13 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Audio |
| `20b-hotswap-nachher` | E-FORM-03 Z. 10 | wartet: `:default` für die Migration beim Swap (ND) | 15 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Audio |
| `21-ablauf` | E-MODUL-03 Z. 7 | Umbau (Module) | 31 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Show-Engine, Audio, offene Fragen |
| `22-pga` | keiner | ohne Fehler | 11 | Bibliothek 1, Quellen, Zeichnen, Geräte, offene Fragen, Szenenteile |
| `23-auswege` | E-FORM-03 Z. 14, E-FORM-03 Z. 25 | wartet: `:wgsl` und `:wgsl-pass` gehören zu `defnative` (NJ) | 10 | Bibliothek 1, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| `24-delegates` | E-TYP-03 Z. 22 | kleine Änderung, neu als `neu/24-delegates.fuga` | 16 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| `25-szene3d` | keiner | ohne Fehler | 18 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Szenenteile |
| `26-schwarm` | E-AUFRUF-01 Z. 36, E-AUFRUF-01 Z. 37 | kleine Änderung, neu als `neu/26-schwarm.fuga` | 28 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| `27-bloom` | keiner | ohne Fehler | 16 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte |
| `28-ledraum` | E-MODUL-03 Z. 8 | Umbau (Module) | 24 | Bibliothek 1, Quellen, Zeichnen, Geräte, Fehler, Szenenteile |
| `29-springen` | keiner | ohne Fehler | 15 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Show-Engine |
| `30-playbacks` | E-MODUL-03 Z. 8 | Umbau (Module) | 24 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Show-Engine |
| `31-daten` | E-AUFRUF-02 Z. 22 | kleine Änderung, neu als `neu/31-daten.fuga` | 29 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| `32-scopes` | keiner | ohne Fehler | 20 | Bibliothek 1, Bibliothek 2, Zeichnen, Geräte, Show-Engine, offene Fragen |
| `33-schritte` | E-TYP-09 Z. 17, E-PORT-02 Z. 49 | kleine Änderung, neu als `neu/33-schritte.fuga` | 24 | Bibliothek 1, Quellen, Zeichnen, Geräte, offene Fragen |
| `34-protokolle` | keiner | ohne Fehler | 25 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine, Fehler |
| `35-speichern` | E-MODUL-03 Z. 9, E-PORT-02 Z. 16 | Umbau (Module) | 45 | Bibliothek 1, Quellen, Geräte, Show-Engine, Fehler, Speichern |
| `36-bedienung` | E-PORT-02 Z. 50, E-PORT-02 Z. 51 | kleine Änderung, neu als `neu/36-bedienung.fuga` | 29 | Bibliothek 1, Quellen, Zeichnen, Geräte, Szenenteile |
| `37-last` | E-MODUL-03 Z. 8 | Umbau (Module) | 31 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Show-Engine, Fehler, Szenenteile |
| `38-ausfall` | E-NAME-02 Z. 8, E-MODUL-03 Z. 8, E-NAME-02 Z. 28, E-PORT-02 Z. 38 | Umbau (Module) | 42 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine, Cluster |
| `39-kalibrierung` | keiner | ohne Fehler | 15 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine, offene Fragen |
| `40-modell` | keiner | ohne Fehler | 14 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte |
| `projekt/ablauf` | keiner | ohne Fehler | 42 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Show-Engine, Audio |
| `projekt/controls` | keiner | ohne Fehler | 8 | Bibliothek 1, Quellen |
| `projekt/klang` | keiner | ohne Fehler | 7 | Bibliothek 1, Quellen, Bibliothek 2, Audio |
| `projekt/lib/fx` | keiner | ohne Fehler | 5 | Bibliothek 1, Zeichnen, offene Fragen |
| `projekt/lib/pinsel` | keiner | ohne Fehler | 27 | Bibliothek 1, Quellen, Zeichnen |
| `projekt/licht` | keiner | ohne Fehler | 15 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Show-Engine, Audio |
| `projekt/pult` | keiner | ohne Fehler | 47 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Show-Engine, Audio |
| `projekt/show` | E-MODUL-03 Z. 5 | Umbau (Module) | 79 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Show-Engine, Audio, Szenenteile |
| `projekt/szenen/finale` | E-MODUL-03 Z. 3, E-PORT-02 Z. 9 | Umbau (Module) | 35 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen |
| `projekt/szenen/malen` | keiner | ohne Fehler | 30 | Bibliothek 1, Quellen, Zeichnen |
| `projekt/szenen/sturm` | E-MODUL-03 Z. 3 | Umbau (Module) | 48 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Audio, Szenenteile |
| `projekt/tests/szenen` | E-MODUL-03 Z. 3 | Umbau (Module) | 55 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Audio, Tests, Szenenteile |
| `projekt/venue-studio` | keiner | ohne Fehler | 4 | Bibliothek 1, Geräte |
| `projekt/venue-tour` | keiner | ohne Fehler | 4 | Bibliothek 1, Geräte |
| `projekt/welt` | E-TYP-07 Z. 22 | kleine Änderung, neu als `neu/abend-welt.fuga` | 23 | Bibliothek 1, Quellen |

Die kleinen Änderungen, die heute nötig sind:

- `:init` an einem Wert-Port, den ein anderer liest ([[PORT-07]]): 01, 04, 15, 16, 33, 36.
- `(list x)` statt `x` an `append` ([[COLL-27]]): 01, 15, 18, `projekt/welt`.
- `(List Emitter)` am Parameter und `(bounded es 8)` am Aufruf statt `(List Emitter :max 8)` ([[TYPE-15]]): 17.
- Ein Feld als `Float`, das mit einer `Float`-Zeit verglichen wird ([[NUM-05]]): 18. Die Höhen mit `iterate-all` statt `(* 0.02 i)` mit einem `Int` aus `range`: 33.
- `(Fn [Voice] Float)` statt `(Op [Voice] Float)` ([[FN-30]]): 24.
- `(mean (for-each [o nb] o.pos) :else b.pos)` statt `(mean nb (fn [o] o.pos) :empty b.pos)` ([[DEFOP-34]]): 26.
- Payload von `Branch` nach Position ([[ENUM-05]]): 31.

Dazu bekommt jede Datei in `neu/` einen eigenen Modulnamen, denn der Treiber findet ein Modul unter allen Dateien des Korpus an seinem Namen, und zwei Module desselben Namens in einem Programm wären `E-NAME-02` ([[MOD-41]]).

Der Umbau der 13 betrifft Programme, die eine ganze Show als Modul benutzen: 07 und 11 benutzen 02-partikel, 37 benutzt 05-raymarch, 10, 21 und 30 benutzen 09-licht, 28 benutzt 25-szene3d, 35 und 38 benutzen 01-julia, und im Projekt benutzen `show`, `szenen/finale`, `szenen/sturm` und `tests/szenen` Module, die Ausdrücke auf oberster Ebene haben. Nach [[MOD-25]] darf nur das Wurzelmodul solche Ausdrücke haben. Neu geschrieben hieße das: Die benutzte Show wird ein Modul mit Definitionen und ein kleines Programm, das sie zeigt, so wie SZ-10 sein Effektmodul schreibt. Wie eine Show sich in Bibliothek und Programm teilt, hängt an den Modulen der Bibliothek; ich würde diese 13 mit oder nach Bibliothek 1 schreiben.

20b wartet auf den Rest des Hot-Swap (`:default` an einem Feld für die Migration, [[REC-06]]); ohne `:default` verliert das Programm seinen Zweck. 23 wartet auf `defnative` (NJ, [[DEFOP-21]]).

## 3 Was fehlt, nach Bereich

So viele der 56 Dateien brauchen einen Bereich, und die häufigsten Namen dahinter:

| Bereich | Dateien | häufigste Stellen |
| --- | ---: | --- |
| Bibliothek 1 | 56 | `use core`, `seconds`, `max`, `Vec2`, `rgb`, `now`, `Color`, `*` mit drei Argumenten, `merge`, `remove-where` |
| Quellen | 48 | die Angaben von `Control` (119 Stellen), die Eingänge der Islands, `PenEvent`, `Committed` |
| Geräte | 46 | `output` (45 Stellen), `Venue`, `Group`, `Tracker`, `Camera`, `Media`, `AudioIn`, `Stream` |
| Zeichnen | 40 | `fill`, `(Texture Color)`, `over`, `draw-strokes`, `paper-grain`, `hud`, `texture`, `tonemap` |
| Bibliothek 2 | 33 | `exp`, `curl-noise`, `gradient-map`, `sin`, `smoothstep`, `unit-circle`, `luma` |
| Show-Engine | 21 | `Cues`, `Presets`, `Clock`, `Modulator`, `Bindings`, `Timeline`, `Schedule`, `StateMachine` |
| offene Fragen | 15 | Interfaces der Bibliothek, `defprocess`, NR-89, der Kasten `smallness`, NR-96, `defsignal`, NR-41, `defnative` |
| Audio | 12 | `rms`, `onset-detect`, `stereo`, `band-energies`, `fft` |
| Szenenteile | 11 | `start-flocke`, `partikel-szene`, `raymarch-szene`, `intro-anim`, `malen-szene` |
| Fehler | 5 | `Err`, `Ok`, `or-else`, `is-nan`, `parse-json`, `try` |
| Cluster | 2 | `:replicate :visual`, `:placement`, `:runs-on` |
| Tests | 2 | `Test` |
| Speichern | 1 | `Stored` (mit PR 211: keine) |

## 4 Was frei würde

Entlang der Reihenfolge aus Plan 2.3: Welche Dateien ohne Fehler bräuchten nach dem jeweiligen Schritt keinen Bereich mehr, der fehlt. Weil hinter einem Halt weitere stecken können (Abschnitt 1), ist jede Zahl eine Obergrenze.

| nach | alter Korpus (von 56) | Szenarien (von 13 Programmen) |
| --- | ---: | ---: |
| Bibliothek 1 | 0 | 0 |
| und Quellen | 1 (`projekt/controls`) | 0 |
| und Bibliothek 2, Zeichnen | 3 (dazu `projekt/lib/pinsel`, `projekt/szenen/malen`) | 0 |
| und Geräte, Show-Engine | 14 (dazu 02, 05, 06, 09, 13, 14, 27, 29, 40, die beiden Venues) | 1 (SZ-10 Messestand) |
| und Fehler, Speichern | 16 (dazu 19, 34) | 1 |
| und Audio | 21 (dazu 20a und vier Dateien des Projekts) | 4 (dazu SZ-06, SZ-10 Konzerttour, SZ-12) |
| alles außer offenen Fragen und Szenenteilen | 21 | 4 |

Die 13 Umbauten und die zwölf neuen Fassungen stehen in der Spalte nicht; die neuen hätten dieselben Bereiche wie ihre alten Fassungen. Was die Zahlen sagen: Kein Paket allein macht ein Programm bestimmt. Die Schwelle ist Bibliothek 1, Quellen, Zeichnen und Geräte zusammen; erst dann kommen Programme ohne Show-Engine durch, und mit der Show-Engine die meisten übrigen.

## 5 Die Programme der Szenarien

Die Programme auf den Seiten SZ-01 bis SZ-12 sind seit dem 10. und 15.12. in heutigem Fuga geschrieben. Gerechnet ist jeweils der erste Block unter „Programm“; SZ-10 hat zwei Programme, die beide das Effektmodul benutzen.

| Szenario | Fehler heute | Halte | braucht |
| --- | --- | ---: | --- |
| [[SZ-01]] | keiner | 16 | Bibliothek 1, Quellen, Bibliothek 2, Geräte, Show-Engine, Szenenteile |
| [[SZ-02]] | keiner | 20 | Bibliothek 1, Quellen, Zeichnen, Geräte, Audio, offene Fragen |
| [[SZ-03]] | keiner | 25 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| [[SZ-04]] | keiner | 25 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen |
| [[SZ-05]] | keiner | 31 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Show-Engine, Speichern, offene Fragen, Szenenteile |
| [[SZ-06]] | keiner | 10 | Bibliothek 1, Quellen, Zeichnen, Geräte, Audio |
| [[SZ-07]] | keiner | 42 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine, Speichern, Audio, Szenenteile |
| [[SZ-08]] | keiner | 33 | Bibliothek 1, Quellen, Zeichnen, Geräte, offene Fragen, Szenenteile |
| [[SZ-09]] | keiner | 30 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, offene Fragen, Szenenteile |
| [[SZ-10]] Konzerttour | keiner | 10 | Bibliothek 1, Quellen, Zeichnen, Geräte, Audio |
| [[SZ-10]] Messestand | keiner | 5 | Bibliothek 1, Quellen, Zeichnen, Geräte |
| [[SZ-11]] | keiner | 60 | Bibliothek 1, Quellen, Zeichnen, Geräte, Show-Engine, Speichern, Audio, offene Fragen, Szenenteile |
| [[SZ-12]] | keiner | 35 | Bibliothek 1, Quellen, Bibliothek 2, Zeichnen, Geräte, Audio |

Keines hat einen Fehler. Am nächsten am Ziel ist der Messestand aus SZ-10 mit fünf Halten (`fract`, `seconds`, die Deklaration `Control`, `fill`, `output`). Mehrere Szenarien rufen Teile ihrer Szene nur beim Namen (`intro-bild`, `glut-akt`, `homographie`); bestimmt werden sie erst, wenn ihr Programm diese Teile schreibt.

## 6 Der neue Ordner

`korpus/neu/` hält die Programme, die nach heutigem Regelsatz geschrieben sind; der Treiber des Korpus liest ihn mit, ohne dass er geändert wird. Darin liegen jetzt SZ-16 (die heutige Fassung von 01-julia) und die elf anderen Dateien mit kleinen Änderungen aus Abschnitt 2. Alle zwölf haben am 16.12.2026 keinen Fehler; keine ist bestimmt. Die alten Dateien bleiben, wie sie sind, mit ihren erwarteten Befunden (ADR-0037).

Die elf sind alte Programme mit den Änderungen, die der heutige Regelsatz verlangt; sie tragen weiter ihre Zeile `;; Trifft:`, die sagt, welche Teile der Sprache sie prüfen sollten. Vom Ziel auf der Bühne her geschrieben sind sie nicht. Ich schlage vor, sie getrennt von den Programmen der Szenarien zu zählen: Fortschritt im Sinn von Plan Abschnitt 1.4 bleiben die Szenarien; die elf zeigen daneben, wie weit der alte Korpus kommt.

Was noch nicht darin liegt: die 29 Dateien ohne Fehler, die nichts brauchen, was heute anders zu schreiben wäre; die 13 Umbauten (Abschnitt 2); 20b und 23.

Nachtrag 17.12.2026: Johannes hat auf der Karte „Zwölf alte und die Szenarien“ gewählt. Die Programme von SZ-01 bis SZ-12 liegen jetzt auch im Ordner, in 18 Dateien, und ihre Seiten zeigen auf sie. SZ-10 hat drei Module, also drei Dateien. SZ-07 benutzt die Module von SZ-01, SZ-03, SZ-04 und SZ-06; die vier liegen deshalb in je zwei Dateien, einem Modul mit Deklarationen und Definitionen und einem Wurzelmodul, das es zeigt ([[MOD-25]]). Neu geschrieben sind dabei nur die drei Akte, die SZ-07 ruft und die keine Seite ausschrieb: `glut-akt`, `malen-akt` und `ringe-akt`; ihr Körper ist jeweils der Ausdruck, der auf der Seite auf oberster Ebene stand, ohne seine Wirkungen. Fassung B von SZ-06 bleibt auf ihrer Seite, weil sie im Ordner denselben Modulnamen hätte wie Fassung A. Alle 18 Dateien haben keinen Fehler, und keine ist bestimmt; kein Urteil über eine andere Datei des Korpus ändert sich. Seit dem Paket Restfragen (PR 206, [[ADR-0071]]) ist ein Timecode wie `00:04:30:00` in einem Ausdruck `E-BLATT-01` ([[READ-20]]); SZ-11 schreibt ihn dort deshalb als `(seconds 270.0)`, in seinen Deklarationen bleibt er.
