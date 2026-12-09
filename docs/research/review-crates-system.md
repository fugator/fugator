# Kritische Prüfung: Rust-Crates für die System-Architektur (ohne Grafik/GPU/Video/UI)

Stand: 24.11.2026

## Methodik

- **Quellen**: crates.io-API (`/api/v1/crates/<name>` und Suche `?q=`), docs.rs (Crate-Doku, Feature-Seiten, Quelltext), GitHub-READMEs bzw. Quelldateien, Changelogs, MDN, caniuse, web-features, rust-lang RFCs, webassembly.org und docs.wasmtime.dev. Alles wurde am 24.11.2026 über WebFetch abgerufen. Direkter Zugriff per `cargo`/`curl` war aus der Sandbox gesperrt (Proxy 403). Quelltext wurde deshalb nur über die docs.rs-Quellansicht bzw. GitHub-Webansicht gelesen, nicht kompiliert. Benchmarks wurden **nicht** selbst gemessen.
- **Markierungen**:
  - **[V]** = verifiziert im Code/Doku (heute am Primärmaterial gelesen)
  - **[S]** = Sekundärquelle (Vorrecherche `rust-landscape.md` vom 23.11.2026, Blog, Drittseite, oder Schluss aus Primärmaterial, der dort nicht wörtlich steht)
  - **[U]** = unsicher (nicht geprüft, Vorwissen oder Vermutung)
- Ergebnis-Skala: **hält** / **teilweise** / **hält nicht**.

---

## 1. Übersichtstabelle

