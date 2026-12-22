---
type: page
title: "PRD"
---
# Fugator: Anforderungen an das Produkt

Wozu es Fugator gibt, für wen, und woran es gemessen wird. Geschrieben aus Blueprint v4 (`brainstorming/blueprint-v4.md`), Abschnitt 1 "Zweck und Leitentscheidungen" und Abschnitt 15 "MVP, Spikes und Roadmap", dazu seinen Abschnitten 7, 8 und 14; aus Spezifikation v0.2 (`brainstorming/spec-v0.2.md`), "Zweck und Leitprinzipien" und "Betrieb, Rollen, Inhalte und Sicherheit"; aus `brainstorming/nd-abschluss.md` und `brainstorming/ne-abschluss.md`; und aus Johannes' Antworten auf Karten vom 15. und 16.12.2026. In Klammern steht, woher ein Satz kommt. Entscheidungen stehen unter `decisions/`, Regeln unter `spec/`.

## Zweck

Fugator ist eine Engine für GPU-Live-Coding, Shows und Installationen, die ein LLM genauso bedienen kann wie ein Mensch (Blueprint §1). Fuga ist ihre Sprache: Lisp-artig und LLM-nativ, mit Nebenläufigkeit, Verteilung, Bedienung und Inhalten als Teil der Sprache (v0.2). Der erste Bau trägt Projection Painting live auf einem Rechner (Blueprint §1).

## Für wen

Wer mit dem MVP arbeitet, gelesen aus Blueprint §8 und aus den Werkzeugen, die §15 nennt:

- wer malt: Julia, mit dem Stift auf dem großen Huion-Stiftdisplay, das ihren Strich sofort zeigt (§8; §15: Stiftschicht);
- wer die Show schreibt und live ändert, am Text oder im Graph (§15: Graph-Editor, Hot-Swap);
- wer die Show fährt, am Pult (§15: Cue-Liste, Bindings, Panic-Taste);
- das LLM als Mitarbeiter: Es sieht dieselben IDs, Typen, Herkunft und Bilder wie Menschen und schreibt nie direkt in die laufende Show (v0.2 Leitprinzip 9).

Spezifikation v0.2 nennt fünf Rollen von Personen: `:painter`, `:animator`, `:operator`, `:customer` und `:llm` ("Betrieb, Rollen, Inhalte und Sicherheit"). Welche Rolle welche der Personen oben ist, sagt sie nicht. `:customer` arbeitet mit CMS und Kunden-UI (ebenda, "Inhalte und Kunden"), und die kommen nach dem MVP.

## Ziele

1. Projection Painting läuft live auf einem Rechner, in einem Prozess, mit mehreren Ausgängen an einer GPU (§15).
2. Die bewährte Fassung läuft weiter: kein schwarzes Bild, keine Exception auf der Leinwand (§1, Leitentscheidung 4: "Die letzte gute Revision läuft weiter").
3. Struktur ändert sich live, und der Zustand bleibt (§15: "Hot-Swap mit Zustandserhalt").
4. Nichts wird geraten: Fehler sind lokal und tragen ID, Ursachenkette und Fixes als Delta (§1, Leitentscheidung 6).
5. Live und Bake sehen gleich aus: Optimierung verändert das Bild nicht (§1, Leitentscheidung 5).
6. Ein LLM bedient Fugator genauso wie ein Mensch (§1), im MVP über MCP mit Delta, `check` und Bild-Capture (§15).
7. Kommt der Cluster, ändern sich weder Sprache noch Patches: Ein Rechner ist der Sonderfall eines Clusters (§1, Leitentscheidung 10).

Die übrigen Leitentscheidungen von §1 und Leitprinzipien von v0.2 stehen dort; das PRD wiederholt sie nicht.

## Nicht-Ziele

Nach dem MVP (§15, "Nach dem MVP"):

