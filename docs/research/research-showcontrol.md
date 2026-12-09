# Recherche: Show-Control, Theater, Audio, Broadcast und Installationsbetrieb – Konzepte für unsere Sprache

Stand: 23.11.2026. Grundlage sind Hersteller-Handbücher und Online-Manuals (Figure 53 QLab 5, Ableton Live 12 und Link, Yamaha CL/QL/M7CL, DiGiCo SD, Allen & Heath dLive, ETC Eos, MA Lighting grandMA3, Dataton WATCHOUT 6/7, Ventuz Director, Medialon/7thSense, disguise, PIXERA, Viz Mosart, MOS-Protokoll, Cinegy Air, AWS Elemental MediaLive, BrightSign, Xibo, Intuiface, systemd, Prometheus Alertmanager) sowie Normen und Regelwerke (MSC-Spezifikation, EN 17206, IEC 60204-1/ISO 13850, DGUV 115-002) und Sekundärquellen. Die Quellen stehen bei jedem Konzept.

**Abbildungsschlüssel:** (a) durch ein bestehendes Konzept schon abgedeckt · (b) Erweiterung eines bestehenden Konzepts · (c) neues Sprachkonzept
**Prioritäten:** unverzichtbar · wertvoll · nett · nicht relevant

**Zur Belegtiefe:** Aussagen mit Quelle sind aus den abgerufenen Seiten übernommen. Wo eine Quelle zu einem Punkt nichts sagte, steht das dabei, z. B. „Branchenpraxis, nicht durch abgerufene Quelle belegt“. Zu Stage Precision und Smode gaben die abgerufenen Seiten wenig her. Das ist in Abschnitt A.18 vermerkt.

---

## 1. Übersichtstabelle

| # | Konzept | Herkunft | Problem, das es löst | Abbildung | Priorität |
|---|---|---|---|---|---|
| A1 | Control-Cues: Cues als Verben auf andere Cues (Start/Stop/Pause/Load/Reset/Devamp/Arm/Disarm/GoTo/Target) | QLab | Ablaufsteuerung ohne Skript, aber adressierbar | (b) `cues`: Cue-Referenzen und Verben | unverzichtbar |
| A2 | Fade-Cue auf einen Ziel-Cue (absolut/relativ, *Stop Target When Done*, Kurven, *Revert*) | QLab | Parameter eines laufenden Elements gezielt ändern, ohne es neu zu starten | (b) `cues` + „Werte morphen“ | unverzichtbar |
| A3 | Pre-Wait/Post-Wait, Auto-Continue vs. Auto-Follow | QLab | Abläufe exakt verketten, entweder relativ zum Start oder zum Ende | (b) `cues :follow` präzisieren | unverzichtbar |
| A4 | Group-Modi: Timeline, Playlist (Shuffle/Loop/Crossfade), Start First (and Enter), Start Random | QLab | Parallelität, Zufall und Kapselung innerhalb einer Cue-Liste | (b) `cues` (group) | wertvoll |
| A5 | Second-Trigger-Verhalten, *Fade & Stop Others* mit Scope | QLab | Definiertes Verhalten bei Mehrfachauslösung, exklusive Cues | (b) `cues` | wertvoll |
| A6 | Cue Cart: Trigger-Raster ohne Playhead | QLab | Spontane Einspieler (Sampler, Jingles, Effekte) | (b) `cues :mode :cart` + `bindings` | wertvoll |
| A7 | Playhead ≠ Selection, mehrere parallele Cue-Listen | QLab | Bearbeiten, während der nächste Cue im Standby steht | (b) `cues` | wertvoll |
| A8 | Load/Preload, *Mark* (Move in Black) | QLab, ETC Eos | Medien und Positionen unsichtbar vorbereiten, damit der GO ohne Ruckler kommt | (b) Struktur-Crossfade/Hot-Swap: Vorbereitungsphase | unverzichtbar |
| A9 | Devamp (Vamp-Schleife sauber verlassen) | QLab | Musikalische und szenische Schleifen ohne harten Schnitt beenden | (b) `timeline`/`cues` + Quantisierung | wertvoll |
| A10 | Panic (Fade-out über Zeit) und Hard Stop (sofort), nicht überschreibbar | QLab | Notbremse ohne Nachdenken | (c) globale Not-Verben + Safe States | unverzichtbar |
| A11 | Double-GO-Protection, „Key up before re-arm“ | QLab | Doppelte GOs durch Prellen, KVM oder Nervosität | (b) `bindings` | unverzichtbar |
| A12 | Show Mode vs. Edit Mode, Remote-View-only in Show Mode, Passcodes je Recht | QLab | Versehentliche Edits während der Vorstellung | (b) Rechte `:edit/:operate` modusabhängig | unverzichtbar |
| A13 | Maximum Volume Limit (harte Ausgangsgrenze) | QLab | Gehör- und Geräteschutz, gilt auch für Fehlbedienung und Skripte | (b) `defcontrol :limit` + Ausgaben | unverzichtbar |
| A14 | Tracking vs. Cue Only, Block, Assert, Move Fade, Ownership | ETC Eos | Cues speichern nur Deltas; Änderungen propagieren kontrolliert | (b) `cues`/`presets`: Delta-Semantik | unverzichtbar |
| A15 | HTP/LTP und Kombinationsregeln | ETC Eos | Mehrere Quellen steuern denselben Parameter | (c) `:combine` an `defcontrol` | unverzichtbar |
| A16 | Timing-Prioritäts-Kaskade, Executor Time, Rate auf laufende Fades | grandMA3 | Fade-Zeiten zentral überschreiben oder live beschleunigen | (b) Defaults-Kaskade + `rate` | wertvoll |
| A17 | Konfliktordnung Stop > Pause > Play, bedingte Control-Cues, Blind Edit | WATCHOUT | Gleichzeitige Befehle deterministisch auflösen, unsichtbar editieren | (a) Tick-Log + (b) Blind-Ebene | wertvoll |
| A18 | Cue → Modify → Take/Update/Clear; Template-Routing über kürzesten State-Pfad; Design/Data-Trennung | Ventuz Director | Grafik-Playout mit Redaktion, Live-Korrektur ohne Animation | (b) `states` (Pfadsuche) + Inhalte-Ebene | wertvoll |
| A19 | Device-Treiber (MxM), Tasks/Timelines, WebPanels, Calendar mit Lookahead | Medialon | Gerätesteuerung, Bedien-UIs, Kalender-Automation, offline-fest | (a) Device-Actors, UI-as-patch, `schedule` + (b) Lookahead | wertvoll (größtenteils abgedeckt) |
| A20 | Understudy/Backup-Failover mit Identitätsübernahme, Routing und Restore | disguise, PIXERA, Viz Mosart | Ausfall eines Render-Knotens während der Show | (b) Rollen-Failover präzisieren | unverzichtbar |
| B1 | MIDI Show Control (Device ID, Command Format, GO/STOP/RESUME/TIMED_GO/LOAD/SET/FIRE …) und sein Sicherheitsvorbehalt | MSC-Spezifikation | Herstellerübergreifend Cues auslösen | (b) `bindings`-Adapter | wertvoll |
| B2 | OSC-Bundles: atomar, mit Time Tag | OSC 1.0 | Zeitgenaue und atomare Fernsteuerung | (b) Tick-Log-Ereignisse mit Zeitstempel | wertvoll |
| B3 | Art-Net ArtTrigger | Art-Net | Trigger im Lichtnetz | (b) `bindings`-Adapter | nett |
| B4 | Timecode-Chase-Policy: On Start (Lookback), On Stop, Freewheel, Relock Threshold | QLab, TEAC/Tascam | Einstieg mitten in die Show, Dropouts, Sprünge | (b) Takt `extern`: Chase-Policy | unverzichtbar |
| B5 | Ableton Link: Tempo/Beat/Phase/Quantum, Start/Stop-Sync, kein Master, Capture/Commit | Ableton Link | Tempo und Phase im Netz ohne Master | (a) geplant + (b) Quantum als Takt-Eigenschaft | wertvoll |
| C1 | Calling the Show: Warning, Standby, Go mit Quittung | Theaterpraxis | Mensch-Maschine-Koordination über Abteilungen hinweg | (c) `calls`-Protokoll auf `cues` | wertvoll (bei Shows mit Crew unverzichtbar) |
| C2 | Cue Lights (Rot = Warn/Standby, Grün = Go, Quittierung) | Theaterpraxis | Signal ohne Headset | (a) Device-Actors + C1 | nett |
| C3 | Cue-Nummern mit Dezimal- und Buchstabenstellen (37.3, 51B, 12.46.128.39) | Theater, Show-Control | Einfügen ohne Umnummerieren | (b) `cues`: stabile ID ≠ Anzeigenummer | wertvoll |
| C4 | Paper Tech, Cue-to-Cue, Rehearsal Reports/Notes | Theaterpraxis | Effiziente Proben, nachvollziehbare Änderungen | (c) `notes` am Tick-Log + Probe-Modi | wertvoll |
| C5 | Sicherheit: E-Stop-Kategorien 0/1/2, Selbsthaltung, Reset ohne Wiederanlauf, Deadman, Freigabe, Abbruchsignale | IEC 60204-1, EN 17206, DGUV 115-002, MSC-Spezifikation | Personenschutz, sichere Zustände | (c) `defsafe-state`, `defestop`, `defpermissive` | unverzichtbar |
| D1 | Recall Safe, Focus, Recall Scope (global ∩ Szene, minus Safes) | Yamaha, DiGiCo, A&H | Presets/Szenen dürfen nur ihren Teil überschreiben | (b) `presets`/`cues`: Scopes und Safes | unverzichtbar |
| D2 | Szenen-Crossfade mit Parameter-Scope; Fade-Zeit ist nicht safe-fähig | A&H dLive, Yamaha | Weiche Übergänge nur für bestimmte Parameterklassen | (a) Werte morphen + (b) Morph-Scope | wertvoll |
| D3 | Go/Next, Skip Go, Undo Go, Auto Store, Embedded Recall mit Delay | A&H dLive | Bedienfehler rückgängig machen, Szenen verketten | (b) `cues`/`presets` | wertvoll |
| D4 | DCA/VCA (Steuerung ohne Summierung, relative Balance bleibt), Mute Groups | Yamaha CL, Konsolenpraxis | Viele Parameter mit einem Fader oder Taster bedienen | (c) Kontrollgruppen → mit A15 vereinen | unverzichtbar |
| D5 | Automation: Off/Read/Touch/Latch/Write und **Trim**; Write on Stop; Glide | Pro Tools | Aufzeichnung live nachbessern, relativ statt absolut | (b) `defcontrol`-Modi um `:trim` erweitern | wertvoll |
| D6 | Launch-Quantisierung (global/per Clip), Launch Modes (Trigger/Gate/Toggle/Repeat), Legato | Ableton Live | Musikalisch korrekte Einsätze trotz menschlichem Timing | (b) `cues`/`timeline` + Takte | unverzichtbar |
| D7 | Follow Actions (A/B mit Chance, Linked/Unlinked, Jump, Other vs. Any), global abschaltbar | Ableton Live | Generative, sich selbst fortsetzende Abläufe | (b) `cues`/`states` | wertvoll |
| E1 | Rundown/Running Order (RO/Story/Item), MOS: geordnete Nachrichten, Ack, Status, Resync, *Ready to Air* | MOS, Viz Mosart | Redaktion und Playout synchron halten | (b) Inhalte-Ebene + `cues` | wertvoll |
| E2 | Preview/Program, Cue/Take/Update/Clear | Ventuz, Mosart, Broadcast-Praxis | Nächsten Zustand vorbereiten und prüfen, bevor er sichtbar wird | (b) Blind/Preview-Ebene | wertvoll |
| E3 | Skip/Unskip-Stack, „Set as Next“ | Viz Mosart | Spontane Änderungen der Reihenfolge, reversibel | (b) `cues` | nett |
| E4 | Primary/Secondary Events mit Offset zu Start/Ende; As-run Log | Cinegy Air, Broadcast | Begleitereignisse an Hauptereignisse koppeln; Nachweis | (b) `timeline`/`cues` + (a) Tick-Log | wertvoll |
| E5 | Gestufte Ersatzinhalte bei Input-Loss (Repeat Last Frame → Black → Slate), Failover-Schwellen | AWS MediaLive | Nie „nichts“ senden; definierte Degradation | (b) `:fallback` als Kaskade | unverzichtbar |
| E6 | Redundanz: Mirror vs. N+1, Active/Idle-State-Push, Split-Brain-Verhalten | TV Technology, Viz Mosart | Ausfallsicherheit bei begrenztem Budget | (b) Rollen-Failover | wertvoll |
| F1 | Watchdog-Keepalive (halbes Intervall), Restart-Policies | systemd | Hänger erkennen, die kein Crash sind | (b) Supervisors + OS-Watchdog | unverzichtbar |
| F2 | Health-Metriken (Versionsabgleich, NTP-Offset, CPU/GPU/Disk), Remote-Screenshots, Tagesreport | WATCHOUT 7, BrightSign | Probleme sehen, bevor das Publikum sie sieht | (c) `defhealth`-Probes | unverzichtbar |
| F3 | Alerting: Grouping, Inhibition, Silences, HA | Prometheus Alertmanager | Alarmfluten vermeiden, Wartung stummschalten | (c) `alerts` | wertvoll |
| F4 | Geplante Reboots und Wartungsjobs; verpasste Jobs nicht nachholen; Konfliktregel; DST | BrightSign, Intuiface | Dauerbetrieb über Monate | (b) `schedule` mit Job-Art `:maintenance` | wertvoll |
| F5 | Offline-Vorhalt von Inhalten und Zeitplänen (Lookahead) | Xibo, Medialon | Netzausfall darf den Betrieb nicht stoppen | (b) `schedule` + Inhalte-Ebene | unverzichtbar |
| F6 | Auto-Rollback der Netzwerkkonfiguration, regelmäßige Restart-Proben | BrightSign, WATCHOUT 7 | Fernwartung darf sich nicht aussperren; Recovery wird geübt | (a) Remote-Updates mit Rollback + (b) Selbsttest | wertvoll |