| # | Annahme | Ergebnis | Beleg | Konsequenz / Alternative |
|---|---|---|---|---|
| 1 | salsa 0.28.6 ist das Fundament für inkrementellen Typcheck | **hält**, mit Einschränkungen | 0.28.6 vom 22.11.2026 [V crates.io]. `Durability`, `Cycle` (Fixpoint), `Accumulator`, `Cancelled` [V docs.rs]. Feature `persistence` existiert, laut Changelog aber nur ein „Initial persistent caching prototype“ aus 0.24 [V]. `rayon` ist Default, das Feature `parallel` wurde in 0.25 entfernt [V]. Breaking Changes kamen in 0.25, 0.26 und 0.28, dazu ein UAF-Security-Fix in 0.28.5 [V Changelog] | Version exakt pinnen. Upgrades als eigene Aufgaben planen. HM-Inferenz pro Definition als *eine* Query rechnen (ena intern), nicht pro Unifikationsschritt. Persistenz nicht einplanen, die Engine baut sie bei Bedarf selbst |
| 2 | rowan bzw. cstree liefern ein fehlertolerantes CST | **hält** | rowan 0.17.0 stabil, 0.18.0-alpha.2 [V]. `SyntaxNode` ist `!Send`/`!Sync` [V docs.rs]. cstree: Red Nodes `Send + Sync`, String-Interning, persistente Red Trees [V docs.rs] | Bei Editor und Engine in getrennten Threads ist cstree die bessere Wahl. rowan nur, wenn ausschließlich GreenNodes zwischen Threads wandern (rust-analyzer-Muster [S]) |
| 3 | logos, chumsky, ariadne/miette passen | **hält** | Versionen laut Vorrecherche [S]. Heute nicht erneut geprüft | Keine Änderung zur Vorrecherche |
| 4 | ena für Unifikation mit Snapshots | **hält** | `UnificationTable`/`InPlaceUnificationTable`, `Snapshot` mit Commit bzw. Rollback [V docs.rs]. Doku-Abdeckung 56 % [V] | Nutzen |
| 5 | tower-lsp-server als LSP-Basis | **teilweise** | Letzte stabile Version 0.23.0 vom 07.12.2025, seit 11.09.2026 hängt 0.24.0-rc.1 [V crates.io] | Nutzbar. Alternative: `lsp-server` aus rust-analyzer (synchron) [U] |
| 6 | tree-sitter-Grammatik plus mergiraf, „nur extern“ | **teilweise** | mergiraf 0.20.0 ist **GPL-3.0-only** und hat sowohl ein lib- als auch ein bin-Target [V crates.io]. Eine neue Sprache **muss in mergiraf einkompiliert werden**: Grammatik-Crate in `Cargo.toml`, `LangProfile` in `supported_langs.rs` [V mergiraf.org] | Für unsere Sprache braucht es einen **eigenen mergiraf-Build** (Fork oder Upstream-PR). Weitergeben nur als separates GPL-Binary, nie linken. Upstream-PR anstreben |
| 7 | ractor 0.16.6: Supervision-Bäume, Restart-Strategien wie OTP | **hält nicht** (Kern) / **teilweise** (mit Zusatz-Crate) | 0.16.6 vom 06.11.2026 [V]. In der Doku steht wörtlich: „Supervision is presently left to the implementor“ [V docs.rs]. Es gibt keine one_for_one/one_for_all/rest_for_one im Kern [V]. Das Drittanbieter-Crate **ractor-supervisor 0.2.0** (02.08.2026) liefert OneForOne/OneForAll/RestForOne, `max_restarts`/`max_window`, Permanent/Transient/Temporary, DynamicSupervisor und Backoff [V docs.rs] | ractor plus ractor-supervisor nutzen oder eigene Supervisor-Schicht bauen (ractor-supervisor als Vorlage). Kameo vergleichen (Zeile 9) |
| 8 | ractor: Links/Monitors, Registry, `pg`, Timer, WASM | **hält** (mit Einschränkungen) | Registry und `pg` [V README]. `monitors` ist ein **nicht-Default**-Feature [V Features]. Timer `send_interval`, `send_after`, `exit_after` und `kill_after` [V docs.rs]. WASM: Für `wasm32-unknown-unknown` hängt ractor von `tokio_with_wasm`, `wasm-bindgen-futures` und `web-time` ab [V Cargo.toml.orig] | `monitors` explizit aktivieren. Im Browser läuft es single-threaded auf dem JS-Event-Loop [S]. Echtzeit-Verhalten im Browser nicht annehmen |
| 9 | Alternativen (kameo, actix, xtra, coerce) liegen weiter von OTP entfernt | **teilweise falsch** | **kameo 0.22.2** hat eingebaute `SupervisionStrategy` OneForOne/OneForAll/RestForOne, `RestartPolicy` Permanent/Transient/Never, Restart-Limits pro Zeitfenster, Links mit `on_link_died` und `on_panic` [V docs.rs]. Remote-Kommunikation läuft über libp2p [V]. actix, xtra und coerce wie in der Vorrecherche [S] | Bei der lokalen OTP-Semantik ist kameo **mindestens gleichwertig** zu ractor plus ractor-supervisor. Entscheidend ist das Remote-Modell: kameo bindet an libp2p, ractor_cluster ist nicht produktionsreif. Beide nur lokal nutzen, Distribution selbst bauen |
| 10 | ractor_cluster ist verwendbar | **hält nicht** (Produktion) | 0.16.6 [V crates.io]. README: „shouldn't be considered production ready, but it is relatively stable“ [V] | Nur als Vorlage für ein eigenes Distributions-Protokoll |
| 11 | quinn: unreliable Datagrams, Ordnung pro Stream | **hält** | 0.11.12 [V]. `send_datagram`: „unreliable, unordered application datagram“. Bei Stau werden ältere Datagramme verworfen, Größe ≤ ein QUIC-Paket, `max_datagram_size` mindestens etwa 1 KB [V docs.rs]. Ordnung innerhalb eines Streams, nicht über Streams hinweg (QUIC-Semantik) [S RFC 9000] | Tick-Log als *ein* geordneter Stream (oder ein Stream pro Island). Interpolationsdaten als Datagramme, maximal etwa 1 KB pro Datagramm einplanen |
| 12 | iroh 1.5: NAT-Traversal, Relays, Fernwartung über WAN | **hält**, aber mit Architekturfolgen | 1.5.0 vom 19.11.2026 [V]. Hole Punching, Relays leiten verschlüsselt weiter, DNS-Address-Lookup [V docs.rs]. **iroh baut auf `noq`/`noq-proto` 1.5 auf, nicht auf quinn** [V docs.rs Connection]. Datagram-API vorhanden, Stream-Priorität über `SendStream::set_priority` [V]. **Im Browser laufen alle Verbindungen über Relay**, ohne Hole Punching [V docs.iroh.computer] | Entweder **iroh überall** (auch LAN), oder quinn im LAN und iroh im WAN. Dann laufen zwei QUIC-Stacks parallel. Empfehlung: Transport hinter einem eigenen Trait kapseln und eigene Relays betreiben (iroh-relay) [U Self-Hosting-Details] |
| 13 | chitchat bzw. foca für Membership, Failure Detection und Presence | **hält** | chitchat 0.14.0: Scuttlebutt-Gossip, `VersionedValue` pro Knoten, `KeyChangeEvent`/`ListenerHandle`, `FailureDetectorConfig`, `ChitchatHandle` = „UDP Chitchat server“ [V docs.rs]. foca 2.0.0: SWIM mit Infection und Suspicion, I/O-agnostisch, `no_std` + alloc, beliebige Broadcast-Daten, **MPL-2.0** [V docs.rs] | chitchat für Presence-KV (UDP, tokio). foca, wenn Membership über den eigenen QUIC-Transport laufen soll |
| 14 | openraft 0.10 ist stabil, geeignet für 3 Server und Log-Einträge mit 120 Hz | **teilweise** | 0.10.0 vom 10.11. und 0.10.1 vom 19.11.2026 [V]. Doku: „Openraft API is currently unstable“, inkompatible Änderungen vor 1.0 möglich [V docs.rs/README]. Benchmark: 33.000 Writes/s bei einem Writer, 5,6 Mio./s mit Batching, ausdrücklich „NOT a real world“ [V README]. Deterministischer Simulations-Fuzzer, Jepsen (8 Nemesis-Szenarien) und turmoil-Fuzzer laufen in CI [V README]. Produktiv in Databend meta-service [V] | Der Durchsatz (120/s) ist unkritisch. Kritisch ist die **Latenz**: Commit = RTT zur Mehrheit plus fsync, gemeldet wird kein Latenzwert. Empfehlung bleibt: Raft nur für Leader/Epoche/Konfiguration, Tick-Log vom Leader streamen (mit Ack vom Standby). API-Bruch bis 1.0 einkalkulieren |
| 15 | WASM-Clients: Brücke über WebTransport, „ein Protokoll für alle Clients“ | **teilweise** | WebTransport ist seit 24.03.2026 **Baseline** (Chrome/Edge 97, Firefox 114, Safari/iOS 26.4) [V web-features]. `serverCertificateHashes`: Chrome 100, Firefox 125, Safari 26.4 [V caniuse]. Voraussetzungen laut MDN: Zertifikat < 2 Wochen gültig, ECDSA P-256, kein RSA, nur HTTPS/Secure Context [V]. **Ab Chrome 147 unterliegt WebTransport „Local Network Access“-Restriktionen** [V caniuse]. `web-transport` 0.14.1 bietet eine gemeinsame API für nativ (web-transport-quinn) und WASM, ohne Server im WASM [V docs.rs]. web-transport-quinn 0.12.1: eine Session pro QUIC-Verbindung [V] | **Ein Anwendungsprotokoll, mehrere Transporte**: (a) WebTransport für Browser *und* native Clients über web-transport-quinn, (b) WebSocket-Fallback für Netze mit UDP-Sperre (Hotels, Firmen-Proxies) [S], (c) iroh-Relay für Browser über WAN. Zertifikate alle 2 Wochen rotieren oder echte Zertifikate (ACME) nutzen. Kunden-UI vom LAN-Server selbst ausliefern, damit LNA nicht greift [S] |
| 16 | PTP mit statime | **teilweise** | statime 0.4.0 vom 13.03.2025, seitdem kein Release [V crates.io]. Den Daemon gibt es nur für Linux (`statime-linux`). Die Bibliothek verlangt, dass man Clock- und Netzwerkzugriff selbst bereitstellt [V README]. Profile und Hardware-Timestamping werden im README nicht erwähnt [V] | PTP nur auf Linux-Viewern. Für Windows/macOS gibt es keinen Rust-PTP-Pfad [U]. Pragmatisch: ntpd-rs bzw. chrony fürs OS und eine eigene Applikations-Uhr (Server-Tick plus Offset-Schätzung über QUIC-RTT) |
| 17 | NTP-Crates vorhanden | **hält** | `ntpd` (ntpd-rs) 1.9.0 vom 12.06.2026, 2.0.0-alpha vom 13.11.2026 [V]. `sntpc` 0.11.0 [V]. `rtimed` 0.16.0 (NTP+PTP-Daemon, kaum Downloads) [V] | ntpd-rs als OS-Daemon. Für Applikationszeit eigenes Protokoll |
| 18 | Ableton Link über rusty_link | **teilweise / Lizenzrisiko** | rusty_link 0.4.9 (02.04.2026) bindet Abletons C-Wrapper `abl_link` über bindgen und cmake an, **Lizenz GPL-2.0-or-later** [V docs.rs/crates.io]. Pure-Rust-Implementierungen: `ableton-link-rs` 0.1.2 (08/2025) und `ablink` 0.1.0 (08/2026, „unofficial“) [V crates.io, Reife unbekannt] | Bei Closed-Source oder Kundenauslieferung ist GPL ein Problem. Entweder kommerzielle Link-Lizenz von Ableton [U] oder Link in einen separaten GPL-Prozess auslagern, der per IPC/OSC spricht. Die Pure-Rust-Varianten vor Nutzung auf Lizenz und Protokolltreue prüfen |
| 19 | MIDI Clock | **hält** | midir überträgt Raw-Bytes [S]. Clock-Messages sind 1 Byte, die Dekodierung ist trivial [S]. `midi-msg` 0.9.0 hat System Real-Time und MTC-Quarter-Frames, das Deserialisieren der meisten Universal-SysEx ist **nicht implementiert** [V docs.rs] | Selbst parsen. midi-msg optional |
| 20 | LTC/MTC: „keine lebenden Crates“ | **hält nicht** (es gibt welche, aber unreife) | `timecode-tools` 0.1.0 (11.10.2026, MIT, ohne Abhängigkeiten): LTC aus 16-Bit-PCM, MTC Quarter/Full Frame, 24/25/30 fps, Doku-Abdeckung 33 % [V docs.rs]. `libltc-rs` 0.2.0 (08/2025): dünne Bindings an x42-libltc, **dynamisch gelinkt**, libltc ist LGPL, docs.rs-Build fehlgeschlagen [V]. Außerdem `oximedia-timecode` 0.2.1, `smpte-timecode` 0.1.1 (MTC-Codec), `st12-1` 0.8.0 (LTC-Codewort, no_std) [V crates.io] | timecode-tools evaluieren (Golden-File-Tests vorhanden [V]). Sonst libltc über libltc-rs (LGPL, dynamisch, unproblematisch) oder eigener Decoder (biphase-mark, überschaubar) |
| 21 | libm: reines Rust, bitgleich auf allen Plattformen | **hält** (unter Bedingungen) | libm 0.2.16, Default-Feature `arch` [V]. Arch-spezifisch ersetzt werden **nur** `sqrt`, `fma`, `rint`, `ceil`, `floor`, `trunc` und `fabs` (wasm32, SSE2, aarch64, ARM-VFP, LoongArch), alles korrekt gerundete IEEE-Operationen. Bei i586 ohne SSE2 gibt es x87-Pfade [V Quelltext arch/mod.rs]. RFC 3514: `+ - * / % sqrt mul_add` sind exakt IEEE 754-2008, a*b+c darf nicht zu FMA fusioniert werden, **NaN-Bits sind nicht deterministisch**, i586/x87 gilt als Target-Bug [V RFC]. Für `sin`/`exp` der std gibt es keine Garantie [V RFC, nicht abgedeckt] | Für `:exact` **nie** `f32::sin` usw. aus std nutzen, sondern libm explizit (Version exakt pinnen) oder eigene Polynome. 32-Bit-x86 ohne SSE2 ausschließen. `mul_add` nur bewusst einsetzen. NaN an Hash- und Serialisierungsgrenzen kanonisieren. Bitgleichheit mit Testvektoren in CI auf x86_64, aarch64 und wasm32 prüfen [S] |
| 22 | Fixed-Point mit `fixed` | **hält** (begrenzt) | `fixed`: FixedI8…I128, Wrapping/Saturating/Strict-Wrapper, serde. **Keine trigonometrischen Funktionen**, kein pow/log/exp, Verweis auf das Crate `cordic` [V docs.rs] | Für Zeit, Positionen und Akkumulatoren gut. Transzendente Funktionen selbst (Tabellen/CORDIC) |
| 23 | Deterministische Hasher (rustc-hash, foldhash mit festem Seed, ahash) | **hält nicht** für plattformübergreifend | **rustc-hash**: `FxHasher { hash: usize }` mit `cfg(target_pointer_width)`-abhängigem K und Rotation, liefert also **auf wasm32 andere Werte als auf x86_64** [V Quelltext]. **foldhash**: Nicht verwenden, wenn man „consistent output across versions or platforms“ erwartet [V docs.rs]. **ahash**: „different computers or … versions … may observe different hash values“, nutzt AES-Instruktionen falls vorhanden [V docs.rs] | Für `:exact` darf der Zustand **keine HashMap-Iterationsreihenfolge** enthalten. Stattdessen `BTreeMap` oder `IndexMap` mit deterministischer Einfügereihenfolge [S]. Für Content-Hashes BLAKE3 (spezifiziert) nehmen. Ein schneller fester Hash muss auf u64 spezifiziert sein (z. B. xxh3 [U]). rkyv nutzt intern eine target-unabhängige FxHash-Variante [V], das ist Vorlage, keine API |
| 24 | NaN-Kanonisierung in wasmtime und Browser | **teilweise** | wasmtime: `cranelift_nan_canonicalization` (Default aus), `relaxed_simd_deterministic` (Default aus), `wasm_relaxed_simd` (Default an, liefert je nach Host unterschiedliche Ergebnisse), Fuel deterministisch, Epochs nicht, `memory.grow` darf nichtdeterministisch scheitern [V docs.rs/docs.wasmtime.dev]. Wasm 3.0 definiert ein **optionales** „deterministic profile“ [V webassembly.org]. Dass Browser es implementieren, ist nicht belegt [V: nicht erwähnt] | Im Browser **keine** NaN-Bit-Determinismusannahme. NaN-Kanonisierung im eigenen Code (vor Hash, Vergleich, Serialisierung). Kein `relaxed-simd`-Target-Feature im WASM-Build. In wasmtime beide Flags setzen, Fuel statt Epoch, Memory fest dimensionieren |
| 25 | Praxisbeispiel rapier `enhanced-determinism` | **hält** | Plattformübergreifend identisch, wenn `enhanced-determinism` aktiv ist, IEEE 754-2008 gilt („most mainstream processors and WASM“) und Trig-Funktionen über nalgebra `ComplexField`/`RealField` laufen. `simd8` ist inkompatibel, `parallel` **ist kompatibel** (thread-unabhängig) [V rapier.rs] | Bestätigt das Muster: eigene Mathe-Traits, kein std-Trig, kein SIMD-Lane-Wechsel. Gleiche Einfügereihenfolge [V] |
| 26 | rkyv, postcard, bincode für Snapshots und Netz | **teilweise** | **bincode 3.0.0 (16.12.2025) besteht nur aus `compile_error!("https://xkcd.com/2347/")`** [V Quelltext]. Damit ist das Projekt faktisch beendet, letzte nutzbare Version 2.0.1. postcard: „documented and stable wire format“ seit 1.0, Varints [V docs.rs]. rkyv: Format-Features (Endianness, `pointer_width_*`, aligned/unaligned), Default ist Little-Endian mit 32-Bit-usize, Validierung über bytecheck, **keine Schema-Evolution** [V docs.rs] | **bincode meiden.** postcard für Tick-Log und Netz (stabiles Format). rkyv nur für flüchtige Snapshots oder Caches mit fixierten Format-Features *und* Versionsfeld. Schema-Evolution über eigene Versionierung |
| 27 | zstd | **hält** (mit Hinweis) | zstd-Version heute nicht geprüft [U]. Reiner Rust-Decoder `ruzstd` 0.9.1 (10/2026, 23 Mio. Recent Downloads) [V] | Im Browser mit ruzstd dekodieren. Den Hash **über unkomprimierte Daten** bilden, weil komprimierte Bytes zwischen zstd-Versionen abweichen können [U] |
| 28 | blake3 inkrementell, Merkle/Chunks | **hält** | blake3 1.8.7, Modul `hazmat`: `HasherExt::set_input_offset`, `finalize_non_root`, `merge_subtrees_root/_non_root`, `left_subtree_len`. Ausdrücklich „hazardous“, die Baumstruktur muss stimmen [V docs.rs] | Chunk-CAS mit verifizierbarem Teil-Download. Fertige Alternative: bao-tree bzw. iroh-blobs [U] |
| 29 | redb bzw. rusqlite als Content-Store | **hält** | redb **5.0.0** [V docs.rs]: ACID, MVCC, crash-safe, Savepoints, Multi-Process (ein oder mehrere Writer) [V]. Eine Garantie zur Formatstabilität steht nicht auf der Seite [V: fehlt]. rusqlite nicht geprüft [U] | redb für lokalen Store. Major-Versionen (5.0) bedeuten Migrationsaufwand. SQLite, wenn Ad-hoc-Abfragen nötig sind |
| 30 | subsecond für Hot-Reload | **hält** (nur Dev-Time) | Plattformen: Android, iOS-Simulator (kein Gerät), Linux, macOS, Windows, wasm32 [V]. Nur das „tip“-Crate wird gepatcht, keine Struct-Layout-Änderungen, Thread-Locals können zurückgesetzt werden, `dx serve --hotpatch` nötig, **nur aktiv mit debug_assertions** [V docs.rs] | Bestätigt: nur Entwicklung, nicht im Showbetrieb |
| 31 | stabby für stabile Plugin-ABI | **teilweise** | 72.1.16 vom 20.07.2026 [V]. **docs.rs-Build der aktuellen Version fehlgeschlagen**, letzter erfolgreicher 36.2.2 [V]. Canaries prüfen u. a. „rustc's version, the optimization level“ und lassen das Laden bei Abweichung scheitern [V]. Keine async-Traits, v-Tables ohne Supertraits, `repr(stabby)`-Enums ohne Pattern-Matching [V] | Ob stabby Plugins aus *anderen* rustc-Versionen akzeptiert, ist [U]. Die Canary-Beschreibung spricht eher dagegen. Unsere Annahme „Compiler-Kopplung entfällt“ ist also **nicht belegt**. Plan B: Plugins mit derselben Toolchain bauen (Lockfile/rust-toolchain) oder **wasmtime-Komponenten** für CPU-Plugins |
| 32 | abi_stable als Alternative | **hält nicht** (Wartung) | 0.11.3 vom 12.10.2023, seitdem kein Release [V] | Meiden |
| 33 | wasmtime als Plugin-Alternative | **hält** | Determinismus-Schalter siehe Zeile 24 [V] | Bevorzugt für sandboxed, deterministische CPU-Plugins |
| 34 | cpal, fundsp, Firewheel | **hält** | cpal-Backends (ALSA, JACK, PipeWire, Pulse, CoreAudio, Windows, ASIO, WebAudio, Android) nur aus den Abhängigkeiten abgeleitet [S]. Firewheel **0.15.0**: echtzeitsicher („no mutexes!“), DAG, Backends inklusive WebAssembly, Upstream als Bevy-Default-Audio geplant, 0 % docs.rs-Doku [V] | Firewheel nutzen, aber API-Churn durch die Bevy-Ausrichtung erwarten |
| 35 | midir plus MIDI-2.0-Crates | **teilweise** | MIDI 2.0: `midi2` 0.11.1 (UMP-Typen, 35k Downloads), `zmidi*` 0.1.0-alpha (10/2026), OS-UMP-I/O nur über `manguebyte-ump-io` 0.2.0 (57 Downloads) [V crates.io]. Ob midir UMP kann, ist nicht geprüft [U, vermutlich nein] | MIDI 2.0 bleibt Typ-Ebene. OS-I/O (CoreMIDI-UMP, ALSA-UMP, Windows MIDI Services) später selbst anbinden |
| 36 | rosc (OSC) | **hält** | laut Vorrecherche [S] | – |
| 37 | Art-Net und sACN | **hält** (klein) | `artnet_protocol` 0.4.4 (04.10.2025, etwa 10k Recent Downloads) [V]. sacn laut Vorrecherche [S] | Nutzen bzw. forken. Art-Net ist simpel |
| 38 | PJLink-Crate | **hält nicht** | Einziges Crate `pjlink` 0.2.0 vom 31.03.2019 [V] | Selbst bauen (TCP-Textprotokoll, Klasse 1/2), geringer Aufwand [S] |
| 39 | GDTF/MVR-Parser | **teilweise** | `gdtf` 0.3.0 (11.08.2026, MIT): „fairly lax parser“, DMX-Modes, Geometry, Model [V docs.rs]. Zu MVR steht dort nichts [V: fehlt]. `gdtf-share` 0.5.1 für die Share-API [V] | GDTF nutzen. MVR (ZIP + XML) selbst parsen |
| 40 | Stream Deck | **hält** | `elgato-streamdeck` 0.14.0 (18.10.2026), hidapi, **MPL-2.0**, async-Variante **nicht in `current_thread`-Runtimes** nutzbar [V docs.rs] | Nutzen (MPL ist dateibasiertes Copyleft, okay). Runtime-Konstellation beachten |
| 41 | Tablets (Druck, Neigung, hohe Rate) über winit/OS-APIs | **teilweise** | winit **0.31.0-beta.4** (24.10.2026) hat `PointerSource::TabletTool` mit `force`, `tangential_force`, `twist`, `tilt`, `angle`. Im Web teils Default-Werte [V winit-core-Quelltext 0.31.0-beta.2]. Stabil ist 0.30.13 [V]. Welche Backends die Tablet-Events liefern, ist nicht belegt [U]. `octotablet` 0.1.0 (03/2024): Wayland tablet_v2 und Windows Ink (RealTimeStylus) „Complete“, X11 „I’ll try“, macOS „help needed“, **WinTab nicht geplant** [V README] | Für hohe Abtastrate (Coalesced Points) direkt an die OS-APIs: Windows RealTimeStylus/WinTab über `windows`-Crate, Linux libinput über `input`-Crate oder Wayland tablet_v2, macOS NSEvent-Tablet [U]. octotablet als Vorlage. winit-0.31-Tablet-Events beobachten |
| 42 | ort bzw. Burn für ML | **teilweise** | `ort` 2.0.0-**rc.15** (19.10.2026), **keine stabile 2.0**, bindet ONNX Runtime 1.31 [V crates.io]. Burn laut Vorrecherche [S] | ort ist trotz RC verbreitet [U]. Die ONNX-Runtime-Binärdateien müssen pro Plattform mitgeliefert werden. Burn/CubeCL für reines Rust |
| 43 | rerun: re_*-Crates wiederverwendbar | **teilweise** | `re_chunk_store` 0.43.2 (13.11.2026). 0.42.0 erschien am 04.11. und 0.43.0 am 11.11. [V crates.io]. ARCHITECTURE.md nennt nur `re_sdk`, `re_viewer`, `rerun` usw. als „entry points for our users“, für re_* gibt es keine Stabilitätszusage [V] | re_* nur als Referenz oder exakt gepinnt. Integration über rerun-SDK und `.rrd` als externes Debug-Tool |
| 44 | evcxr | **hält** (nur Referenz) | laut Vorrecherche 0.22.0 [S] | – |
| 45 | axum plus Auth-Crates | **hält** | axum 0.8.9 (14.04.2026) [V]. `axum-login` 0.18.0 vom 20.07.2025, seither ruhig [V]. tower-sessions, openidconnect und webauthn-rs nicht geprüft [U] | axum nutzen. Auth: OIDC über openidconnect bzw. Passkeys über webauthn-rs prüfen. axum-login ist dünn und optional |
| 46 | CRDT (Loro/yrs/automerge) nötig? | **im Kern nicht nötig** | Loro 1.18.0: Text, List, MovableList, Map, Tree (movable), Version Vectors, Shallow Snapshots, UndoManager, Checkout [V docs.rs]. Bewertung siehe Abschnitt 2.10 | Kein CRDT im Show-Kern. Server-geordnete Ops plus optimistisches Rebase im Client. Loro nur für Offline- bzw. Partition-taugliche Nebendokumente |