> Timeline-Editor; 3D-Maus als 6DoF-Eingabe; Strömungs-Operatoren, wenn ein Show-Konzept sie braucht; Cluster mit Log-Replikation, Watermarks, Failover und SoftSync; verteilte Actors; `defstream` jenseits einer Kamera; Forks; Previz der Venue; CMS und Kunden-UI; Showbook; WASM-Editor; WASM-Plugins; Bevy-Adapter; Hardware-Framelock.

Der Probelauf auf der CPU rechnet in einem Fork und gehört doch zum MVP (Zuschnitt des MVP, unten).

Gar nicht:

- Bevy als Fundament: "Bevy ist ein optionaler Adapter, kein Fundament" (§1, Leitentscheidung 1).
- Pflichten im Betrieb: "Fallback, Redundanz, Panic und Sync sind Angebote, die eine Show einbaut oder weglässt" (§1, Leitentscheidung 9).
- Bildinhalte messen oder begrenzen: "Die Sprache misst und begrenzt keine Bildinhalte" (v0.2 Leitprinzip 7).

## Szenarien

Die Szenarien der Schlussprüfung (`brainstorming/abgleich.md` Abschnitt 0): `20a`/`20b`, A1 bis A6, ein Abend, Ausfall, Springen, Neustart. Je Szenario eine Seite unter `product/`. Ihre Programme kommen als Dateien in einen eigenen Ordner unter `brainstorming/korpus/`, und der Treiber des Korpus prüft sie mit (Johannes am 15.12.2026 auf einer Karte, `brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 11, Frage 2).

Geschrieben sind vierzehn, je eine Seite. Die letzte Spalte sagt, ob das MVP das Szenario trägt; was sie heißt, steht unter der Tabelle.

| Seite | Szenario | Thema aus der Liste oben | MVP oder später |
| --- | --- | --- | --- |
| [[SZ-01]] | Cues und Takt: eine Show-Minute mit Cues, Takt und einer Taste, die erst auf der nächsten Eins wirkt | | MVP: Cue-Liste, Bindings (§15) |
| [[SZ-02]] | Klang treibt Bild: der Ton in seiner eigenen Island, das Bild folgt der Hüllkurve | | später: erzeugt Klang im Sample-Takt (Klang, unten) |
| [[SZ-03]] | Partikel: Teilchen und Halos, die mit den Besuchern entstehen und vergehen | | später: braucht einen Tracker für Körper (Tracker, unten) |
| [[SZ-04]] | Rückkopplung: ein Bild, das sein voriges Bild weiterträgt | | MVP: eine Kamera (§8); DMX (§14, Phase 1) |
| [[SZ-05]] | Ausfall, Springen und Neustart | Ausfall, Springen, Neustart | MVP: Journal mit Replay und lokalen Snapshots (§15); `Timeline` ist Sprache; Timecode, OSC, Film (§14, Phase 1) |
| [[SZ-06]] | Live ändern: fünf Änderungen vor Publikum, jede ein Swap | Live ändern wie `20a`/`20b` | MVP: Hot-Swap mit Zustandserhalt (§15); das Mikrofon (Klang, unten) |
| [[SZ-07]] | Ein Abend: Pult, drei Akte, Pause, Notfall und Saallicht | ein Abend (Automat aus Korpus 16) | teils: Die Glut im Intro kommt aus dem Modul von SZ-03 und braucht dessen Tracker; Pult über OSC, Cues, Panic, Kamera und Musik aus einer Datei im MVP |
| [[SZ-08]] | Projection Mapping: zwei Beamer mit unsichtbarer Naht und ein Würfel, dessen Seiten ein dritter entzerrt trifft | | MVP: mehrere Fenster an einer GPU, Warp und Blend (§15); Film (§14, Phase 1) |
| [[SZ-09]] | Generative GPU-Simulation: Reaktion und Diffusion über viele Bilder, von Händen eingeimpft | | später: braucht einen Tracker für Körper (Tracker, unten) |
| [[SZ-10]] | Bibliothek für mehrere Shows: ein eigenes Modul mit Effekten, das zwei Shows benutzen | | teils: Wie ein Projekt das Modul findet (Schritt 8), sagt keine Stelle; die Schritte 1 bis 7 sind Sprache, dazu das Mikrofon |
| [[SZ-11]] | Timeline mit Spuren: Video, Ton, Keyframes und GPU-Funken, ein Automat lässt Abschnitte im Kreis laufen | Springen wie in Korpus 29 | MVP: `Timeline` ist Sprache, die Keyframe-Logik kommt in Phase 1 (§15), der Timeline-Editor nicht; der Ton aus einer Datei (Klang, unten); OSC, DMX, Film (§14, Phase 1) |
| [[SZ-12]] | Garten aus reinen Funktionen: Pflanzen aus Regeln und Pollen im Wind, Zustand an genau zwei Stellen, und wie weit dieselben Funktionen auf der GPU kommen | | MVP: reine Funktionen auf CPU und GPU sind Sprache; die Matte als Sensor (Tracker, unten); das Mikrofon (Klang, unten) |
| SZ-13 bis SZ-15 | Touch-App, Game, Editor: Vorschläge in `brainstorming/szenarien-08-15.md` | | noch nicht eingeordnet, weil ohne Seite |
| [[SZ-16]] | Malen mit dem Tablett: Julia malt auf dem Huion, die Wand und ihr Display zeigen die Striche; ihr Programm ist die heutige Fassung von 01-julia | | MVP: Stiftschicht, mehrere Ausgänge (§15); der erste Bau |
| [[SZ-17]] | Gemälde im Raum: Julia malt auf Ebenen im Raum, Johannes nimmt Bewegungen am Fader auf, und in der Show laufen nur die Kurven | | MVP: Stiftschicht, Cue-Liste, Bindings, mehrere Ausgänge und Snapshots (§15); Posen und Animationen sind Sprache; die Regler über MIDI (§14, Phase 1) |

Die Spalte "MVP oder später":

- MVP: Alles, was das Szenario braucht, nennt §15 unter "Im MVP", oder §15 und §14 (Spalte "Wann") legen es in eine der Phasen 0 bis 3, oder es ist ein Teil der Sprache, den "Nach dem MVP" nicht nennt.
- Später: Ohne etwas aus "Nach dem MVP" oder etwas, das keine dieser Stellen nennt, zeigt das Szenario nichts.
- Teils: Ein Teil des Ablaufs braucht so etwas, der Rest läuft mit dem MVP; die Zeile nennt den Teil.
- Klang: Im MVP hört Fugator das Mikrofon und spielt Dateien ab; Klang im Sample-Takt zu erzeugen kommt danach, wie `brainstorming/nd-abschluss.md` N24 Punkt 6 es vorschlägt. So hat Johannes es am 16.12.2026 um 12:52:17 UTC auf einer Karte gewählt: "Hören und abspielen, nicht erzeugen".
- Tracker: Einen Tracker für Körper legt keine Stelle in das MVP; §8 führt Tracking als Device-Actor ohne Phase. Die Matte in SZ-12 zählt als Sensor, den §14 in Phase 1 legt (`serialport`).

Jede Seite hat Lage, Ablauf und Programm, dazu was `python model/spec.py run` zum ganzen Programm sagt und was es an kleinen Programmen rechnet. Lage und Ablauf sagen, was die Show erwartet. Die Blöcke mit Fuga tragen keine Angaben und werden nicht geprüft; die Werte daneben gab `run`, und niemand rechnet sie nach, bis das Programm im Ordner des Korpus liegt. Die Programme der Szenarien liegen jetzt dort, in `brainstorming/korpus/neu/`, und ihre Seiten zeigen auf sie; nur Fassung B von SZ-06 steht allein auf ihrer Seite. Die Programme sind neu geschrieben, nur SZ-07 übernimmt den Automaten aus Korpus 16. SZ-10 schreibt seine Module nach den Antworten des Pakets Module (Pull Request 212), die das Modell noch nicht rechnet. Was SZ-08 bis SZ-12 für spätere Pakete gefunden haben, und drei Vorschläge für weitere Szenarien (Touch-App, Game, Editor), stehen in `brainstorming/szenarien-08-15.md`. Noch ohne Seite sind die Programme `20a`/`20b` selbst und die Änderungsaufgaben A1 bis A6 (`brainstorming/korpus/aenderungen`).

## Woran es gemessen wird

Was Fuga zusagt, steht als Satz mit einer Funktion in der Spezifikation, Kapitel [[80-guarantees]]; das Modell legt jeder Zusage alle kleinen Fälle vor. Welche Zusagen übernommen sind, zeigt die Tabelle; die übrigen stehen in `brainstorming/formal.md` Abschnitt 5.

![[guarantees.base]]

Für die Spezifikation zählt, wie viele Programme der Szenarien das Modell bestimmt (`brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 1.4). Zuerst gemessen wird SZ-16 mit der heutigen Fassung von 01-julia, in vier Stufen von J0 bis J3; J1 ist das nächste Ziel (ebenda Abschnitt 1.3; Johannes hat die Stufen am 15.12.2026 auf einer Karte gewählt, ebenda Abschnitt 11).