---

## 2. Details pro Konzept

### A. Show-Control-Software

#### A1. Control-Cues: Cues als Verben auf andere Cues
**Was:** In QLab gibt es neben Media-Cues (Audio, Video, Camera, Text, MIDI File, Light) Steuer-Cues, die auf **andere Cues** wirken: Start, Stop, Pause, Load, Reset, Devamp, GoTo, Target, Arm, Disarm, dazu Group, Network, MIDI, Timecode, Wait, Memo und Script. Cues, die ein Ziel brauchen, funktionieren ohne Ziel nicht und haben immer genau eins. Ein Ziel wird über die **Cue-Nummer** angegeben. Disarmed Cues behalten ihr Timing (Pre-/Post-Wait, Follows), führen ihre Aktion aber nicht aus. Damit lässt sich ein Element „stumm“ schalten, ohne die Kette zu zerreißen. ([QLab: Cues](https://qlab.app/docs/v5/fundamentals/cues/), [QLab: Cue Sequences](https://qlab.app/docs/v5/fundamentals/cue-sequences/))
**Problem:** Abläufe lassen sich ohne Skript komponieren. Jede Aktion ist ein sichtbares, nummeriertes, editierbares Objekt.
**Abbildung:** (b) `cues`. Unsere Cue-Liste braucht adressierbare Cue-Objekte als Ziele und eine kleine Menge an Verben, die selbst Cues sind. Arm/Disarm wird ein Wert der Werte-Ebene (live, ohne Compile), kein Strukturwechsel.
**Priorität:** unverzichtbar.

#### A2. Fade-Cue auf einen Ziel-Cue
**Was:** Ein QLab-Fade-Cue „changes parameter values over time“. Er braucht ein Ziel und eine Dauer und muss mindestens einen Parameter ändern. Fades sind **standardmäßig absolut**, das heißt, die Zielwerte gelten unabhängig vom Startwert. **Relative** Fades addieren oder subtrahieren. Das Handbuch warnt, dass ein zweimal ausgelöster relativer Fade die Pegel stark anheben kann. In QLab 5 gilt: „absolute fades supersede relative ones“. *Stop Target When Done* beendet das Ziel nach dem Fade. Kurven: S-Curve (Standard), Custom, Linear, Parametric und ein 2D-Pfad für Positionsfades. *Set Levels from Target* kopiert den aktuellen Zustand als Startpunkt. *Revert Fade Action* macht nur die Änderungen dieses Fades rückgängig. Mehrere Fades dürfen gleichzeitig auf dasselbe Ziel laufen, solange sie verschiedene Parameter ändern. ([QLab: Fading Audio](https://qlab.app/docs/v5/audio/fading-audio/)) Ein Fade-Cue kann auch alles ausblenden, was in einer anderen Cue-Liste spielt. ([QLab: Cue Lists](https://qlab.app/docs/v5/fundamentals/cue-lists/))
**Problem:** Laufende Elemente (Clip, Layer, Shader-Parameter) werden verändert, ohne sie neu zu starten. Das ist der Kern von „Werte morphen“.
**Abbildung:** (b) `cues` + Morph-Prinzip. Wichtige Details für uns:
- Absolut vs. relativ ist eine Eigenschaft des Fades, und für den Konfliktfall braucht es eine Regel (QLab: absolut schlägt relativ).
- „Revert“ verlangt, dass jede Wertänderung ihre Quelle kennt. Im Tick-Log ist das gratis, wenn Ereignisse eine Cue-ID tragen.
- „Set from target“ ist ein Editor-Feature: den aktuellen Live-Zustand als Zielwert übernehmen.
**Priorität:** unverzichtbar.

#### A3. Pre-Wait, Post-Wait, Auto-Continue vs. Auto-Follow
**Was:** Bei *Auto-Continue* startet der nächste Cue, nachdem die Post-Wait des aktuellen Cues abgelaufen ist. Ohne Post-Wait starten beide gleichzeitig. Bei *Auto-Follow* startet der nächste Cue erst, wenn der aktuelle fertig ist. Ändert sich dann die Dauer des Vorgängers, verschiebt sich der Folgecue mit. Pre-Wait verzögert den Start eines Cues selbst. Eine Sequenz lässt sich auf drei Arten bauen: mit Auto-Continues, mit Auto-Follows oder als Timeline-Group. GO spielt die ganze Sequenz und bewegt den Playhead. Preview spielt nur den ausgewählten Cue. ([QLab: Cue Sequences](https://qlab.app/docs/v5/fundamentals/cue-sequences/))
**Problem:** Verkettung relativ zum **Start** und Verkettung relativ zum **Ende** sind zwei verschiedene Absichten. Nur Auto-Follow übersteht Längenänderungen der Medien automatisch.
**Abbildung:** (b) `cues :follow`. Unser `Follow` sollte beide Varianten explizit unterscheiden (`:continue :after-start` / `:continue :after-end`) und Pre-/Post-Wait als Werte führen. „Preview“ (nur dieser Cue, ohne Kette) ist eine eigene Bedienaktion im Tick-Log.
**Priorität:** unverzichtbar.

#### A4. Group-Modi
**Was:** QLab-Groups haben fünf Modi:
- **Timeline:** Alle Kinder starten gleichzeitig. Pre-Waits zählen ab Gruppenstart.
- **Playlist:** Die Kinder laufen nacheinander. Optionen sind Auto-Shuffle, Loop und Crossfade. Ein Kind, das kürzer als der Crossfade ist, macht die Gruppe „broken“.
- **Start First And Enter:** Jeder GO startet das nächste Kind. Das Handbuch nennt den Modus „essentially an organizational tool“.
- **Start First:** Nur das erste Kind startet. Verkettete Kinder laufen als unabhängige Sequenz weiter, während man andere Cues ruft.
- **Start Random:** Round-Robin über alle scharfen Kinder, ohne Wiederholung, bis alle einmal dran waren. Das Gedächtnis wird beim Öffnen des Workspaces zurückgesetzt.

Eine Gruppe ist „broken“, wenn ein Kind broken ist. ([QLab: Group Cues](https://qlab.app/docs/v5/fundamentals/group-cues/))
**Problem:** Parallelität, Zufall und Unterabläufe in einer linearen Cue-Liste unterbringen.
**Abbildung:** (b) `cues` (group). Zwei Punkte sind für uns wichtig:
- „Broken“ als statische Validierung ist genau das, was unser Compiler oder das LLM vor einer Show prüfen kann.
- Random braucht für Replay einen **geseedeten** Zufall pro Island. Das Gedächtnis gehört in den Zustand, nicht in den Prozess.
**Priorität:** wertvoll.

#### A5. Second-Trigger-Verhalten und „Fade & Stop Others“
**Was:** QLab-Cues ignorieren standardmäßig weitere Startbefehle, solange sie laufen. Man kann stattdessen Panic, Stop, Hard Stop, Hard Stop and Restart oder Devamp wählen. *Second trigger on release* macht aus Taste-Loslassen einen zweiten Trigger, also Sampler-Verhalten. *Fade & Stop Others Over Time* blendet beim Start andere Cues aus und stoppt sie. Der Scope ist wählbar: Peers auf gleicher Ebene, dieselbe Liste oder Cart, oder der ganze Workspace. ([QLab: Inspector](https://qlab.app/docs/v5/fundamentals/inspector/))
**Problem:** Mehrfachauslösung (Touchtable, nervöser Operator) braucht definiertes Verhalten. „Exklusive“ Cues ersetzen manuelles Aufräumen.
**Abbildung:** (b) `cues`: `:retrigger` und `:exclusive {:scope … :over …}`. Wichtig für Touchtables und Installationen, wo Besucher mehrfach tippen.
**Priorität:** wertvoll.

#### A6. Cue Carts
**Was:** „A cue cart is a grid-shaped collection of cues.“ Carts haben keinen Playhead und keine Ordnung, keine Group-Cues und keine Auto-Continue/Auto-Follow. Das Raster geht bis 15 × 15. Beim Start eines Carts werden alle Cues geladen. Trigger funktionieren auch in inaktiven Carts. ([QLab: Cue Carts](https://qlab.app/docs/v5/fundamentals/cue-carts/))
**Problem:** Spontane Einspieler, Effekt-Pads, Reaktionen auf Unvorhergesehenes.
**Abbildung:** (b) `cues :mode :cart` mit Layout-Metadaten. Das Raster ist zugleich ein UI-as-patch-Baustein. Die Nähe zu Ableton-Clip-Slots (D6) ist groß, deshalb ein gemeinsames Modell mit `:launch`.
**Priorität:** wertvoll (für Projection Painting als „Effekt-Pads“ sehr praktisch).

#### A7. Playhead ≠ Selection; parallele Cue-Listen
**Was:** Mit *Lock playhead to selection* wandern Playhead und Auswahl gemeinsam. Ohne die Sperre kann der Operator einen Cue bearbeiten, während QLab auf einem anderen „standing by“ ist. ([QLab: Workspace Settings](https://qlab.app/docs/v5/fundamentals/workspace-settings/)) Ein Workspace kann beliebig viele Cue-Listen haben. Nur eine ist aktiv, aber inaktive Listen bleiben bespielbar, und Cues können in andere Listen zielen. ([QLab: Cue Lists](https://qlab.app/docs/v5/fundamentals/cue-lists/))
**Problem:** Gleichzeitig vorbereiten und fahren. Mehrere Abteilungen oder Rollen haben je eine eigene Liste.
**Abbildung:** (b) `cues`. „Standby-Cue“ (Playhead) und „Editor-Fokus“ sind getrennte Zustände. Der Playhead ist Bedienzustand im Tick-Log, die Auswahl ist lokaler UI-Zustand pro Person (UI-as-patch).
**Priorität:** wertvoll.

#### A8. Load/Preload und Mark (Move in Black)
**Was:** QLab hat einen Load-Cue, der sein Ziel lädt. Ein Cart lädt beim Start alle seine Cues. ([QLab: Cues](https://qlab.app/docs/v5/fundamentals/cues/), [QLab: Cue Carts](https://qlab.app/docs/v5/fundamentals/cue-carts/)) ETC Eos hat **Marks**: Bei Kanälen mit Intensität 0 („dark move“) werden Nicht-Intensitätsparameter für einen späteren Cue vorpositioniert. *AutoMark* macht das automatisch, und wenn ein Mark „bricht“, versucht Eos selbst, die Lichter neu zu markieren. ([ETC Eos: Mark Symbols](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/12_Cues_and_Cue_Lists/06_Mark/02_Referenced_Marks/Mark_Symbols.htm))
**Problem:** Alles, was teuer oder sichtbar ist (Shader-Compile, Video-Decoder-Start, Texturupload, Szenenaufbau, Moving Heads), soll vorbereitet werden, während es noch unsichtbar ist.
**Abbildung:** (b) Struktur-Crossfade/Hot-Swap. „Struktur crossfadet“ braucht eine explizite **Vorbereitungsphase**: Die nächste Struktur wird kompiliert und geladen, bevor der GO sie sichtbar macht. Der Cue-Status bekommt dafür `:loading → :ready`. Ein GO auf einen nicht-`ready` Cue ist eine Warnung im Showbook. Ein „Auto-Mark“-Äquivalent: Der Scheduler lädt automatisch die Struktur des nächsten Standby-Cues vor.
**Priorität:** unverzichtbar (GPU-Live-Coding mit Recompile hat genau dieses Latenzproblem).

#### A9. Devamp
**Was:** Ein Devamp-Cue sagt einem loopenden Audio- oder Video-Cue, dass er am **Ende der aktuellen Schleife** weiterlaufen soll statt mitten im Loop abzubrechen. Optional startet er den nächsten Cue genau in diesem Moment, und die Post-Wait passt sich automatisch an. Optional stoppt er das Ziel am Slice-Ende und übergibt an den nächsten Cue. ([QLab: Devamp Cues](https://qlab.app/docs/v5/other-cues/devamp-cues/), [QLab Cookbook: Devamps](https://qlab.app/cookbook/devamps-demystified/))
**Problem:** Szenen, die „so lange wie nötig“ laufen (Malerin ist noch nicht fertig, Applaus), sollen sauber an einer musikalischen oder visuellen Grenze verlassen werden.
**Abbildung:** (b) `timeline`/`cues`. Ein Devamp ist eine Quantisierung auf das Ende des aktuellen Loops, also ein Spezialfall von D6. Mit gemeinsamem Quantisierungsmodell (Takt, Loop-Grenze, Marker) braucht es kein eigenes Konzept.
**Priorität:** wertvoll.

#### A10. Panic und Hard Stop
**Was:** In QLab ist „a single press of the escape key … always assigned to panic“, „a double press … always assigned to hard stop“. Das ist als Sicherheitsmaßnahme nicht überschreibbar. Die *Panic Duration* legt fest, wie lange Cues ausblenden, bevor sie stoppen. Ein zweiter Panic während des Fades stoppt sofort. ([QLab: Workspace Settings](https://qlab.app/docs/v5/fundamentals/workspace-settings/)) „Panic All“ wirkt auf jeden Cart. ([QLab: Cue Carts](https://qlab.app/docs/v5/fundamentals/cue-carts/))
**Problem:** Eine Notbremse, die man im Stress ohne Nachdenken findet, mit weichem und hartem Modus.
**Abbildung:** (c) Neue globale Not-Verben `panic`/`hard-stop`, die auf einen definierten **Safe State** fahren (siehe C5). Sie gehören zur Bedienungs-Ebene (Tick-Log), sind aber durch keine Rolle sperrbar und durch keinen Patch überschreibbar.
**Priorität:** unverzichtbar.

#### A11. Double-GO-Protection
**Was:** Eine *minimum time between GOs* über null „adds double-GO protection“. Das gilt für Mausklick und GO-Tastenkürzel, aber ausdrücklich **nicht** für einzelne Cue-Trigger und AppleScript-GOs. *Require "key up" before re-arming GO* schützt gegen unzuverlässige Tastaturen und KVM-Switches. ([QLab: Workspace Settings](https://qlab.app/docs/v5/fundamentals/workspace-settings/))
**Problem:** Ein doppelter GO in einer Show ist eine der häufigsten Fehlerquellen.
**Abbildung:** (b) `bindings`: `:debounce`, `:min-interval`, `:rearm :key-up` pro Quelle. Wichtig: Der Schutz gehört an die **Eingabequelle** (Fußschalter, Touch, MIDI), nicht an den Cue. QLab differenziert hier genau so.
**Priorität:** unverzichtbar.

#### A12. Show Mode vs. Edit Mode, Remote-Rechte, Passcodes
**Was:** In QLab können Collaborators in Show Mode auf View-only gesetzt werden. Dann können sie nicht editieren, den Playhead nicht bewegen und keine Cues starten oder stoppen, um „accidental edits or playback events from remote collaborators during a performance“ zu verhindern. Für OSC gibt es einen Hauptschalter und pro Passcode die Rechte View, Edit und Control. Ohne Passcode ist standardmäßig nichts erlaubt. ([QLab: Workspace Settings](https://qlab.app/docs/v5/fundamentals/workspace-settings/))
**Problem:** In einer Vorstellung sollen andere Regeln gelten als in der Probe.
**Abbildung:** (b) Unsere Rechte `:edit/:operate/:content/:view` werden **modusabhängig**: `(mode :rehearsal)` vs. `(mode :show)`. In `:show` werden `:edit`-Rechte standardmäßig zu `:view` herabgestuft, außer für explizit benannte Rollen. Der Moduswechsel ist ein Tick-Log-Ereignis. Default „deny“ für Fernsteuerprotokolle übernehmen wir.
**Priorität:** unverzichtbar.

#### A13. Harte Ausgangsgrenzen (Maximum Volume Limit)
**Was:** QLab warnt: „setting the maximum volume limit too high makes it possible to raise audio levels above a safe volume“, und empfiehlt, die Grenze so niedrig wie möglich zu setzen. ([QLab: Workspace Settings](https://qlab.app/docs/v5/fundamentals/workspace-settings/))
**Problem:** Grenzen schützen gegen Bedienfehler, fehlerhafte Automation, LLM-generierte Patches und relative Fades, die zweimal laufen (A2).
**Abbildung:** (b) `defcontrol :limit` und `:slew` (maximale Änderungsrate). Dazu Ausgabegrenzen an `output`, z. B. maximale Helligkeit für LED-Wände, Strobe-Frequenz (Photosensitivität) und Laserleistung. Diese Grenzen wirken **hinter** allen Kombinationsregeln und sind nur mit `:edit` in `(mode :rehearsal)` änderbar.
**Priorität:** unverzichtbar.

#### A14. Tracking, Cue Only, Block, Assert, Move Fade, Ownership
**Was:** Laut ETC Eos „will track forward through the cue list until a move instruction“. Eine Änderung wirkt also in allen folgenden Cues, bis ein Cue den Parameter selbst bewegt. *Cue Only* verhindert dieses Weiterwirken. *Block* ist „an editing convention only“ und „has no impact on playback“. *Assert* „is used to force playback of a tracked/blocked value“ und kann einer Cue-Liste einen Kanal zurückholen. **Move Fade:** „parameters do not change from their current setting until they are provided a move instruction“. Das erlaubt Fade-within-Fade: Ein langer Fade läuft durch spätere Cues weiter, die diesen Kanal nicht anfassen. **Ownership:** Ein Parameter gehört der Cue-Liste, von der er seinen aktuellen Wert bekommt. **Manuelle Daten** bleiben, bis eine Move Instruction kommt, und ein GO löscht sie nicht, außer der Cue bewegt den Kanal. ([ETC Eos: Important Concepts](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/04_System_Basics/Important_Concepts.htm))
**Problem:** Cue-Listen werden wartbar. Eine Korrektur in Cue 10 muss nicht in 11 bis 40 nachgetragen werden. Gleichzeitig ist klar, wann ein manueller Eingriff oder ein langer Fade überlebt.
**Abbildung:** (b) `cues`/`presets`. Unsere Cues speichern **Deltas (Move Instructions)** statt Vollzustände, mit `:cue-only` und `assert`. Block wird ein Editor-Marker. Ownership wird Teil der Kombinationsregel (A15). Die Defaults-Kaskade ist der natürliche Ort: Default → Preset → Tracking-Zustand der Cue-Liste → manueller Eingriff.
**Priorität:** unverzichtbar.

#### A15. HTP/LTP und Kombinationsregeln
**Was:** „HTP channels will output the level that is the highest of all inputs.“ „LTP output is based on the most recent move instruction issued to the channel parameter.“ Nicht-Intensitätsparameter sind immer LTP. Cue-Listen sind für Intensität standardmäßig LTP, Submaster standardmäßig HTP. ([ETC Eos: Important Concepts](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/04_System_Basics/Important_Concepts.htm))
**Problem:** Mehrere Quellen (Cue-Liste, Fader, Preset-Morph, Automation, Signal, Besucherinteraktion) wollen denselben Parameter steuern.
**Abbildung:** (c) Neues Konzept `:combine` an `defcontrol`: `:ltp` (Standard), `:htp`, `:mul` (VCA-artig, siehe D4), `:add`, `:priority` mit numerischer Priorität. Weil Islands deterministisch sind, ist „latest takes precedence“ über die Tick-Reihenfolge exakt definiert. Das ist ein Vorteil gegenüber Konsolen.
**Priorität:** unverzichtbar.

#### A16. Timing-Prioritäts-Kaskade, Executor Time und Rate
**Was:** grandMA3 hat eine Prioritätsliste für Timing, „from lowest to highest priority“: allgemeine Cue-Zeiten → Preset-Timing → individuelle Attributzeiten → Executor Time → Dynamic Rate. Es gibt In-/Out-Fade und -Delay sowie Snap Delay. Mit *Executor Time* ersetzt eine gesetzte Zeit die gespeicherten Zeiten. *Rate* verändert laufende Fades, ohne gespeicherte Zeiten zu ändern. ([grandMA3: Cue Timing](https://help2.malighting.com/Page/grandMA3/cue_timing/en/1.5))
**Problem:** Live auf Tempo reagieren („alles halb so schnell“), ohne die Show umzuprogrammieren.
**Abbildung:** (b) Die Defaults-Kaskade gilt auch für Zeiten. Dazu ein `rate`-Control pro Cue-Liste oder Island, das alle laufenden Morphs skaliert. Rate ist ein Wert (live), keine Struktur.
**Priorität:** wertvoll.

#### A17. Konfliktordnung, bedingte Cues, Blind Edit (WATCHOUT)
**Was:** Bei WATCHOUT-Control-Cues gilt: „States are ranked Stop > Pause > Play“. Kommen Pause und Play gleichzeitig, pausiert das Ziel. Jump-Optionen sind To Time, To Cue (vorwärts suchend, mit Wrap) und Backwards to Cue (ohne Wrap). Control-Cues können eine **Bedingung** tragen und feuern nur, wenn der Ausdruck wahr ist. Control-Cues „inside a blind edit don't affect live Timelines“. Das Handbuch rät von zirkulären Jump-Ketten ab. ([WATCHOUT 7: Control Cues](https://docs.dataton.com/guide/watchout/timeline-and-cues/control-cues.html))
**Problem:** Gleichzeitige Befehle brauchen eine deterministische Auflösung. Interaktive Verzweigung. Editieren, ohne die laufende Show zu beeinflussen.
**Abbildung:**
- Konfliktordnung: (a) über die Tick-Log-Reihenfolge, plus eine explizite Rangordnung für gleichzeitige Transportbefehle im selben Tick (Stop > Pause > Play).
- Bedingungen: (a) `states`/`cues` mit Guard.
- **Blind Edit:** (b) Eine „Blind“-Werteebene, die editiert wird, ohne live zu sein, und dann per Bedienaktion übernommen wird. Sie entspricht dem Broadcast-Preview (E2).
- Zyklische Jumps: statische Prüfung im Compiler.

**Priorität:** wertvoll.

#### A18. Ventuz Director: Cue/Modify/Take, Template-Routing, Design/Data-Trennung
**Was:** Ein Template kommt in drei Schritten auf Sendung: „A template is selected and cued“, die Werte werden geändert, dann folgt der Take. *Take Out* nimmt vom Sender. *Clear* entfernt „without performing any animations“, für Notfälle. *Update* korrigiert On-Air-Inhalte sofort und ohne Animation. Playlists haben Loop- und Reverse-Mode und einen Schalter, der Benutzerinteraktion pro Kanal sperrt. ([Ventuz: Taking Action](https://ventuz.com/support/help/V5_04/Director/TakingAction.html)) Templates sind Animationszustände. Die Template-Engine sucht den Weg vom aktuellen zum gecueten Template entlang der State-Transitions und „always chooses the shortest route possible“, gezählt in Transitions, nicht in Dauer. Zwischenzustände erfordern zusätzliche Takes. Data Channels sind die Grenze zwischen Designer und Operator. ([Ventuz: Designing Templates](https://www.ventuz.com/support/help/V8_01/Director/DesigningTemplates.html))
**Problem:** Inhalte werden vorbereitet und geändert, ohne die Gestaltung anzufassen. Übergänge zwischen beliebigen Zuständen entstehen automatisch.
**Abbildung:**
- Pfadsuche: (b) `states`. Gegeben ein Ziel-State, findet die State Machine den kürzesten Transitionspfad. Ein Cue sagt dann nur „gehe zu X“.
- Design/Data-Trennung: (a) Inhalte-Ebene (Kunden-CMS).
- *Update* ohne Animation vs. *Take* mit Animation: (b) Wert-Änderung mit `:over 0` vs. Morph.
- *Clear* (Notfall ohne Animation): Teil von A10.

**Priorität:** wertvoll.

#### A19. Medialon (7thSense): Treiber, Tasks, WebPanels, Kalender
**Was:** Medialon Manager steuert laut Hersteller „any audiovisual, lighting, special effect, and computer equipment using any protocol and network“. Programmiert wird per Drag-and-drop mit Timeline-Tasks, mit Timeline-Synchronisation im Hundertstelsekundenbereich, Timecode bis 1000 fps und Aufnahme eingehender DMX-, Serial-, MIDI- und Netzwerkdaten als Cues. Bedien-UIs werden als *WebPanels* veröffentlicht. ([7thSense: Medialon Manager](https://7thsense.one/product/medialon-manager)) Die Calendar-MxM fragt einen Kalender-Webserver ab. *Lookahead* legt fest, wie viele Tage voraus Ereignisse geholt werden, „as a buffer against network failures“. Variablen wie Next/LastEvent machen den Plan sichtbar. ([Medialon Calendar MxM](https://portal.7thsense.one/medialon-help/mxmMedialonCalendar.html))
**Problem:** Klassische Installationsautomation.
**Abbildung:**
- Treiber: (a) Device-Actors.
- WebPanels: (a) UI-as-patch.
- Kalender: (a) `schedule`.
- Neu ist der **Lookahead-Cache**: (b) `schedule` muss den Plan lokal für N Tage vorhalten. Next/Last-Event wird als `defsignal` exponiert.
- Aufnahme von Eingaben als Cues: (a) über `defcontrol :write`.

**Priorität:** wertvoll (weitgehend abgedeckt).
**Stage Precision und Smode:** Die abgerufenen Quellen zu Stage Precision behandelten nur Kamera-Kalibrierung, Tracking-Ausrichtung und Screen-Repositionierung, keine Show-Control-Konzepte. ([LSi: SP Software Upgrade](https://lsionline.com/stage-precision-releases-sp-software-upgrade)) Die Smode-Dokumentation beschreibt Main-Timelines, die der Element-Hierarchie folgen müssen, „Timeline Cues“ in Animation Banks bzw. Cue-Listen und eine Timecode-Bindung an ein Clock Device. ([Smode: Timeline](https://doc.smode.io/reference/elements/animation/elements/timeline/index.html)) Darüber hinaus ergab sich nichts, was nicht schon durch QLab, WATCHOUT oder Ableton abgedeckt ist. **Für diese Frage nicht relevant**, mit Vorbehalt wegen dünner Quellenlage.

#### A20. Failover mit Identitätsübernahme (disguise, PIXERA, Viz Mosart)
**Was:**
- **disguise:** Ein *Understudy* übernimmt im d3Net „the characteristics of the failed machine, including role and feeds“. Bei konfigurierter Matrix schickt er die Routing-Befehle, die Ausgänge auf sich umschalten. Ausgelöst wird automatisch bei Timeout, per Remote-Transport-Befehl, per Button oder per API. Die ausgefallene Maschine wird ignoriert und gebeten, keine Netzwerkdaten mehr zu senden, was nicht garantiert ist. Fällt der Director aus, ist Live-Update für die ganze Session deaktiviert. *Restore* gibt die Rolle zurück. disguise rät, während einer Show nur im Notfall zu restoren. ([disguise: Failover](https://help.disguise.one/designer/networking/failover))
- **PIXERA:** Automatisches Umschalten auf Backup „as soon as the Playout Client is offline“, empfohlen aber „only for fixed installation projects“. Für Live-Setups wird manuelles Auslösen empfohlen. Control-Actions „System Lost/System Available“ schalten z. B. eine Videomatrix. Ausgänge werden nur übernommen, wenn die Namensschemata übereinstimmen. Audio wird nicht verteilt. ([PIXERA: Client Backup](https://pixera.helpjuice.com/multiuser-and-backup/client-backup))
- **Viz Mosart:** Main- und Backup-Server laufen active/idle. Der aktive Server „pushes the various states to the idle server“. Umgeschaltet wird manuell per Klick. Verlieren die Server den Kontakt, „operate independently of each other“. ([Viz Mosart: Redundancy](https://documentation.vizrt.com/viz-mosart-admin-guide/5.6/Redundancy.html))

**Problem:** Ausfall eines Knotens in einer Show.
**Abbildung:** (b) Unsere „verteilten Rollen mit Failover“ bekommen konkrete Eigenschaften:
- was übernommen wird (`:identity :outputs :routing`),
- **Auslösepolitik** `:auto` (Installation) vs. `:manual` (Live). Das folgt beiden Herstellern.
- **Restore-Politik** `:manual-after-show`,
- **Fencing:** Den ausgefallenen Knoten aktiv stummschalten, z. B. per PJLink-Shutter oder Matrix. Split-Brain ist laut Mosart sonst real.
- Der Tick-Log liefert uns die State-Replikation, die Mosart per Push macht.

**Priorität:** unverzichtbar.

### B. Show-Control-Protokolle

#### B1. MIDI Show Control (MSC)
**Was:** Das Format ist `F0 7F <device_ID> 02 <command_format> <command> <data> F7`. Device-IDs 00–6F sind einzeln adressiert, 70–7E sind Gruppen, 7F ist „all-call“. ([MSC-Spezifikation (Auszug)](https://www.lim.di.unimi.it/IEEE/MIDI/GENERA.HTM)) Command Format 01 steht für „Lighting – General“. Cue-Nummern werden als ASCII mit `2E` als Dezimalpunkt und `00` als Trenner zur Cue-Liste codiert, z. B. „Cue 10/55.6“. ([ETC Eos: MSC Formatting](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/23_Show_Control/05_MIDI_Show_Control/Hexadecimal_MIDI.htm)) WATCHOUT implementiert GO, TIMED GO, STOP, LOAD (wie GO, aber ohne Start), RESET, ALL OFF (Stand-by-Modus) und RESTORE. ([WATCHOUT: MSC](https://www.dataton.com/watchout-users-guide/appendix/b-midi-show-control)) **Sicherheitsvorbehalt der Spezifikation:** MSC ersetzt keine Sicherheitspraxis. Manuelle Einrichtungen wie Not-Halt, Totmannschalter und Zustimmtaster sowie automatische Sicherheitseinrichtungen „shall be used for maximum safety“. MSC soll nicht anzeigen, wann gefährliches Gerät sicher betrieben werden kann. Es signalisiert nur die gewünschte Aktion, und ob die Bedingungen akzeptabel sind, entscheiden ordentlich ausgelegte Sicherheitssysteme und geschultes Personal. ([MSC-Spezifikation (Auszug)](https://www.lim.di.unimi.it/IEEE/MIDI/LIST.HTM))
**Abbildung:** (b) `bindings`-Protokolladapter: MSC ein und aus, Abbildung auf unsere Cue-Nummern und Listen. Den Sicherheitsvorbehalt übernehmen wir als Designprinzip für C5.
**Priorität:** wertvoll (Interop mit Lichtpulten und QLab).

#### B2. OSC-Bundles: atomar und zeitgestempelt
**Was:** Laut OSC 1.0 bestimmt der Time Tag eines Bundles, wann dessen Methoden ausgeführt werden. Ein spezieller Wert bedeutet „immediately“. Zukünftige Bundles werden bis zum Zeitpunkt gespeichert. „OSC Messages in the same OSC Bundle are atomic“, das gilt aber nicht für verschachtelte Bundles. ([OSC 1.0 Spec](https://opensoundcontrol.stanford.edu/spec-1_0.html))
**Abbildung:** (b) Eingehende OSC-Bundles werden **ein** Tick-Log-Ereignis (atomar) mit Ziel-Tick aus dem Time Tag. Verspätete Bundles brauchen eine Politik (`:late :apply|:drop`). Ausgehend senden wir Gruppen-Updates als Bundles.
**Priorität:** wertvoll.

#### B3. Art-Net ArtTrigger
**Was:** ArtTrigger (OpCode 0x9900) trägt OEM-spezifische Trigger-Informationen mit `key`, `subkey` und 512 Bytes Payload. ([art_net (Hex-Doku)](https://art-net.hexdocs.pm/ArtNet.Packet.ArtTrigger.html))
**Abbildung:** (b) `bindings`-Adapter.
**Priorität:** nett.

#### B4. Timecode-Chase-Policy (MTC/LTC)
**Was:**
- **QLab:** Timecode muss pro Cue-Liste aktiviert werden. Quelle ist MTC oder LTC, VITC wird nicht unterstützt. Alle Geräte brauchen dasselbe Frame-Format.
  - **On Start:** Cues vor dem eingehenden Timecode überspringen, Cues innerhalb eines **Lookback-Fensters** starten, oder alle vorhergehenden starten. Cues, deren Dauer vor dem Lookback endet, starten nie.
  - **On Stop:** pausieren, stoppen oder weiterlaufen.
  - **Freewheel** von 0 bis 2 s überbrückt kurze Dropouts.

  ([QLab: Cue Lists](https://qlab.app/docs/v5/fundamentals/cue-lists/)) Wall-Clock-Trigger gibt es mit Wochentagsauswahl, mit dem Hinweis, dass Rechneruhren driften. ([QLab: Inspector](https://qlab.app/docs/v5/fundamentals/inspector/))
- **Recorder-Praxis (TEAC X-48):** *Chase Freewheel* legt die Toleranz fest, bevor die Wiedergabe stoppt. *Chase Relock* (Always, Only if not recording, Never) und *Relock Threshold* bestimmen, ab welcher Abweichung neu synchronisiert wird. ([TEAC X-48MKII Manual, S. 39](https://www.manualsdir.com/manuals/789668/teac-x-48mkii.html?page=39))

**Problem:** Einstieg mitten in die Show (Probe ab Szene 4), Kabelwackler, Sprünge im Timecode.
**Abbildung:** (b) Unser externer Takt braucht eine explizite **Chase-Policy**: `:on-start` (Lookback), `:on-stop`, `:freewheel`, `:relock-threshold`, `:relock :always|:never|:when-idle`. Für den Lookback-Start ist **Zustandsrekonstruktion** wichtig. Weil Islands deterministisch sind, können wir den Zustand bei Timecode T durch Vorspulen berechnen statt Cues nur „nachzustarten“. Das ist ein echter Vorteil gegenüber QLab.
**Priorität:** unverzichtbar.

#### B5. Ableton Link
**Was:** Link-Apps haben „each … their own independent timelines“. Link hält Tempo, Beat und Phase synchron. Die Phase wird über ein **Quantum** in Beats synchronisiert: „participants with the same quantum value will be phase aligned“. Starts erfolgen typischerweise an der nächsten Quantum-Grenze. Start/Stop-Sync teilt die Absicht des Nutzers, aber Beitreten ändert den Transport nicht. Es gibt keinen Master, jeder übernimmt das zuletzt gesehene Tempo. Session State wird per Capture/Commit geändert, mit einer echtzeitsicheren Variante für den Audio-Thread. Die Tests erwarten Audio-Onsets innerhalb von 3 ms zum gemeinsamen Puls. ([Ableton Link](https://ableton.github.io/link))
**Abbildung:** (a) geplant. (b) Das **Quantum** wird Eigenschaft des Takts und Default für Launch-Quantisierung (D6). Capture/Commit passt zu unserem Tick-Modell: Link-Änderungen werden zu Tick-Log-Ereignissen, damit Replay funktioniert.
**Priorität:** wertvoll.

### C. Theaterpraxis

#### C1. Calling the Show: Warning, Standby, Go mit Quittung
**Was:** Die Inspizienz (Stage Manager) ruft jeden Cue in drei Schritten: Warning (etwa eine Minute vorher), Standby, Go. Warning und Standby nennen Abteilung und Nummer zuerst („Warning LX 24“). Das „Go“ kommt zuletzt („LX 24 GO“), weil die Crew auf „go“ sofort handelt. Deshalb benutzt niemand sonst das Wort auf dem Intercom. Techniker quittieren („Standing by“), subtile Cues werden zurückgemeldet („Rail cue 11 taken“). ([Wikipedia: Cue (theatrical)](https://en.wikipedia.org/wiki/Cue_(theatrical))) Vor Vorstellungsbeginn hat das Front-of-House das letzte Wort über den Start und meldet „house ready“. ([Univ. Idaho SM Handbook](https://www.webpages.uidaho.edu/stage_management/sm_handbook.htm))
**Problem:** Mehrere Menschen und Systeme handeln koordiniert. Der Ausführende weiß vorher, was kommt, und der Rufende weiß, dass jemand bereit ist.
**Abbildung:** (c) Ein `calls`-Protokoll über `cues`. Ein Cue hat optional `:dept`, `:warn` (Vorlaufzeit), `:standby` mit `:ack-from` (Rollen). Der Status `:warned → :standby → :acked → :go → :taken` liegt im Tick-Log. Bei Projection Painting ist das nützlich zwischen Malerin und Animator („Standby Szenenwechsel“ auf ihrem Tablet, Quittung per Stift-Geste). Für automatische Abteilungen (Device-Actors) ist `ready` die Quittung, siehe A8.
**Priorität:** wertvoll, bei Shows mit Crew unverzichtbar.

#### C2. Cue Lights
**Was:** Das Schema folgt der Ampel: Rot (dauerhaft) = Warning, Gelb oder rot blinkend = Standby, Grün = Go, aus = nichts anstehend. Einige Systeme haben eine einzelne Lampe (an = Standby, aus = Go), und manche erlauben eine Quittierung zurück. ([Wikipedia: Cue (theatrical)](https://en.wikipedia.org/wiki/Cue_(theatrical)))
**Abbildung:** (a) Device-Actor plus C1. Ein Cue-Light ist nur eine Ausgabe des Call-Status.
**Priorität:** nett.

#### C3. Cue-Nummerierung
**Was:** Nachträglich eingefügte Cues bekommen Dezimal- oder Buchstabenstellen (37.3, 51B). Lichtpulte erlauben meist eine Nachkommastelle, Show-Control-Systeme mehrere (12.46.128.39). ([Wikipedia: Cue (theatrical)](https://en.wikipedia.org/wiki/Cue_(theatrical)))
**Abbildung:** (b) `cues`: Trennung von **stabiler interner ID** (für git-Diffs, Tick-Log, Verweise, LLM-Edits) und **Anzeigenummer** (frei, sortierbar, Dezimal oder Buchstabe). Umnummerieren darf Referenzen nie brechen.
**Priorität:** wertvoll.

#### C4. Paper Tech, Cue-to-Cue, Rehearsal Reports und Notes
**Was:** Beim Paper Tech trägt der Stage Manager mit allen Designern jeden Cue ins Regiebuch ein. Cues stehen in Bleistift, weil sich ihre Position „numerous times“ ändern kann. Cue-to-Cue geht die Cues „one by one, in a sequential order“ durch, also „stop and go's“. Zu jeder Probe gibt es einen Rehearsal Report an das ganze Team. ([Univ. Idaho SM Handbook](https://www.webpages.uidaho.edu/stage_management/sm_handbook.htm))
**Problem:** Proben effizient machen, Änderungswünsche nachvollziehbar sammeln und verteilen.
**Abbildung:** (c) `notes`: Notizen sind an Tick-Log-Position, Cue-ID und Abteilung verankert, mit Status (offen/erledigt) und Zuständigkeit. Daraus entsteht automatisch der Probenbericht, und das LLM kann Notizen als Arbeitsaufträge lesen („Note 14: Fade in Cue 23 zu lang“ → Vorschlag als git-Diff). **Probe-Modi:** `:cue-to-cue` springt jeweils mit Pre-Roll vor den nächsten Cue, `:paper` simuliert die Cue-Liste ohne Ausgabe. Das Replay im Tick-Log ist der „Videomitschnitt“ der Technik.
**Priorität:** wertvoll.

#### C5. Sicherheit: Not-Halt, Totmann, sichere Zustände, Freigabe
**Was:**
- **Stop-Kategorien nach IEC 60204-1:** Kategorie 0 entfernt die Energie sofort (ungesteuertes Stillsetzen). Kategorie 1 setzt gesteuert still und trennt dann die Energie. Kategorie 2 setzt gesteuert still, die Energie bleibt. Ein Not-Halt muss Kategorie 0 oder 1 sein, nach Risikobeurteilung. Er muss alle anderen Funktionen übersteuern und selbsthaltend sein, also nur manuell rückstellbar. Die Maschine darf erst nach Entriegeln **und** Reset wieder anlaufen. Ausgelöst wird er durch eine einzige menschliche Handlung. ([Control Design: E-stop standards](https://www.controldesign.com/articles/2021/standards-and-options-for-e-stops/))
- **EN 17206 (Bühnenmaschinerie):** Sie ist „the functional safety standard for the entertainment industry“, mit „Use Case“-Ansatz und Annex D als „entertainment industry calibration“ für SILs. Not-Halt ist für alle sechs Use Cases „Highly recommended“ (Kat. 0/1 bzw. 1). Ebenso „Stop on 'Deadman' Release“. ([TÜV SÜD: EN 17206](https://www.tuvsud.com/en-us/services/functional-safety/en-17206-entertainment))
- **DGUV Vorschrift 17/18 (Durchführungsanweisungen, Regelwerk 115-002):**
  - Proben und Vorstellungen beginnen erst, wenn der Aufsichtführende die Szenenflächen freigegeben hat.
  - Für gefährliche szenische Vorgänge (z. B. Pyrotechnik) „sind Abbruch-Signale und Maßnahmen für Notfälle festzulegen“.
  - Auslösebefehle für Maschinerie müssen „gut wahrnehmbar und eindeutig“ gegeben werden.
  - Sicherheitsschalter dürfen nicht für den regulären Betrieb genutzt werden.

  ([BGN: DGUV 115-002, Abschnitt 4](https://vorschriften.bgn-branchenwissen.de/daten/dguv/115_002/4.htm))
- Dazu der MSC-Vorbehalt (B1): Steuerprotokolle signalisieren nur Absichten, sie stellen keine Sicherheit her.

**Problem:** Personenschutz bei Maschinerie, Lasern, Pyro und Strobe, und ein definierter sicherer Zustand bei Fehlern.
**Abbildung:** (c) Drei neue Konstrukte. Leitlinie: **Die Sprache ist nie die Sicherheitsfunktion**, sie respektiert sie.
1. `defsafe-state`: benannte sichere Zustände pro Ausgabe (Video schwarz oder Notbild, Laser aus, Haze aus, Audio stumm oder Durchsage, Saallicht an). Ziel von Panic, E-Stop, Supervisor-Eskalation und Verbindungsverlust.
2. `defestop`: bindet eine externe Not-Halt-Quelle (hardwareseitig sicher verdrahtet) als **Eingang** an. Die Sprache fährt dann ihren Safe State, ist selbsthaltend und verlangt einen manuellen Reset ohne automatischen Wiederanlauf. Kategorie 0/1 bestimmt, ob sofort oder über einen kurzen Fade abgeschaltet wird.
3. `defpermissive`: Freigabebedingungen (Freigabe der Szenenfläche, Laser-Schlüsselschalter, Zone frei, Deadman gedrückt), ohne die bestimmte Cues nicht feuern können. Fällt eine Freigabe während des Laufs weg, folgt eine definierte Reaktion (`:on-loss :safe-state`). Totmann-Logik (`:hold-to-run`) gibt es für Bewegungen, die Software anstößt, z. B. Motoren über einen Device-Actor.

Das Showbook dokumentiert alle Safe States und Permissives für die Abnahme.
**Priorität:** unverzichtbar.

### D. Audiokonsolen und DAWs

#### D1. Recall Safe, Focus und Recall Scope
**Was:**
- **Yamaha:** „Recall Safe affects the parameter recall commonly in all scenes“. Das ist eine globale Maske pro Kanal und Parameter. **Focus** ist pro Szene und wählt aus, was recallt wird, auf gröberer Ebene (IN, OUT, RACK, IN PATCH). „Recall Safe parameters will not recall even if Focus is applied“. Fade- und Focus-Einstellungen sind „not subject to Recall Safe“. ([Yamaha M7CL V3 Recall Safe Guide](https://ch.yamaha.com/files/download/other_assets/8/322458/m7clv3_recallsafe_guide_en.pdf), [Yamaha CL5 Manual S. 86](https://manualslib.com/manual/907139/Yamaha-Cl5.html?page=86))
- **DiGiCo:** Die *Global Recall Scope* schließt Elemente für alle Snapshots aus. Der *Individual Snapshot Recall Scope* kann nur weiter einschränken. SAFE-Schalter gelten zusätzlich. Ein Parameter ändert sich nur, wenn er im globalen Scope **und** im Snapshot-Scope liegt **und** nicht safe ist. ([DiGiCo SD Manual S. 54](https://www.manualsdir.com/manuals/460224/digico-sd-series.html?page=54))
- **Allen & Heath dLive:** Recall Filter pro Szene, globale *Scene Safes* („affecting ANY Scene recall“) und **Role Filters** bei Multi-Surface, damit die Szene eines Engineers nicht die Kanäle eines anderen verändert. ([A&H dLive: Scenes](https://support.allen-heath.com/hc/en-gb/articles/39796743431697-Scenes))

**Problem:** Ein Preset oder Cue soll nur „seinen“ Teil des Systems verändern. Bestimmte Parameter (Gain, Projektor-Keystone, Raumkalibrierung, Live-Interaktion, die Linie der Malerin) dürfen nie überschrieben werden. Mehrere Personen arbeiten am selben System.
**Abbildung:** (b) `presets`/`cues`. Die Regel lautet: **effektiv = Global-Scope ∩ Preset-Scope ∩ Aufruf-Scope − Safes − fremde Rollen-Scopes**. Pfadmuster auf unseren Parameterbaum (`:video/layer/*/opacity`, `:light/**`). Safes sind Werte (live umschaltbar, im Tick-Log), Scopes sind Struktur (git). Morph-Zeiten werden nicht „gesafet“ (Yamaha). Role Filters passen direkt zu unseren Rollen und UI-as-patch pro Person.
**Priorität:** unverzichtbar.

#### D2. Szenen-Crossfade mit Parameterklassen
**Was:** dLive: Crossfade-Zeit pro Szene bis 20 s für Input-, Mix- und DCA-Fader, Sends und Pan. „Crossfades affect the audio levels, however the faders on the Surface will move instantly to their new position.“ ([A&H dLive: Scenes](https://support.allen-heath.com/hc/en-gb/articles/39796743431697-Scenes)) Yamaha speichert Cross-Fade-Ein/Aus und -Zeit in jeder Szene. ([Yamaha M7CL Guide](https://ch.yamaha.com/files/download/other_assets/8/322458/m7clv3_recallsafe_guide_en.pdf))
**Abbildung:** (a) Werte morphen. (b) Ein `:morph`-Scope pro Preset legt fest, welche Parameter morphen und welche springen (Diskretes wie Blend-Mode oder Textur-Index springt). Die UI zeigt dabei Zielwerte sofort an. Das ist für Soft-Takeover relevant.
**Priorität:** wertvoll.

#### D3. Go/Next, Skip Go, Undo Go, Auto Store, Embedded Recall
**Was:** dLive: GO ruft die nächste (grüne) Szene. **Undo Go** stellt den Zustand vor dem letzten Recall her. **Skip Go** schützt eine Szene vor dem Aufruf per GO, sie bleibt aber per SoftKey oder MIDI erreichbar. **Auto Increment** bewegt den Next-Zeiger. **Auto Store** speichert bei jedem Recall den aktuellen Stand in die zuletzt gerufene Szene (Soundcheck). **Embedded Recall** ruft weitere Szenen mit Delay, auch auf anderen Geräten. Szenen können Custom MIDI über TCP/IP senden. ([A&H dLive: Scenes](https://support.allen-heath.com/hc/en-gb/articles/39796743431697-Scenes)) DiGiCo-Snapshots haben „Recall at“-Timecode und Durations für automatisches Weiterschalten. „The recall at time overrides any active duration time.“ ([DiGiCo SD Manual S. 55](https://www.manualsdir.com/manuals/460224/digico-sd-series.html?page=55))
**Abbildung:** (b) `cues`/`presets`:
- **Undo Go** ist bei uns trivial korrekt über den Tick-Log: den Zustand vor dem Ereignis wiederherstellen, als neues Ereignis.
- **Skip Go** wird `:skip-go true`.
- **Auto Store** wird ein Probenmodus von `presets` („Änderungen fließen ins aktive Preset“). Der Diff sollte dann als git-Commit-Vorschlag landen.

**Priorität:** wertvoll.

#### D4. DCA/VCA und Mute Groups
**Was:** Eine DCA „doesn't carry audio“. Sie „adjusts the levels of assigned channels without changing their routing“. Ein Kanal kann zugleich in einer Audio-Gruppe und einer DCA sein, und DCAs können auch Gruppen steuern. ([Church Production: DCAs vs. Groups](https://www.churchproduction.com/magazine/dcas-vs-groups-know-the-difference-mix-with-confidence/)) Yamaha CL: 16 DCA-Gruppen, die die relative Balance der Mitglieder erhalten, und 8 Mute Groups, die auf Ein- und Ausgängen gemischt wirken. ([Yamaha CL5 Manual S. 63](https://www.manualslib.com/manual/907139/Yamaha-Cl5.html?page=63)) Eine Mute Group ist ein Master-Mute für mehrere Kanäle. ([Sweetwater: Mute Group](https://www.sweetwater.com/insync/mute-group/))
**Problem:** Viele Parameter mit einem Fader steuern, ohne ihre Einzelwerte oder Presets zu verändern.
**Abbildung:** (c) **Kontrollgruppen** als eigenes Konzept, technisch aber ein Spezialfall von A15 (`:combine :mul`). Eine `defgroup` ist ein `defcontrol`, das multiplikativ (VCA) oder als logisches ODER (Mute) auf Mitglieder wirkt, mit Mehrfachmitgliedschaft und Verschachtelung. Entscheidend: Gruppenwerte überleben Preset-Recalls (sie sind separate Quellen), außer sie liegen im Scope. Das ist die Kopplung zu D1.
**Priorität:** unverzichtbar (Master-Dimmer, „alle Projektionen −50 %“, „alle Partikel-Layer stumm“).

#### D5. Automation-Modi inklusive Trim
**Was:** Pro Tools kennt folgende Modi:
- **Off:** weder schreiben noch abspielen.
- **Read:** nur abspielen.
- **Touch:** schreibt, solange der Regler berührt ist, und kehrt dann zum vorherigen Automationswert zurück.
- **Latch:** schreibt ab der ersten Bewegung bis Stop.
- **Touch/Latch:** wie Latch, aber Volume verhält sich wie Touch.
- **Write:** schreibt alle freigegebenen Parameter ab Start.
- **Trim:** „doesn't overwrite underlying automation but rather 'trims' it proportionately“.

Dazu *Write On Stop*/*Write to Selection End* und *Glide* (linearer Übergang zum aktuellen Wert). ([Pro Tools Access Guide, Kap. 19](https://ptaccess.github.io/chapter19))
**Abbildung:** (b) `defcontrol` um `:trim` (relativ auf Aufzeichnung) und `:off` erweitern, dazu „Write to end“ und „Glide“ als Editoperationen auf Aufzeichnungen. Trim ist für uns wichtig: Live-Korrektur einer aufgezeichneten Malerinnen-Bewegung („überall 10 % heller“), ohne sie zu zerstören.
**Priorität:** wertvoll.

#### D6. Launch-Quantisierung, Launch Modes, Legato
**Was:** In Ableton Live 12 hat jeder Clip eine Quantisierung (oder „Global“ aus der Control Bar). „Follow Actions circumvent global quantization but not clip quantization.“ Launch Modes:
- **Trigger:** Down startet, Up wird ignoriert.
- **Gate:** Down startet, Up stoppt.
- **Toggle:** Down startet, der nächste Down stoppt.
- **Repeat:** retriggert im Quantisierungsraster, solange gehalten.

**Legato:** Der neue Clip übernimmt die Abspielposition des vorherigen auf der Spur und bleibt so synchron, auch ohne Quantisierung. ([Ableton Live 12: Launching Clips](https://www.ableton.com/en/live-manual/12/launching-clips/))
**Problem:** Menschliche Auslösezeit und musikalisches oder visuelles Raster passen zusammen. Bei Projection Painting zum Beispiel wechselt die Animationsszene erst auf dem nächsten Takt oder Loop-Ende.
**Abbildung:** (b) `cues`/`timeline` + Takte. `:launch {:quant (bars 1) :clock …}` ist eine Eigenschaft jeder Auslösung (Cue, Cart-Pad, Preset-Recall, Struktur-Crossfade). Das Ereignis wird im Tick-Log zum **Auslösezeitpunkt** registriert und zum quantisierten Tick ausgeführt, beides wird protokolliert. Launch Modes gehören an `bindings` bzw. Cart-Pads und decken QLabs „second trigger on release“ mit ab. Legato wird `:legato true` (Phase übernehmen). Ein Quantum aus Link (B5) liefert den Default.
**Priorität:** unverzichtbar.

#### D7. Follow Actions
**Was:** Nach einem Clip wird Aktion A oder B ausgeführt, jeweils mit **Chance**. *Linked* bedeutet am Clip-Ende bzw. nach n Loops (Multiplier), *Unlinked* nach einer Follow Action Time. Aktionen sind No Action, Stop, Play Again, Previous/Next, First/Last, Any, Other (wie Any, aber ohne direkte Wiederholung) und **Jump** zu einem bestimmten Slot oder einer Szene. Scene Follow Actions haben Vorrang, und „Enable Follow Actions Globally“ schaltet alle ab, um laufende Clips „without being interrupted“ zu bearbeiten. ([Ableton Live 12: Launching Clips](https://www.ableton.com/en/live-manual/12/launching-clips/))
**Problem:** Generative, sich selbst fortsetzende Abläufe (Installationen, Wartemusik, Preshow-Loops) mit kontrolliertem Zufall.
**Abbildung:** (b) `cues`/`states`: `:follow {:after … :choose [[p action] …]}`. Der Zufall wird im Island geseedet und ist damit replaybar. Der **globale Kill-Switch** für Follow Actions bzw. alle Automatismen ist ein wichtiges Bedienelement für Proben (siehe auch Ventuz „Disable Automation“ in A18).
**Priorität:** wertvoll.

### E. Broadcast-Abläufe

#### E1. Rundown/Running Order und MOS
**Was:** MOS verbindet Newsroom-Systeme (NCS) mit Media Object Servern (Video- und Audioserver, CG, Automation, Prompter) über XML/TCP. Hierarchie: **Running Order → Story → Item → Object**. Änderungen sind relativ zu bestehenden Elementen, daher „it is absolutely critical that all messages be applied in the order they are received“. Nachrichten werden quittiert, bevor die nächste kommt. Status kommt per `roElementStat` zurück. Weicht ein MOS lokal ab, meldet er „DISCONNECTED“ und resynchronisiert per vollständiger Liste. `roReadyToAir` markiert die redaktionelle Freigabe. ([MOS Protocol 2.8.5](https://mosprotocol.com/wp-content/MOS-Protocol-Documents/MOS_Protocol_Version_2.8.5_Final.htm))
**Problem:** Inhalte (Redaktion, Kunde) ändern sich bis kurz vor und während der Sendung, und die Technik muss konsistent bleiben.
**Abbildung:** (b) Inhalte-Ebene. Unser **Publish** sollte genau diese Eigenschaften haben: geordnete, quittierte Deltas, Status pro Element zurück an das CMS, Resync bei Divergenz und ein Freigabeflag (`:ready-to-air`), ohne das Inhalte nicht live gehen. Die Hierarchie Rundown → Story → Item passt auf `cues` mit Gruppen.
**Priorität:** wertvoll (für Shows mit Kunden-CMS und Moderation).

#### E2. Preview/Program; Cue/Take/Update/Clear
**Was:** Siehe A18 (Ventuz). In Viz Mosart steht nach dem Laden das erste Element in Program und das zweite in Preview. TAKE_NEXT schaltet weiter. ([Viz Mosart: Rundown Window](https://documentation.vizrt.com/viz-mosart-users-guide/5.2/Operating_from_the_Rundown_Window.html)) Die Trennung Preview/Program ist Broadcast-Grundpraxis. Hier ist sie über Mosart belegt, die Ventuz-Seite selbst nennt keinen Preview-Kanal.
**Abbildung:** (b) Eine **Preview-/Blind-Ebene** pro Ausgabe: Der nächste Cue-Zustand wird gerendert (Multiviewer, Operator-Monitor), bevor er sichtbar wird. Zusammen mit A8 (Load) und A17 (Blind Edit) ein Konzept: `(preview cue)` rendert den Zielzustand in einen Vorschau-Output.
**Priorität:** wertvoll (bei GPU-Last ggf. als reduzierte Vorschau).

#### E3. Skip/Unskip-Stack und „Set as Next“
**Was:** In Viz Mosart entfernt SKIP NEXT das nächste Item, und das folgende wird gecuet. Übersprungene Items bilden einen **Stack** und werden in umgekehrter Reihenfolge zurückgeholt. Ist der Playhead daran vorbei, geht das nicht mehr. „Set as Next Story“ spielt erst die restlichen Items der aktuellen Story und springt dann. ([Viz Mosart: Rundown Window](https://documentation.vizrt.com/viz-mosart-users-guide/5.2/Operating_from_the_Rundown_Window.html))
**Abbildung:** (b) `cues`: Bedienaktionen `skip`/`unskip`/`set-next` als Tick-Log-Ereignisse. Sie sind reversibel, weil Ereignisse.
**Priorität:** nett.

#### E4. Primary/Secondary Events, As-run Log
**Was:** Primary Events sind die Hauptsequenz (Programme, Werbung). Secondary Events laufen parallel (Logo, Ticker, Promos, Branding). ([TV Technology: Secondary events](https://tvtechnology.com/opinions/secondary-events-become-primary-focus)) In Cinegy Air haben Secondary Events einen **Offset** (positiv oder negativ) relativ zu Start oder Ende des Primary Items. Die absolute Sendezeit wird berechnet. Events außerhalb des Item-Fensters feuern nicht. Ereignisse genau auf dem Item-Ende „may not fire“, deshalb sollen sie „at least several frames before the end“ liegen. Bereits ausgeführte Events sind nicht mehr editierbar. Jede Event-ID geht ins As-run Log. ([Cinegy Air: Secondary Events](https://open.cinegy.com/products/air/26.2/air/user-manual/handling-items/secondary-events/)) Das As-run Log ist „A record of the playout time and duration“ des tatsächlich Gesendeten. ([TFWM: Automation Definitions](https://tfwm.com/?p=2393)) Begriffe wie Hard Start/Soft Start (fester Zeitpunkt vs. Folgen) sind Branchenpraxis, waren in den abgerufenen Quellen aber nicht definiert.
**Abbildung:**
- Secondary Events: (b) `timeline`/`cues`. Ereignisse werden an Anker (`:from :start|:end` eines Cues/Clips) mit Offset gebunden statt an absolute Zeiten. Sie verschieben sich mit, wenn sich die Dauer ändert, analog zu Auto-Follow.
- As-run: (a) Der Tick-Log ist ein As-run Log. Es fehlt nur eine **Projektion** daraus („was lief wann wie lange“) als Export für Kunden-Nachweise (Werbung in Installationen, Sponsoren-Loops).
- Hard Start: (b) `schedule`/`cues` mit `:at` (fester Zeitpunkt) und einer Politik bei Kollision mit noch laufenden Cues (`:cut|:wait|:fade`).

**Priorität:** wertvoll.

#### E5. Gestufte Ersatzinhalte bei Input-Loss
**Was:** Bei AWS MediaLive gilt: „a running channel must always be encoding content.“ Fällt der Eingang aus, wird standardmäßig 1000 ms das letzte gültige Bild wiederholt, dann 1000 ms Schwarz, dann ein Slate unbegrenzt (Farbe oder Bild, z. B. „Please stand by“). Jede Stufe ist konfigurierbar oder abschaltbar. Erkannt wird der Verlust, sobald ein erwarteter Frame fehlt (bei 60 fps nach ca. 17 ms). Der Trigger für automatisches **Input-Failover** ist länger und konfigurierbar, typisch 1000 ms. Bei redundanten Pipelines empfiehlt AWS, die Ausgabe zu stoppen, damit nachgelagert umgeschaltet wird. Bei einer einzelnen Pipeline soll sie weiterlaufen. ([AWS MediaLive: Input loss](https://docs.aws.amazon.com/en_us/medialive/latest/ug/feature-input-loss.html))
**Problem:** Eine Ausgabe darf nie undefiniert sein (eingefrorener Desktop, Windows-Dialog, Testbild). Der Übergang soll gestuft sein, und das Verhalten hängt davon ab, ob ein Backup existiert.
**Abbildung:** (b) Unser `:fallback` wird eine **Kaskade mit Zeiten**: `[(hold-last 1s) (black 1s) (slate …)]`. Getrennt davon gibt es **Detektion** (Frame-Ausfall, Black, Freeze, Stille, Shader-Fehler, NaN-Texturen) und **Failover-Schwelle**. Je nach Redundanz-Topologie wird die Ausgabe gestoppt (damit der Downstream-Switcher umschaltet) oder weiterbetrieben (`:when-redundant :stop-output`).
**Priorität:** unverzichtbar.

#### E6. Redundanz: Mirror vs. N+1, Split-Brain
**Was:** „every station has a fallback.“ Redundanz ist „a complete mirror or at a lower cost an N+1 redundant system“. Wegen Dekodier-Latenzen müssen Playlists frame-genau sein. ([TV Technology: Playout automation 101](https://www.tvtechnology.com/opinions/playout-automation-101)) Viz Mosart: Wenn Main und Backup den Kontakt verlieren, „operate independently of each other“. ([Viz Mosart: Redundancy](https://documentation.vizrt.com/viz-mosart-admin-guide/5.6/Redundancy.html))
**Abbildung:** (b) Rollen-Failover. Die Topologie wird explizit: `:mirror` (1+1, Hot Standby, gleicher Tick-Log) vs. `:n+1` (ein Spare für N Rollen, wie der disguise-Understudy). Für Split-Brain gibt es eine Regel: Wer darf Ausgänge treiben? Lösung über Fencing (A20) oder einen externen Arbiter (Matrix/Switcher).
**Priorität:** wertvoll.

### F. Installationsbetrieb und Monitoring

#### F1. Watchdog-Keepalive
**Was:** Bei systemd gilt: Mit `WatchdogSec=` erwartet der Service-Manager regelmäßig `WATCHDOG=1`. Empfohlen ist ein Senden alle halbe Timeout-Periode, damit ein verspätetes Paket nicht auslöst. Fehlt die Meldung, beendet der Manager den Dienst in der Regel. ([man sd_watchdog_enabled(3)](https://man7.org/linux/man-pages/man3/sd_watchdog_enabled.3.html))
**Problem:** Erkennt **Hänger** (Deadlock, GPU-Hang, Endlosschleife), die kein Crash sind und die ein Erlang-Supervisor im selben Prozess nicht sieht.
**Abbildung:** (b) Supervisors. Wir brauchen eine **äußere** Watchdog-Ebene: Der Render-Loop meldet Lebenszeichen nur, wenn ein Frame wirklich präsentiert wurde (nicht nur, wenn der Thread lebt). Darüber liegen OS-Watchdog (systemd/Windows-Dienst) und optional der Hardware-Watchdog. Restart-Strategie und Eskalation (Neustart Island → Prozess → Rechner → Failover) gehören in die Supervisor-Deklaration.
**Priorität:** unverzichtbar.

#### F2. Health-Metriken und Remote-Sicht
**Was:**
- **WATCHOUT 7:** Pro Node gibt es Version, Lizenz, Dienste, „last seen timestamp, machine ID, hardware errors, and pixel usage“, NTP-Modus und -Offset sowie Asset-Download-Fortschritt. Remote kann man Dienste neu starten (ohne Reboot), rebooten, herunterfahren und Software verteilen. Empfohlene Routine: Versionsabgleich mit Mismatch-Warnungen, NTP-Diff „should be near zero“, CPU, Disk, Netz, RAM und GPU beobachten, und „Periodically restart a node to confirm it reconnects“. ([WATCHOUT 7: Node Management](https://docs.dataton.com/watchout-7-new/watchout/network-setup/node-management-and-maintenance.html))
- **BrightSign Control Cloud:** Echtzeit-Player-Health, SD-Karten-Health, **24-h-Netzwerk-Health-Report**, On-Demand-**Snapshots** (Screenshot des aktuellen Bildes), ein Diagnose-Webserver und „Automatically rollback to a valid network configuration“. ([BrightSign Control Cloud Datasheet](https://www.brightsign.biz/wp-content/uploads/2023/04/Control-Cloud-Datasheet.pdf?x11104))

**Abbildung:** (c) `defhealth`: deklarative Probes pro Rolle und Device (FPS, Frame-Time-Perzentile, GPU-Temperatur, VRAM, Disk, NTP- bzw. PTP-Offset, Versions-Hash, Tick-Log-Lag, Projektor-Lampenstunden via PJLink), jeweils mit Schwelle, Dauer (`:for`) und Schweregrad. Dazu **Remote-Snapshots** der Ausgaben (Thumbnails) und ein Tagesreport. Probes sind Signale (`defsignal`), die man patchen und in UI-as-patch anzeigen kann.
**Priorität:** unverzichtbar.

#### F3. Alerting: Grouping, Inhibition, Silences
**Was:** Alertmanager bietet:
- **Grouping** bündelt gleichartige Alarme zu einer Nachricht.
- **Inhibition** unterdrückt Folgealarme, wenn ein übergeordneter Alarm feuert (Cluster nicht erreichbar → keine Einzelalarme).
- **Silences** schalten Alarme per Matcher zeitweise stumm.
- **HA-Cluster** repliziert Silences und Notification-State, ohne Load Balancer.

([Prometheus Alertmanager](https://prometheus.io/docs/alerting/latest/alertmanager/))
**Problem:** Bei Ausfall eines Switches feuern sonst 40 Alarme. Wartungsarbeiten lösen Fehlalarme aus.
**Abbildung:** (c) `alerts`-Expander: Routen (wer wird wie benachrichtigt, abhängig von Rolle und Schicht), `:inhibit`-Regeln entlang der Topologie (Node down → dessen Outputs nicht einzeln melden) und **Silences, die an `schedule`-Wartungsfenster gekoppelt sind**. Alarme und Quittierungen landen im Log.
**Priorität:** wertvoll.

#### F4. Geplante Wartung: Reboots, Jobs, Konflikte
**Was:**
- **BrightSign** empfiehlt regelmäßige Reboots („will help maximize trouble-free operation“). Als Fallstrick warnt es, dass ein zu langes Zeitfenster mehrfach rebootet. ([BrightSign: Schedule Reboots](https://docs.brightsign.biz/hardware/schedule-reboots))
- **Intuiface** plant Deployment, Player-Restart, Reboot und Versionswechsel. Versionen sind immer explizit gepinnt (kein „latest“). Zeiten gelten lokal oder in UTC, das Minimum ist ein Intervall von einer Stunde, und Cron ist möglich. Bei Kollision läuft der Job mit der geringsten Frequenz, die anderen werden übersprungen. Sofort-Jobs warten auf die Reconnection, aber **verpasste geplante Termine werden nicht nachgeholt**. DST wird nicht berücksichtigt. ([Intuiface: Scheduling](https://support.intuiface.com/hc/en-us/articles/360009934340-Scheduling-remote-deployment-and-other-Player-services))

**Abbildung:** (b) `schedule` bekommt die Job-Art `:maintenance`, die nur außerhalb der Öffnungszeiten laufen darf. Dazu kommen:
- explizite `:missed :skip|:catch-up`-Politik,
- Konfliktregel,
- Versions-Pinning für Remote-Updates,
- DST-Semantik („lokale Uhrzeit“ vs. „alle 24 h“),
- Kopplung an F3-Silences und an Rollback.

**Priorität:** wertvoll.

#### F5. Offline-Vorhalt
**Was:** Xibo-Player sind „fully capable of offline playback“. „Send files in advance“ legt fest, wie weit voraus Dateien geladen werden, standardmäßig 2 Tage. Inhalte, die Internet brauchen (Streams, Webseiten), fallen aus. ([Xibo: Players without internet](https://docs.xibosignage.com/kb/media-players/media-players-without-an-internet-connection)) Medialon-Lookahead siehe A19.
**Abbildung:** (b) `schedule` + Inhalte-Ebene: Der veröffentlichte Content-Stand und der Zeitplan für N Tage sind lokal vollständig. Netzabhängige Inhalte brauchen ein `:fallback`. Das Showbook zeigt, „bis wann der Knoten autark ist“.
**Priorität:** unverzichtbar.

#### F6. Selbstheilende Fernwartung und geübte Recovery
**Was:** BrightSign kann automatisch auf eine gültige Netzkonfiguration zurückrollen (F2). WATCHOUT empfiehlt, Nodes periodisch neu zu starten, um Reconnect, Asset-Download und Wiederaufnahme zu prüfen (F2).
**Abbildung:** (a) „Remote-Updates mit Rollback“. (b) Das gilt auch für **Konfigurationsänderungen** (Netz, Display-Layout, Output-Mapping): Commit mit Bestätigungsfrist, sonst automatisches Rollback (Dead-Man für Fernwartung). Dazu ein `self-test`-Job im Wartungsfenster, der Failover und Restart wirklich durchspielt.
**Priorität:** wertvoll.

---

## 3. Top 8 für unsere Sprache

Ausgewählt nach Hebelwirkung auf Cues, Presets und Automation und nach Sicherheit und Robustheit im Live- und Dauerbetrieb. Die Syntax folgt unserem S-Expression-Stil mit Keyword-Pins. Pfade auf den Parameterbaum stehen als `:a/b/*` (eine Ebene) bzw. `:a/**` (rekursiv).

### Top 1: Recall Scopes und Safes für Presets und Cues (D1, D2, D4)
**Begründung:** Wenn Recall Safe und Scope fehlen, ist ein Preset-System im Live-Betrieb gefährlich. Ein „Morgenstimmung“-Preset darf nicht die Projektor-Kalibrierung, die Live-Linie der Malerin oder die Lautstärke eines anderen Bereichs zurücksetzen. Yamaha, DiGiCo und A&H kommen unabhängig voneinander auf dieselbe Mengenalgebra. Wir übernehmen sie exakt und ergänzen Rollen-Scopes, was zu unseren Rechten passt.
```clojure
;; global: nie durch Recall überschreibbar (Struktur, git)
(recall-scope :global
  :exclude [:projector/*/keystone :calib/** :input/*/gain])

;; Safes: live umschaltbar (Wert-Ebene, Tick-Log)
(safe! :video/layer/painting)            ; Malerinnen-Layer schützen
(unsafe! :video/layer/painting)

(presets stimmung
  :scope  [:light/** :video/layer/*/color :video/layer/*/opacity]  ; Focus
  :morph  {:default 4s :snap [:video/layer/*/blend]}                ; was springt
  (preset :morgen {...})
  (preset :nacht  {...}))

;; Aufruf kann weiter einschränken – nie erweitern
(recall stimmung :nacht :over 8s :scope [:light/front/**])
;; effektiv = global ∩ preset-scope ∩ call-scope − safes − fremde Rollen-Scopes
```
Der Compiler prüft, dass ein Aufruf-Scope den Preset-Scope nicht erweitert. Das Showbook listet aktive Safes prominent („3 Parameter gesafet“), weil vergessene Safes ein klassischer Konsolenfehler sind.

### Top 2: Tracking-Cues mit Kombinationsregeln und Kontrollgruppen (A14, A15, D4, A16)
**Begründung:** Damit werden Cues wartbar (Deltas statt Vollzustände) und Mehrquellen-Steuerung eindeutig. In deterministischen Islands ist LTP über die Tick-Reihenfolge exakt definiert, und VCA/Mute sind nur `:combine`-Varianten. Die Defaults-Kaskade wird so zur Prioritätskaskade wie in grandMA3.
```clojure
(defcontrol bg/hue        :range [0 1] :combine :ltp)
(defcontrol strobe/level  :range [0 1] :combine :htp)
(defcontrol master/dim    :range [0 1] :combine :mul :members [:video/** :light/**]) ; VCA
(defgroup   mute/fx       :combine :or :members [:video/layer/fx-*/enabled])        ; Mute Group
(defcontrol show/rate     :range [0.25 4] :default 1)                               ; Rate auf laufende Morphs

(cues main :tracking true :rate show/rate
  (cue 10   {:wash/level 0.8 :bg/hue 0.30})
  (cue 11   {:wash/level 0.2})                      ; bg/hue trackt weiter
  (cue 11.5 {:bg/hue 0.60} :cue-only true)          ; nur hier, 12 sieht wieder 0.30
  (cue 12   {:bg/hue (assert)}))                    ; getrackten Wert erzwingen, holt Ownership zurück
```
Manuelle Eingriffe bleiben, bis ein Cue den Parameter selbst bewegt (Eos-Semantik). Ein langer Morph aus Cue 10 läuft durch Cue 11 weiter, solange 11 den Parameter nicht anfasst (Move Fade).

### Top 3: Control- und Fade-Cues auf Ziel-Cues mit präziser Continue-Semantik (A1–A5, A9, E4)
**Begründung:** Das ist der Kern professioneller Cue-Listen und macht „Werte morphen, Struktur crossfadet“ als Cue-Vokabular bedienbar. QLab liefert ein erprobtes, klar abgegrenztes Vokabular. Wir übernehmen es und nutzen unsere Vorteile: Replay, Revert per Tick-Log und statische Prüfung auf „broken“.
```clojure
(cues show
  (cue 5 (start :clip/intro)
         :pre-wait 0.5s :post-wait 2s :continue :after-start)        ; Auto-Continue
  (cue 6 (fade :clip/intro {:opacity 0} :over 3s :curve :s :then :stop))
  (cue 7 (fade :layer/bg {:hue +0.1} :over 2s :relative true))       ; absolut schlägt relativ
  (cue 8 (group :mode :timeline
           (start :clip/a)
           (start :clip/b :pre-wait 1s)
           (at (anchor :clip/a :end -0.2s) (start :logo/out))))      ; Secondary Event mit Offset
  (cue 9 (start :clip/vamp :loop true)
         :retrigger :devamp                                            ; zweiter GO = Devamp
         :continue :after-end)                                         ; Auto-Follow
  (cue 10 (start :scene/finale) :exclusive {:scope :list :over 2s})) ; Fade & Stop Others

(disarm! show 7)   ; Werte-Ebene: Timing bleibt, Aktion entfällt
(revert! show 7)   ; nur die Änderungen von Cue 7 zurücknehmen (aus Tick-Log)
```

### Top 4: Launch-Quantisierung, Launch Modes und Follow Actions (D6, D7, A6, B5)
**Begründung:** Für Projection Painting und Live-Visuals ist das musikalisch-visuelle Raster entscheidend. Menschen drücken ungenau, die Show soll trotzdem auf dem Takt oder Loop-Ende wechseln. Ein gemeinsames Modell ersetzt Devamp, Cart-Pads, Gate-Verhalten und Szenen-Follow. Geseedeter Zufall hält Follow Actions replaybar.
```clojure
(defclock beat (link :quantum 4))            ; Ableton Link, Quantum = 1 Takt

(cues pads :mode :cart :grid [4 4]
  (pad :drop (start :clip/drop)
       :launch {:quant (bars 1) :clock beat :mode :gate :legato true})
  (pad :glitch (start :fx/glitch)
       :launch {:quant (beats 1/4) :mode :repeat}))

(cues ambient
  (cue :a (start :loop/a)
       :follow {:after (loops 4)
                :choose [[0.7 :next] [0.2 :other] [0.1 (jump :ambient/breakdown)]]})
  (cue :b (start :loop/b) :follow {:after (bars 8) :linked false :choose [[1.0 :next]]}))

(follow-actions! :off)   ; globaler Kill-Switch für Proben (Bedienung, Tick-Log)
```
Im Tick-Log stehen zwei Zeitpunkte: wann ausgelöst wurde und auf welchen Tick quantisiert ausgeführt wurde. Das ist wichtig für Debugging und Replay.

### Top 5: Standby/Go-Protokoll, Show-Modus und GO-Schutz (C1, A7, A11, A12, A8)
**Begründung:** Das ist Robustheit gegen menschliche Fehler, die häufigste Ausfallursache in Shows. Das Protokoll verbindet Theaterpraxis (Warn/Standby/Go mit Quittung), QLab-Schutzmechanismen (Double-GO, Key-Up, View-only in Show Mode) und unsere Vorbereitungsphase (Cue ist erst „ready“, wenn Struktur und Medien geladen sind).
```clojure
(mode! :show)   ; :rehearsal | :tech | :show — Moduswechsel im Tick-Log
(rights :in :show {:edit [:td] :operate [:sm :video-op] :content [] :view :all})

(bindings
  (go-source :pedal  (midi :note 64) :min-interval 400ms :rearm :key-up)
  (go-source :tablet (osc "/go")     :min-interval 400ms :requires :operate))

(cues main
  (cue 24 (crossfade-to :scene/sturm :over 6s)
          :dept :video
          :warn 60s                                  ; „Warning Video 24“
          :standby {:ack-from [:video-op] :cue-light :booth-video}
          :prepare :auto))                           ; Struktur vorkompilieren, Medien laden
;; Status: :loading → :ready → :warned → :standby → :acked → :go → :taken
;; GO auf nicht-:ready Cue: Warnung + konfigurierbar :block | :allow
```

### Top 6: Safe States, Panic und Not-Halt-Anbindung mit Permissives (A10, A13, C5, B1)
**Begründung:** Hier geht es um Personenschutz und Haftung. Leitlinie aus der MSC-Spezifikation und IEC 60204-1: Software signalisiert Absichten. Die Sicherheitsfunktion selbst liegt in sicher ausgelegter Hardware. Die Sprache muss aber (1) definierte sichere Zustände kennen, (2) externe Not-Halt- und Freigabe-Signale respektieren und selbsthaltend reagieren, (3) harte Grenzen hinter allen Kombinationsregeln durchsetzen und (4) Panic und Hard Stop als nicht überschreibbare Verben anbieten.
```clojure
(defsafe-state :sicher
  {:video/**     {:opacity 0}           ; oder (slate "notbild.png")
   :laser/**     :off
   :haze/**      :off
   :audio/master {:gain -inf}
   :house-light  {:level 1.0}})

(defestop buehne
  :source   (gpio :din/3 :nc)          ; Öffner, Hardware-Kreis bleibt maßgeblich
  :category 1                          ; gesteuert stillsetzen, dann aus
  :to       :sicher
  :latching true :reset :manual        ; kein automatischer Wiederanlauf
  :restart  :requires-go)

(defpermissive laser-ok
  (and (signal :laser/keyswitch) (signal :zone/audience-clear) (not (estop? buehne))))

(cues show
  (cue 40 (start :laser/tunnel) :requires laser-ok :on-loss :sicher))

(defcontrol audio/master :limit {:max -6dB} :slew 6dB/s)
(defcontrol strobe/rate  :limit {:max 3Hz})             ; Photosensitivität

;; nicht überschreibbar, in jeder Rolle verfügbar:
(panic :over 2s)   ; zweites panic während des Fades = hard-stop
(hard-stop)
```
Das Showbook erzeugt aus diesen Deklarationen eine Abnahme-Checkliste (welcher Safe State, welche Permissives, welche Grenzen), z. B. für die Freigabe durch die Aufsicht nach DGUV.

### Top 7: Fallback-Kaskaden und Failover mit Identität, Auslöse- und Restore-Politik (E5, A20, E6)
**Begründung:** Eine Ausgabe darf im Dauerbetrieb nie undefiniert sein. AWS zeigt die gestufte Degradation. disguise, PIXERA und Mosart zeigen, dass Failover-Politik vom Kontext abhängt: in der Installation automatisch, live manuell, Restore nach der Show. Unser `:fallback` und die Failover-Rollen werden dadurch präzise und prüfbar.
```clojure
(output led-wall
  :fallback [(hold-last 1s) (black 1s) (slate "standby.png")]
  :detect   {:frame-miss 50ms :black 2s :freeze 3s :nan-texture true}
  :when-redundant :stop-output)        ; Downstream-Switcher soll umschalten

(role render-a
  :topology   :n+1
  :understudy render-spare
  :takes-over [:identity :outputs :routing]
  :trigger    {:install :auto :live :manual} ; nach Modus
  :timeout    3s
  :fence      [(pjlink :beamer-1 :shutter) (matrix :sw1 :route render-spare)]
  :restore    :manual-after-show)
```

### Top 8: Health-Probes, Alerts mit Inhibition/Silences und Wartungsfenster (F1–F6)
**Begründung:** Installationen laufen Monate. WATCHOUT, BrightSign, Intuiface und Alertmanager zeigen, welche Bausteine fehlen, wenn man nur „Supervisor startet neu“ hat: äußerer Watchdog auf echte Frame-Präsentation, deklarative Probes, gebündelte und unterdrückbare Alarme, Wartungsfenster mit expliziter Politik für verpasste Jobs, Offline-Vorhalt und Selbsttests.
```clojure
(defhealth render-node
  (probe :frame-presented :heartbeat 1s :timeout 3s :on-fail (escalate :restart-island :restart-process :reboot :failover))
  (probe :fps          (< 55)  :for 10s :severity :warn)
  (probe :gpu-temp     (> 85)  :for 30s :severity :crit)
  (probe :ntp-offset   (> 2ms) :severity :warn)
  (probe :version-hash (not= (expected-version)) :severity :crit)
  (snapshot :outputs :every 5min))           ; Remote-Thumbnails

(alerts
  (route :crit [:push :sms] :to (on-call :tech))
  (route :warn [:dashboard])
  (group-by :node :site)
  (inhibit :node/down :suppresses [:fps :output/black :ntp-offset]))

(schedule wartung
  (weekly [:mon] 04:00 :window 30m
    (do (silence-alerts :for :window)
        (update! :to "v2026.11.3" :rollback :on-fail)   ; gepinnte Version
        (reboot :nodes/*)
        (self-test :failover :outputs)))
  :missed :skip                                          ; Intuiface-Semantik, explizit
  :tz :local-wallclock
  :lookahead 3d)                                         ; Plan + Inhalte offline vorhalten
```

### Knapp außerhalb der Top 8 (wertvoll)
- **Timecode-Chase-Policy mit Zustandsrekonstruktion (B4).** Bei LTC-Shows fast unverzichtbar. Unser deterministisches Vorspulen ist ein Alleinstellungsmerkmal gegenüber QLab-Lookback.
- **Blind/Preview-Ebene (A17, E2).** Editieren und Vorschau ohne Live-Wirkung.
- **Notes am Tick-Log und Probe-Modi (C4).** Für die Zusammenarbeit mit dem LLM besonders attraktiv: Probennotizen werden zu Änderungsvorschlägen als git-Diff.
- **Trim-Automation (D5)** und **Undo Go/Skip Go/Auto Store (D3).**