---

## 2. Details

### 2.1 Sprach-Frontend

**salsa** [V crates.io: 0.28.6 vom 22.11.2026, davor 0.28.5 vom 24.09.2026; 0.28.3 ist yanked]
- Features [V docs.rs/features]. Default: `accumulator`, `inventory`, `macros`, `rayon`, `salsa_unstable`. Optional: `persistence` (serde + erased-serde), `shuttle`, `compact_str`, `ordermap`, `triomphe`, `detailed-trace`.
- Der Name `salsa_unstable` als Default-Feature legt nahe, dass Teile der API als instabil gelten [S, Bedeutung nicht dokumentiert].
- Changelog [V]:
  - 0.24: Persistenz-Prototyp.
  - 0.25: `parallel` entfernt, Fixpoint pro SCC, Cycle-Funktion bekommt `Cycle`-Kontext.
  - 0.26: Database-Forking entfernt, LRU per Compile-Zeit abschaltbar.
  - 0.27.1: „never-change durability“.
  - 0.28.0: `Update` ersetzt durch `SalsaValue` + `PartialEq`, Queries geben standardmäßig Referenzen zurück.
  - 0.28.5: Security-Fix (Use-after-free bei Interned Values und Cached Results).
- **Eignung für HM plus Typklassen** [S, Architekturschluss]: salsa memoisiert Funktionen über Inputs. Eine Unifikationstabelle ist dagegen veränderlicher, lokaler Zustand. Bewährt ist das Muster „eine Query pro Definition bzw. Body“: Darin läuft der komplette Inferenzlauf mit ena, das Ergebnis ist ein unveränderliches `InferenceResult`. So macht es rust-analyzer [U, nicht heute geprüft]. Typklassen-Instanzauflösung ist eine Query über das Set aller Instanzen. Bei vielen Instanzen sollte es eine interne Index-Query geben, die bei Änderung einer Instanz nur Betroffenes invalidiert. Rekursive Gruppen (wechselseitig rekursive Definitionen) brauchen SCC-Bildung *vor* der Inferenz. Salsas Fixpoint-Zyklen sind für monotone Analysen gedacht, nicht für HM-Generalisierung.
- **Durability** [V] eignet sich für Prelude und Stdlib („never-change“ seit 0.27.1).
- **Nebenläufigkeit**: `Cancelled` als Panic-Payload [V]. Schreibt der Editor neue Inputs, werden laufende Abfragen abgebrochen. Das LSP muss Cancellation fangen [S].
- **Persistenz** ist nur ein Prototyp [V Changelog: keine Einträge nach 0.24]. Nicht darauf bauen.

