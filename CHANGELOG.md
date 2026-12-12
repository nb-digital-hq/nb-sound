# Changelog

All notable changes to NB Sound are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-11

First release of NB Sound.

### Added

- Player with its own audio engine: gapless playback, EBU R128 loudness levelling, a ten-band equalizer with 18
  presets, the waveform as the progress bar, an expanded view with synchronized lyrics, full screen, a queue of
  thousands of songs, a mini player and system controls (MPRIS, the Windows media panel and the macOS Control
  Center).
- Library for MP3, FLAC, M4A, OGG Vorbis and WAV: imports, identifies (AcoustID, MusicBrainz, iTunes), tags and
  organizes into the music folder without ever converting formats, completes covers, lyrics and artist images, sets
  duplicates aside and watches the folder. Anything uncertain waits in To review, grouped by reason.
- Manual playlists, rule-based smart playlists and playlists made for you, which follow the interface language.
- Your music: musical identity, activity, tops and a local listening summary exportable as a card.
- Private DJ: a mixed session from a sentence in Spanish, English or Portuguese. It enters and leaves on each song's
  phrases, avoids cutting a sung phrase, chooses among six techniques according to the moment of the session
  (including long mixes with synchronized beats) and stores its performance so it always sounds the same. Saved as a
  playlist, a session is a protected performance that reaches the phone with its mixes and repairs itself if one of
  its songs is deleted.
- DJ Mashups: an automatic composer that builds new pieces from fragments of your songs, at the same tempo and in
  compatible keys. It chooses which songs and how each one enters (vocals over another beat, original mix, bass swap
  or a cut on a section change), respects vocal pauses and the two-bar clave, preserves formants when transposing,
  plans the form of the piece (intro, hook, break, climax, resolution) and returns to its motifs. Reproducible by
  seed and exportable to WAV; it resumes after a crash, can be renamed and is added to the library as a DJ MashUps
  song with its cover and composed lyrics.
- Tempo detection that does not fall into the 4/3 trap of salsa and knows when it is unsure, shared by the library
  and both DJs.
- Karaoke for any song, separating the vocals on the computer; FLAC instrumentals shared with the mashups. Karaoke
  has three states (off, this song, always) and its own settings for songs without an instrumental.
- Word-by-word lyrics generated on the computer with Whisper (Tiny, Base, Small, Medium and Large v3 Turbo models),
  from the song's own audio: the playing word is highlighted and clicking a word jumps to it. A Lyrics console
  prepares, refines, corrects and queues lyrics, and accepts pasted lyrics in plain text or LRC, whose text is always
  kept when they are synchronized.
- Safe mode: a deterministic, local filter that silences, attenuates, beeps or plays the instrumental over the words
  of the chosen categories, with singular and plural forms, optional mild words, twelve regional slang packs, your
  own words and exceptions, and the option to hide covered words in the lyrics view. It has the same three states as
  karaoke and a policy for songs whose lyrics are not prepared yet.
- Blind, a game to rediscover the library by cover or by sound.
- NB Sound Mobile: sync of library, playlists, lyrics (including word timings and Safe mode masks) and instrumentals
  over the local network, and remote control, with protocol `1`. The phone applies karaoke and Safe mode with the
  same three states using what the computer prepared.
- Copy to a card or USB drive, and Party mode so guests can suggest songs from their browser.
- Add-ons installed with one click: karaoke, music analysis, DJ requests in your own words, the Whisper lyrics models
  and GPU acceleration (Linux with NVIDIA).
- Suite shell shared with NB Books, NB SelfCare and NB Hub: collapsible sidebar, 100 themes, Tonal, Soft and
  Crisp design languages, five typefaces, six sizes and Spanish, English and Portuguese with instant switching.
- Integration with NB Hub: shared backup frequency, persistent authorization, managed installation and a signed
  catalog.
- NB Hub stays running in the background while NB Sound is open and is restarted if it stops, unless it was
  closed from its own menu. Without NB Hub installed, NB Sound works on its own.
- A single network gate with a master switch and consent per service; secrets in the system keyring; no telemetry.
- Backup to a single file, with automatic backups.
- Linux packages (`.deb`, `.rpm`, `.tar.gz` and AppImage), verified on real hardware. Packages **untested on real
  hardware** for Windows (`-setup.exe` and `.msi`) and macOS on Apple Silicon (`.dmg`); they carry no Microsoft or
  Apple signature, so Windows shows the SmartScreen warning and macOS asks you to authorize the app when you open it.
  All are signed for the updater and listed in a `SHA256SUMS` file signed with Ed25519.