## Zuschnitt des MVP

Diesen Abschnitt füllt [[ADR-0086]]; nach [[ADR-0053]] blieb er leer.

Der erste Bau ist ein MVP auf einem Rechner, ein Prozess, mehrere Ausgänge an einer GPU, der Projection Painting live trägt (§15). Im MVP (§15, "Im MVP"):

> - Sprache: Parser, kanonischer Printer, IDs, Typcheck mit Vorwärtsinferenz, Codegen nach WESL, Hot-Swap mit Zustandserhalt.
> - Journal mit Replay und lokalen Snapshots.
> - Graph-Editor mit Regions, bidirektional mit dem Text, Inspector, Live-Werte, Effekt-Schiene, Auto-Layout für neue Teile.
> - Stiftschicht: Huion über Windows Ink bzw. WinTab, Pointer-History, OS-Zeitstempel, `one-euro`, `fit-curve`, Pen-Overlay auf Julias Display, Wand-Previz als Overlay.
> - Presets mit Morph, eine Cue-Liste, Bindings als Tabelle mit Learn, Arbitration mit Playbacks, Ausgangsstufe mit Panic-Taste.
> - Ausgänge: mehrere Fenster an einer GPU, Warp und Blend auf einem Rechner.
> - MCP für das LLM mit Delta, `check` und Bild-Capture.