**rowan / cstree** [V]
- rowan: `SyntaxNode` ist `!Send`/`!Sync`. 0.18 ist noch Alpha.
- cstree: `Send + Sync`, persistente Red Trees, Interning, Bäume nicht in-place mutierbar. Zu inkrementellem Reparsing sagt die Doku nichts [V].
- Bei S-Expressions ist Reparsing einzelner Top-Level-Formen ohnehin trivial [S].

**tower-lsp-server** [V]: stabil 0.23.0 (12/2025), 0.24.0-rc.1 (09/2026). Gepflegt, aber mit langsamem Release-Takt.

**mergiraf** [V]: GPL-3.0-only, lib und bin. Sprachen müssen einkompiliert werden. Die Integration läuft also über einen eigenen Build bzw. Upstream-PR und Git als `merge.driver`, nicht über ein Plugin.

### 2.2 Actors

| Aspekt | OTP | ractor 0.16.6 | ractor + ractor-supervisor 0.2.0 | kameo 0.22.2 |
|---|---|---|---|---|
| Supervisor-Strategien | one_for_one/all, rest_for_one | **nein**, manuell in `handle_supervisor_evt` [V] | ja (alle drei) [V] | ja (alle drei) [V] |
| Restart-Intensität | MaxR/MaxT | nein | `max_restarts`/`max_window`, `reset_after` [V] | „Restart Limits … within a time window“ [V] |
| Child-Typen | permanent/transient/temporary | – | ja [V] | Permanent/Transient/Never [V] |
| Dynamic Supervisor | simple_one_for_one | – | `DynamicSupervisor` (nur OneForOne) [V] | [U] |
| Links | link/trap_exit | Supervision über Links [V README] | – | Links + `on_link_died` (Default: stoppt bei nicht-`Normal`) [V] |
| Monitors | monitor/DOWN | Feature `monitors` (nicht Default) [V] | – | [U] |
| Registry | register/whereis | `registry` [V] | – | `register`/`lookup` (auch remote) [V] |
| Prozessgruppen | pg | `ractor::pg` [V] | – | [U] (PubSub-Beispiel laut Vorrecherche [S]) |
| Timer | timer | `send_interval`/`send_after`/`exit_after`/`kill_after` [V] | – | [U] |
| WASM | – | ja, über `tokio_with_wasm` [V] | [U] | [U] |
| Verteilung | Distribution | ractor_cluster, „not production ready“, TCP [V/S] | – | libp2p [V] |

