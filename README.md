# MediaPlayer

Ein neuer MediaPlayer in Rust für Windows x64 und Linux x64.

## Aktueller Stand

- Dunkles Grunddesign mit ein- und ausblendbarer Playlist-Seitenleiste
- Eigenes Anwendungsicon für Fenster, Taskleiste und Explorer
- Wiedergabe von Audio- und Videodateien über libmpv
- Eingebettete Cover von Audiodateien in Originalgröße sowie MP3-Tags (Titel, Interpret, Album, Jahr, Genre, Track, Disc, Komponist)
- DVD-Wiedergabe (ISO-Datei und optisches Laufwerk) mit Titel-, Kapitel-, Audio- und Untertitelauswahl
- Audio-CD-Wiedergabe direkt vom optischen Laufwerk inklusive Trackliste und Track-Navigation
  - **Audio-CD-Auslesen**: eigenes Fenster "Audio-CD auslesen" – Erkennung der Audio-CD, CD-Text (Interpret, Album, Track), Trackliste mit Auswahlmöglichkeiten, Bitratenauswahl (192/256/320 kbit/s), Zielordnerauswahl, **CD auslesen**-Schaltfläche, Fortschrittsanzeige, Abbrechen.
  - Windows: Wiedergabe über die Windows-MCI-Schnittstelle (kein libcdio erforderlich)
  - Linux/macOS: Wiedergabe über `cdda://`; libmpv muss dafür mit libcdio-Unterstützung (cdda://).
- Explorer-Integration unter Windows (in den Einstellungen getrennt ein-/ausschaltbar):
  - **„Öffnen mit“**: MediaPlayer wird für die unterstützten Dateiendungen im Explorer-Menü „Öffnen mit“ angeboten.
  - **Standardplayer**: MediaPlayer wird als Standard-App für Mediendateien (außer ISO) eingetragen. Die bisherigen Zuordnungen werden gesichert und beim Abschalten wiederhergestellt.
  - Die Einträge liegen ausschließlich unter `HKEY_CURRENT_USER\Software\Classes` (keine Administratorrechte nötig).
  - Windows 10/11 speichert die Standard-App je Dateiendung in `UserChoice` und verlangt für eine Änderung eine Bestätigung. Kennt Windows bereits eine andere Standard-App, öffnet die Schaltfläche **Windows-Standard-Apps öffnen…** die passende Einstellungsseite.
  - Dateien, die per „Öffnen mit“, als Standardplayer oder über eine Verknüpfung übergeben werden, startet der MediaPlayer direkt aus der Kommandozeile.

Die Explorer-Integration verwendet `rust-core-explorer` aus dem benachbarten
Repository `../rust-core`. Beide Repositories müssen für den lokalen Build
nebeneinander liegen.

## Voraussetzungen

- Rust (stable) mit Cargo
- Für Linux gegebenenfalls die Systembibliotheken, die eframe/winit/wgpu benötigen
- Für Audio-CDs unter Linux/macOS: libmpv mit libcdio-Unterstützung

## Starten

```bash
cargo run
```

## Geplante nächste Schritte

1. GUI-Grundgerüst prüfen und stabilisieren
2. mpv-Engine integrieren
3. MP3-Wiedergabe
4. MP4-Videoausgabe
5. Playlist und Dateiauswahl
6. Vollbild und weitere Bedienfunktionen