Das MVP sind die Phasen 0 bis 3 aus §15 (Spikes, Kern, Editor und Live, erste Show); Phase 4 ist der Cluster (`brainstorming/nd-abschluss.md` N24 Punkt 1). Was §14 in der Spalte "Wann" in eine dieser Phasen legt, gehört dazu, etwa MIDI, OSC, DMX, Timecode, Audio-Decode und der Ersatzweg für Video.

Entschieden ist außerdem: "Phase 3 bekommt den CPU-Probelauf" (`brainstorming/nd-abschluss.md`, zu N24 Punkt 7; `brainstorming/ne-abschluss.md` 8.2, Entscheidung vom 03.12.2026). Er rechnet eine neue Fassung einige Ticks auf der CPU, in einem Fork neben dem laufenden Programm (ebenda 8.2 Punkt 6).

Die Spezifikation beschreibt die Sprache ganz und nennt keine Phasen (`brainstorming/nd-abschluss.md` N24 Punkt 2); in welcher Reihenfolge sie wächst, steht in `brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 2.3. Der erste Schritt der Engine ist kein MVP ([[ADR-0086]] Satz 2): Er ist eine Referenz auf der CPU, ohne Fenster und GPU, die das Modell beurteilt ([[ADR-0053]] bis [[ADR-0055]]).

Offen, und nicht hier entschieden: in welche Phase welcher Teil des Hot-Swap gehört (`brainstorming/nd-abschluss.md` N24 Punkt 6) und welcher Teil der Proben (`brainstorming/ne-abschluss.md` 8.2 Punkt 8). Beides wird mit Abschnitt 15 von Blueprint v5 vorgelegt.