Weitere Kandidaten aus der crates.io-Suche, Reife unbekannt [V Existenz, U Qualität]: `otp-actor` 0.4.0 (23.11.2026), `lane_switchboards` 0.9.2, `datum-core` (Akka-Streams-artig auf ractor), `dactor`/`dstate`.

**Fazit**: Bei der lokalen OTP-Semantik ist kameo *ab Werk* vollständiger als ractor. ractor hat dafür `pg`, Timer im Erlang-Stil, WASM und den Meta-Einsatz [S]. Entscheidungskriterium: ractor-Muster (gen_server-State außerhalb des Actor-Structs) gegen kameo-Muster (Actor = State). Die verteilte Semantik (Links/Monitors über Knoten, `nodedown`, globale Registry) bietet keines der beiden produktionsreif. Wir bauen sie selbst.

### 2.3 Verteilung

- **quinn 0.11.12** [V]: Datagramme unreliable und unordered, ältere werden bei Stau verworfen, `send_datagram_wait` als blockierende Variante, `max_datagram_size` mindestens etwa 1 KB.
- **iroh 1.5.0** [V]:
  - Baut auf `noq` 1.5.0 auf, ein eigener QUIC-Stack von n0. Die Beschreibung nennt quinn nicht, ob es ein quinn-Fork ist, ist [U].
  - Datagramme inklusive Batch-API (`send_many_datagrams`, `read_many_datagrams`) und Stream-Prioritäten.
  - Browser-Build mit `default-features = false`, **nur Relay**, kein npm-Paket.
  - Für Node, Deno und Bun gibt es NAPI-Bindings mit Hole Punching [V docs.iroh.computer].
  - Folge: Wer iroh für WAN nutzt, sollte prüfen, ob iroh auch das LAN abdeckt. Direkte Verbindungen nach Discovery sind möglich, mDNS steht auf der docs.rs-Seite aber nicht [V: fehlt; U: separates Crate]. Dann bliebe es bei einem Stack statt quinn plus noq.
- **chitchat 0.14.0 / foca 2.0.0** [V], siehe Tabelle. foca steht unter MPL-2.0.
- **openraft 0.10.1** [V]:
  - Die API ist offiziell instabil.
  - `RaftNetwork` ist deprecated, aktuell ist `RaftNetworkV2`.
  - Membership-Varianten (Threshold/Weighted/Grid), Feature `single-threaded`.
  - Die Testinfrastruktur (Jepsen, turmoil, TLA+-Invarianten) ist ein starkes Qualitätssignal.
  - Für 3 Server geeignet [S]. Bei 120 Hz pro Eintrag einen Raft-Commit zu fahren, ist möglich, dann aber latenz- und jitterbehaftet (fsync) [S].
- **WASM-Clients** [V]: WebTransport ist überall Baseline, Safari seit 26.4. Bei `serverCertificateHashes` darf das Zertifikat höchstens 2 Wochen gelten, ECDSA P-256, `allowPooling: false`. Chrome 147+ wendet Local Network Access auf WebTransport an.
  - `web-transport` 0.14.1 abstrahiert nativ und WASM.
  - `wtransport` (Client und Server nativ, Datagramme, auf quinn 0.11) ist die Alternative [V].
  - **Bewertung der Annahme „ein Protokoll für alle Clients“**: Auf Ebene der *Anwendungsnachrichten* hält sie, auf Ebene des *Transports* nicht. Nötig sind WebTransport (Browser und native Clients), ein WebSocket-Fallback und Relay (iroh) für WAN-Browser. Der Tick-Log-Codec (postcard) und die Stream/Datagram-Abstraktion sollten transportunabhängig sein.

### 2.4 Uhrsynchronisation

- PTP: statime 0.4.0 (03/2025) ist ruhig, der Daemon läuft nur auf Linux [V].
- NTP: ntpd-rs ist aktiv (1.9.0 und 2.0-alpha) [V].
- Ableton Link: rusty_link steht unter GPL-2.0+ [V]. Pure-Rust-Varianten sind jung [V Existenz].
- LTC/MTC: Siehe Tabellenzeile 20. Die Aussage „keine lebenden Crates“ ist **falsch**, die vorhandenen Crates sind allerdings frisch (0.1.0) und klein.
- Empfehlung [S]: eigene Applikationsuhr = Server-Tick-Zähler (rational, siehe 3.) plus Offset/Drift-Schätzer auf Viewern. Externe Quellen (LTC, MTC, Link, MIDI Clock) werden als *Input-Actors* auf diese Uhr gemappt.

### 2.5 Determinismus (`:exact`)

Checkliste, abgeleitet aus [V]-Quellen:
1. Nur IEEE-Basisoperationen, std-Transzendente vermeiden. libm in fester Version oder eigene Polynome [V RFC 3514, V libm-Quelltext].
2. Keine x87-Targets (i586) [V RFC].
3. NaN-Bits nie beobachten, vor Hash, Serialisierung und `to_bits` kanonisieren [V RFC, V Wasm 3.0].
4. Kein relaxed-SIMD, SIMD-Lane-Breite fix (rapier: simd8 = eigene Determinismus-Domäne) [V rapier.rs, wasmtime].
5. Keine HashMap-Iteration im Zustand. rustc-hash, foldhash und ahash sind plattform- bzw. versionsabhängig [V].
6. Gleiche Einfüge- und Entfernreihenfolge [V rapier].
7. `const`-Auswertung kann andere NaN-Bits liefern als die Laufzeit [V RFC].
8. Parallelismus nur mit thread-unabhängiger Reduktionsreihenfolge (rapier zeigt, dass das geht) [V].
9. CI-Matrix x86_64, aarch64 und wasm32 (wasmtime *und* ein Browser-Runner) mit Golden-Hashes pro Tick [S].

### 2.6 Snapshots, Hashing, Speicher

- bincode ist beendet (3.0.0 = `compile_error!`) [V].
- postcard hat ein stabiles Wire-Format [V]. rkyv hat Format-Features, aber keine Schema-Evolution [V].
- blake3-hazmat eignet sich für Chunk-Merkle [V].
- redb ist inzwischen bei 5.0.0 [V].

### 2.7 Hot-Reload / Plugins

- subsecond ist nur Dev-Time (debug_assertions, tip-Crate) [V].
- stabby: Die Reife ist fraglich (docs.rs-Build schlägt fehl), die Canaries prüfen die rustc-Version [V]. Plugins über Compiler-Versionen hinweg sind **nicht belegt** [U].
- abi_stable ist seit 2023 ruhig [V].
- wasmtime hat vollständige Determinismus-Schalter [V].

### 2.8 Medien und I/O ohne GPU

Siehe Tabellenzeilen 34–42. Kurzfassung: Die Show-Protokolle (PJLink, MVR, MIDI-2.0-I/O, LTC) sind dünn besetzt, dort ist Eigenbau nötig. Für Tablets fehlt ein reifes Cross-Platform-Crate. winit 0.31 (Beta) bringt Tablet-Tool-Events.

### 2.9 Showbook / Replay, Web

- rerun veröffentlicht fast wöchentlich neue Minor-Versionen und macht keine Stabilitätszusage für re_* [V].
- axum 0.8.9 [V].

### 2.10 CRDT: Brauchen wir das?

Wenn der Server alle Deltas in eine Totalordnung bringt (Tick-Log), ist Konvergenz **per Konstruktion** gegeben. Ein CRDT löst ein Problem, das wir dann nicht haben [S].

Ein CRDT lohnt sich nur in drei Fällen:
1. **Offline- oder Partitionsbetrieb**: Editor (z. B. Julia zu Hause) ohne Verbindung, Merge später.
2. **Multi-Master ohne Leader**: mehrere Server nehmen gleichzeitig Änderungen an.
3. **Lokale Latenz beim Text-Tippen** in mehreren Browsern gleichzeitig.

Fall 3 löst auch optimistisches Anwenden plus Rebase auf die Server-Ordnung, wie Figma oder Replicache [U, Vorwissen].

Empfehlung:
- Show-Kern: kein CRDT.
- Ops im Client sind „pending“ und werden bei jeder Server-Bestätigung neu auf den bestätigten Zustand rebased. Konflikte entscheidet der Server mit semantischen Regeln über stabile Node-IDs.
- Loro (1.18.0, movable Tree, Shallow Snapshots [V]) nur für Dokumente, die offline bearbeitet werden: Showbook-Notizen, Setlisten. Oder als *Transportformat für Offline-Branches*, die beim Reconnect in Server-Ops übersetzt werden. Für Text-Interop mit JS ist yrs die Alternative [S].

---

## 3. Neue hilfreiche Crates (bisher nicht genannt)

| Crate | Stand | Zweck | Marke |
|---|---|---|---|
| **ractor-supervisor** | 0.2.0 (02.08.2026) | OTP-Restart-Strategien für ractor | [V] |
| **turmoil** | 0.7.2 | Deterministische Simulation verteilter Systeme (TCP/UDP-Sim, Partition, Hold/Release, Seed-RNG), von openraft genutzt | [V] |
| **madsim** | 0.2.34 | Deterministischer Simulator (net, fs, time, rand, `buggify`) | [V] |
| **shuttle** | 0.9.10 (05.11.2026) | Randomisiertes Testen von Nebenläufigkeit. salsa hat ein `shuttle`-Feature | [V] |
| **proptest** | 1.12.0 | Property-Tests (Determinismus-Invarianten, Codec-Roundtrips) | [V] |
| **insta** | 1.49.0 | Snapshot-Tests (Diagnostics, Printer, IR) | [V] |
| **tracing-opentelemetry** | 0.34.0 (23.09.2026) | Tracing nach OTel (Viewer-Latenzen, Tick-Jitter) | [V] |
| **mdns-sd** | 0.22.0 (17.11.2026) | mDNS-Service-Discovery ohne async-Runtime (Viewer finden Server im LAN) | [V] |
| **sd-notify** | 0.5.0 | systemd-Readiness und Watchdog | [V] |
| **velopack** | 1.3.39 (10/2026) | Installer und Auto-Update für Desktop-Apps | [V] |
| **web-transport** / **web-transport-quinn** / **wtransport** | 0.14.1 / 0.12.1 / – | WebTransport nativ und WASM | [V] |
| **ruzstd** | 0.9.1 | Reiner Rust-zstd-Decoder (WASM) | [V] |
| **num-rational** | 0.4.2 (max stable) | Rationale Zeit (Ticks, Frame-Raten 30000/1001) | [V] |
| **timecode-tools**, **smpte-timecode**, **st12-1** | 0.1.0 / 0.1.1 / 0.8.0 | LTC/MTC | [V] |
| **midi2** | 0.11.1 | MIDI-2.0-UMP-Typen | [V] |
| **ntpd** (ntpd-rs) | 1.9.0 | NTP/NTS-Daemon | [V] |
| **gdtf** | 0.3.0 | GDTF-Parser | [V] |
| **noq** | 1.5.0 | QUIC-Stack unter iroh | [V] |
| cargo-deny | – | **Lizenz- und Advisory-Prüfung** (GPL/LGPL/MPL-Funde unten!) | [U] |
| arbitrary + cargo-fuzz / bolero | – | Fuzzing von Parser, Codec, Tick-Replay | [U] |
| loom | – | Modell-Checking für Lock-freie Ringpuffer (Audio, Tick-Queues) | [U] |
| xxhash-rust (xxh3) | – | Schneller, spezifizierter u64-Hash für deterministische Tabellen | [U] |
| bao-tree / iroh-blobs / iroh-gossip | – | Verifiziertes Chunk-Streaming bzw. Gossip auf iroh. iroh-gossip läuft laut iroh-Doku im Browser | [U] / [V Gossip-Browser-Hinweis] |
| hdrhistogram | – | Latenz- und Jitter-Histogramme | [U] |
| tokio-console | – | Laufzeit-Introspektion von Tasks/Actors | [U] |
| `input` (libinput-Bindings) | – | Linux-Tablet-Events mit voller Rate | [U] |
| otp-actor, lane_switchboards | 0.4.0 / 0.9.2 | Weitere OTP-artige Frameworks, Reife unbekannt | [V Existenz] |

---

## 4. Größte Risiken

1. **Determinismus `:exact` über x86, ARM und WASM**: Kein Crate liefert das fertig. Die Fallen sind belegt: Hasher sind plattformabhängig (rustc-hash usize, foldhash und ahash ausdrücklich nicht stabil), NaN-Bits sind nichtdeterministisch (Rust RFC 3514, Wasm). Das deterministische Wasm-Profil ist optional und in Browsern nicht belegt. std-Transzendente sind ungarantiert. Gegenmaßnahme: Determinismus-Lint bzw. Typ-Ebene (eigene `ExactF32`-Typen ohne std-Math), Golden-Hash-CI auf drei Architekturen plus Browser.
2. **Verteilte OTP-Semantik ist Eigenbau.** ractor hat im Kern keine Restart-Strategien, ractor_cluster ist nicht produktionsreif, kameo ist an libp2p gebunden. Links, Monitors und Registry über Knoten hinweg, `nodedown` und Split-Brain-Regeln liegen vollständig bei uns.
3. **Fragmentierter Transport**: quinn (LAN) gegen noq (iroh) gegen WebTransport (Browser) gegen WebSocket-Fallback. Dazu kommen Zertifikatsrotation (≤ 14 Tage bei Hash-Pinning), Chrome Local Network Access und Relay-only im Browser über iroh. Ohne eine saubere Transport-Abstraktion entstehen mehrere Protokoll-Dialekte.
4. **openraft vor 1.0**: Die API ist offiziell instabil, Latenzwerte fehlen. Eine falsche Grenze (Tick-Log *durch* Raft) würde Jitter in den 120-Hz-Takt bringen.
5. **Lizenzen**: rusty_link (GPL-2.0+), mergiraf (GPL-3.0, Sprache muss einkompiliert werden), libltc (LGPL, dynamisch), foca und elgato-streamdeck (MPL-2.0), stabby (EPL-2.0 OR Apache). Ohne cargo-deny-Policy ist eine versehentliche GPL-Kontamination wahrscheinlich.
6. **Plugin-ABI**: stabby hat einen fehlschlagenden docs.rs-Build, die Canaries prüfen die rustc-Version, Cross-Compiler-Plugins sind unbelegt. abi_stable ist seit 2023 ruhig. Fallback: gleiche Toolchain erzwingen oder wasmtime-Komponenten.
7. **Dünne Show-Protokoll-Landschaft**: PJLink (2019), MVR (fehlt), MIDI-2.0-OS-I/O (Alpha), LTC (0.1.0-Crates), PTP (statime ruhig, nur Linux), Ableton Link (GPL). Das ist Eigenbau-Aufwand, der in Planungen oft fehlt.
8. **Churn im Frontend und Tooling**: salsa bricht etwa alle 1–2 Minor-Versionen und hatte gerade einen UAF-Fix. Die Persistenz ist ein Prototyp. rerun bringt fast wöchentlich Minor-Versionen. Firewheel richtet sich auf Bevy aus. bincode ist beendet.
9. **Tablet-Eingabe mit hoher Rate**: Es gibt kein reifes Cross-Platform-Crate. winit-Tablet-Events gibt es nur in der 0.31-Beta, octotablet ist seit 2024 ruhig und ohne WinTab und macOS. Gerade für Projection Painting ist das ein Kernpfad, also früh einen OS-nahen Prototyp bauen.

---

## Quellen (Auswahl, alle am 24.11.2026 abgerufen)

- crates.io-API: salsa, ractor (+ Suche `ractor`), iroh, openraft, statime, ntpd, bincode, stabby, abi_stable, ort, axum, axum-login, re_chunk_store, winit, octotablet, noq, mergiraf, tower-lsp-server, artnet_protocol, ruzstd, mdns-sd, sd-notify, velopack, tracing-opentelemetry, proptest, insta, num-rational, shuttle. Suchen: `ltc`, `timecode`, `ntp`, `ableton link`, `midi 2.0 ump`, `pjlink`, `gdtf`, `stream deck`, `art-net`
- docs.rs: salsa (+features), ractor (+features, time, Cargo.toml.orig 0.16.6), ractor-supervisor, kameo (supervision, Actor), quinn Connection, iroh (+endpoint::Connection), openraft, chitchat, foca, web-transport, web-transport-quinn, wtransport, timecode-tools, libltc-rs, rusty_link, libm (+features, Quelltext), foldhash, rustc-hash (Quelltext), ahash, rkyv, postcard, bincode 3.0.0 (Quelltext), blake3 hazmat, redb, subsecond, stabby, cpal, firewheel, fixed, elgato-streamdeck, gdtf, midi-msg, loro, rowan SyntaxNode, cstree, ena, re_chunk_store, turmoil, madsim, winit-core 0.31.0-beta.2 event.rs, wasmtime Config
- GitHub: slawlor/ractor README, databendlabs/openraft README, pendulum-project/statime README, rust-lang/compiler-builtins libm README und `src/math/arch/mod.rs`, BillyDM/Firewheel README, Fuzzyzilla/octotablet README, rerun-io/rerun ARCHITECTURE.md, salsa-rs/salsa CHANGELOG.md
- Weitere: rust-lang.github.io/rfcs/3514-float-semantics, webassembly.org/news/2025-09-17-wasm-3.0, docs.wasmtime.dev/examples-deterministic-wasm-execution, rapier.rs/docs/user_guides/rust/determinism, docs.iroh.computer/deployment/wasm-browser-support, mergiraf.org/adding-a-language, web-platform-dx web-features (webtransport), caniuse (WebTransport LNA, serverCertificateHashes), MDN WebTransport()
