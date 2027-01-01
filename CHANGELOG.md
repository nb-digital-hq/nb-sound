# Changelog

All notable changes to NB Sound are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.1.3] - 2027-01-01

### Changed

- Recognizing songs by their sound is now connected with a button: press Connect in Settings, Privacy and approve it in
  your browser. There is no key to request or paste.

### Removed

- Deezer is no longer used for artist images and covers: its terms do not allow the use NB Sound makes of them. The other
  image sources stay, and so do the images you already have and the rest of your privacy settings.

### Fixed

- Songs with an ISRC, the code that identifies a recording, are recognized. NB Sound asked MusicBrainz for them in a way it
  always rejected, and they ended in "To review".
- Songs downloaded from YouTube are recognized: the channel, such as "ArtistVEVO" or "Artist - Topic", is no longer taken
  for the artist.
- A song released on several albums is no longer treated as a doubt when its length matches, and the studio version is
  preferred over concerts, remixes and various-artists compilations unless the file says otherwise.
- Songs reach "To review" less often when MusicBrainz is busy: NB Sound now asks again at the pace it requests, instead of
  waiting longer each time and giving up.
- Recognizing songs by their sound works again. Since January 1, 2027, AcoustID also requires a key for each person, and
  rejected every request. If you had saved a key, connect your account once.
- Songs without a title or an artist are recognized by their sound. NB Sound set them aside before looking at what AcoustID
  had answered. When only one person backs the answer, the song waits in "To review" for your confirmation.
- "To review" says when songs are not being recognized by their sound, instead of failing without notice.

### Security

- Updated `zbus`, used to talk to the Linux desktop (RUSTSEC-2026-0752).

## [1.1.2] - 2026-12-31

### Fixed

- Every destination in the sidebar stays in view in a short window or with a larger interface: “To review” and
  “Settings” were cut off and needed scrolling.

## [1.1.1] - 2026-12-30

### Changed

- The announcers read Spanish, English and Portuguese better: names and words from other languages, numbers and their
  agreement, and pauses that follow the sentence.
- Updating from Settings, About shows how much has been downloaded.

### Fixed

- The number of a deleted song, album, artist or playlist is never given to another one. A phone that had the old song
  downloaded could play it under the title and cover of the new one.
- On Windows, no console window flashes while songs are identified, and updating closes the audio, the models and the
  link with NB Hub before the installer starts.
- On computers with less than 12 GB of memory, karaoke, lyrics by word, translation and voice detection take turns
  instead of loading their models at the same time, which could leave the computer without memory.
- The "Who sings?" panel opens without a stutter in large libraries.
- The first screen in English and Portuguese no longer shows part of its text in Spanish. The same happened in “Who sings?”,
  in the Studio’s Versions and when editing a bar.
- On Home, the album of the day is no longer cut off in a small window or with large text.
- In Concert, a wide-brimmed hat seen at an angle is drawn as a hat and not as a cap, also for the artists already seen.

### Security

- Updated `zbus`, `zvariant` and `curve25519-dalek`, which had published vulnerabilities.

## [1.1.0] - 2026-12-27

### Added

- Studio, a new destination in the sidebar with three parts, all on the computer and only for what NB Sound plays:
  - Audio: ten ready-made sounds and your own, a 32-band parametric equalizer with a draggable curve over the live
    spectrum, bass, clarity, punch, width, headphone space, rooms and vintage character, with a true-peak limiter,
    loudness and peak meters, headphone correction files and a switch between the enhanced and the original sound at
    matched volume. A sound can be applied automatically for each genre and for each output (headphones, speakers),
    which can be set up even while it is not connected.
  - Versions: slowed + reverb, nightcore, 8D, a cappella, instrumental, single tracks, from the stadium, old radio,
    vinyl, from the next room, lo-fi and intimate. Each one lands in the library with its cover and its lyrics
    retimed, for one song or for a whole album or playlist. The original never changes.
    A version is created once and always from the original song. Your versions are grouped by song, like an album, and
    a switch shows them across the app or only in Studio.
  - Editor: volume, pan, mute, solo and effects for voice, drums, bass and instruments; cut, repeat, remove and reorder
    parts, split by sections, a short version, tempo and pitch, fades and unlimited undo, heard live while editing, with
    its own bar in place of the playback bar. Save to the library, save as a style or export to FLAC, WAV or Opus. Mashups open in it too.
- Credits for songs and albums: artists, vocals, instruments, songwriting, production and more, read from the file tags
  and MusicBrainz in the background. Anything can be corrected and stays as you left it.
- Who sings each line, for songs with two or more credited singers: an optional 28 MB add-on tells the voices apart on
  the computer, in the background. Each voice gets its name by comparing it with your other songs by the credited singers,
  including the ones you corrected; without any, the name is a guess. Nothing about how anyone sounds is stored, and names can be
  changed voice by voice or line by line. Its own console, next to Lyrics and Karaoke, does it for a song, your favorites, a playlist or the whole library, and
  the lyrics can be colored by who sings in every view. Songs with karaoke ready are done without separating them
  again, and have their own button.
- Musician mode, a new destination in the sidebar: the chords, score and tablature of any song in the library,
  computed on the computer.
  - Chords over the lyrics or by bars, with diagrams for guitar, ukulele and piano, capo and transposition. The
    doubtful ones are marked and any of them can be fixed, once or everywhere it appears.
  - Score for voice (with its lyrics), accompaniment, bass and drums, and tablature for guitar, ukulele and bass. Any
    bar can be corrected, as well as the meter, where bars start and how the tempo is counted.
  - The sheet can follow the music or stay still, on the paper color of your choice (white, cream, gray, night or the
    theme's).
  - Practice bar: 25 to 150 % speed, metronome on the recording's real beats and up to 200 % volume, count-in, loops by section or bars and
    muting the part you play.
  - Export to PDF, MusicXML, MIDI and text. Whole albums and playlists can be prepared in the background.
- Concert, a new destination in the sidebar: any artist in the library plays live with a band, and two to
  five artists make a festival with its own schedule.
  - Two views, chosen when the concert is created: 2D, a light pixel world where each artist is drawn from the features
    in their photo, and 3D (experimental), a venue in depth with characters from a gallery.
  - The setlist follows an arc (opener, ballad, closer, encore) and can be reordered. Club, theater and stadium, each
    with its own stage and acoustics.
  - The musicians follow the actual recording: sticks land on the real drum hits, the singer mouths the real voice,
    lights, lasers and fire answer to the structure of the song. The big screen shows the lyrics word by word.
  - A synthesized crowd that claps like people in a room, sings along, raises lights in the ballads and asks for one more song.
  - Songs with several singers bring up to four of them on stage, each singing their own part, while the camera, the
    spotlight and the crowd follow whoever is singing.
  - Every artist gets a suggested band. In 3D it is picked from a gallery of forty made-up people with real proportions, clothes and
    faces. They move with motion-captured dancing, walking and gestures kept on the beat, their hands reach the strings,
    keys and drums, and their faces sing. Choose who plays what and change skin, hair, clothes and instrument colours.
  - Singers and guests take after a photo that shows their face: skin tone, hair, beard, glasses, headwear and clothes. Several
    photos, from the library and looked up by name, are compared so that a single odd one doesn't decide. Photos are
    read on the computer and never uploaded.
  - In 3D, light bloom, floor reflections and shadows, with a quality that adjusts itself to keep the picture smooth.
  - Six cameras (smooth, cinematic, artist, wide, lyrics and free) and full screen. The next concert can be set up and
    prepared while one is playing. Computers
    without 3D use the 2D view.
  - In Party mode, guests' phones become lights in the crowd, in time with the song.
  - Lengths come from the music you have, up to every song of the chosen artists, and the stage can be drawn at random.
  - A host opens the night, introduces artists and songs, calls the encore and says goodbye, with different words every time.
  - When it is known who sings, each line on the big screen takes the color of its singer and the side screens of the
    stadium show their name.
  - The crowd listens to each song the way it deserves: it jumps and sings with the lively ones, raises lights in the
    intimate ones, and stays silent through a choir or a classical piece, with the applause at the end.
  - Only the instruments that sound are on stage: no drummer in a song without drums, and a choir when there are only
    voices.
- «See in the library» in Karaoke, Lyrics, Translation and «Who sings?»: the library filters the songs that already have it.
- Party karaoke duets follow the recording when it is known who sings and there are two voices.
- Hosts with Spanish and Portuguese voices pronounce English names (artists, songs and the suite) as in English.
- Search by lyrics: type a line you remember and get the songs that say it, with the line highlighted, and play from
  that exact second. An optional add-on finds songs by what they are about even if they use other words («a goodbye»,
  «the sea»), across languages, and groups the library into fourteen themes that can be played, saved as a playlist or
  turned into a station. Filters by theme, mood, energy, language and decade combine. Lyrics are read on the computer.
- Search has tabs: All, Songs, Artists, Albums, Playlists, Lyrics and Themes.
- The remote control state tells NB Sound Mobile what is playing on the PC (normal, own station, live radio,
  Private DJ, DJ MashUps or Blind Test) and its name, so the phone adapts its player to it. A mashup arrives with
  its library song and assigned cover. The phone can tune one of your stations on the PC and leave it: the PC
  plays it as real radio, with its clock, sound colour and host. A Private DJ performance moved from the phone
  plays its session on the PC from the same song and second, with its live mixes, and the state says where the
  session is so the phone can take it back.
- Radio, a new destination in the sidebar: stations made from your own music that play like real radio. A
  deterministic virtual clock decides what plays at every second, so tuning in joins a song halfway through and two
  computers with the same library hear the same thing at the same time, without any server. Automatic stations by
  genre, era, energy, calm, favorites and rediscovery, optional programming by time of day, a horizontal dial with
  each station's shape and color, an optional dial-sweep static effect, an acoustic color per station (warm,
  broadcast, vinyl), the «On air» view with a full-screen ambient mode, «What just played?» and a daily rediscovery
  capsule.
- «Turn into a station» on playlists and artists with at least 20 songs.
- Your stations can be shown as a list or as a tuner: an FM scale with a needle and an endless knob. In the tuner
  something always plays: the station under the needle or, between stations, static that clears as you approach
  one; close to a station the needle locks onto it. Stop/Resume and a «Static sound» Yes/No switch sit next to the
  selector. Stations follow the American FM plan (odd tenths from 88.1 to 107.9 MHz, at least 0.6 MHz apart when
  they fit, never on 10.6/10.8 MHz image pairs) and the tuner receives like real FM: clean at the centre, static
  towards the edge of the channel and nothing beyond ±0.1 MHz.
- NB Digital suite integration (NB Hub 1.1 contract): NB Sound publishes what is playing to the NB Hub dashboard,
  accepts play/pause, next, previous, seek and open from it, answers NB Spotlight searches with your songs and keeps
  NB Hub Mobile and NB Sound Mobile Connect from applying the same press twice. Devices link through NB Hub's single
  NB Mesh QR. Settings › NB Hub shows the compiled modules and requested permissions.
- Automatic backups encrypted with the Sovereign Key as `.nbbackup` (removable `suite-copias` module); restore
  accepts them. NB Sound prefers the per-app backup key served by NB Hub (no recovery phrase needed) and keeps
  the typed phrase as a manual fallback.
- NB Spotlight results and the dashboard «open» action use `nb-sound://` links; the dashboard snapshot is refreshed
  every 5 minutes so NB Hub's media keys keep reaching NB Sound.
- Add-ons, Whisper models and host voices live in the suite's single model store; existing ones move there only when
  you ask, at the next restart, without overwriting anything.
- Features with other NB apps, all off by default and disabled with an explanation when the other app is missing:
  playlists for NB SelfCare workout, breathing and break sessions, listening minutes for an NB SelfCare habit,
  reading music for NB Books and host spots with your NB Books and NB SelfCare progress.
- NB Sound Mobile: the party link in the remote state (`fiesta_url`), the computer's stations resolved for the
  phone's clock (`/api/v1/radio/stations`, including energy, calm and time-of-day programming) and bilingual lyrics
  (romanization and the translation made on the computer).
- Party guests can follow the lyrics of any song with synchronized lyrics, not only those timed on the computer, and
  each line fills in as it is sung.
- Private DJ performances tell the phone where each song is inside the mix (`mapa`), so NB Sound Mobile can follow
  its lyrics; saved performances are prepared again once, in the background.
- Live radio: AM/FM and web stations from the open Radio Browser directory, with search by name, country and band,
  favorites and saved song titles. Off by default; it needs two network services enabled in Privacy and every
  station address passes the single network gate.
- Radio hosts with local speech synthesis: 17 downloadable voices in Spanish, English and Portuguese, all with
  licenses that allow commercial use; one to three hosts per station, five personalities, how often they talk
  (off, little, normal, a lot), optional talking over song intros without covering the vocals, music ducking,
  the time, anniversaries from your own listening and spots that only mention NB Digital suite apps. A short host
  intro and outro for Private DJ sessions.
- Nine new ways to view lyrics besides the classic one: extreme emphasis, single line, progressive word-by-word
  karaoke, fixed double line, stage mode with a 3·2·1 count-in, teleprompter, bilingual (a translation made on the
  computer, or the romanization of Cyrillic, Greek, kana and hangul), pulse (follows the beat and the energy of each section)
  and no lyrics. Lyrics synced by line fall back to the whole line.
- Lyrics translation console: pick the translator and the language, and translate a song, your favorites, a playlist or the
  whole library in the background. Each song keeps every language you translate it to, and the bilingual view switches
  between them.
- Search a verse and jump to it; lyric cards exported as PNG images.
- Karaoke practice: pitch shift by semitones without changing tempo and seamless loop of a song section.
- Smart sleep timer: after some minutes, at the end of the song or after the chorus, with a gentle fade.
- Party mode: karaoke turns with a color per participant, duets with a choir battle, live lyrics with the singer's
  color, applause meter and reactions, dedications read by the host, multiplayer Blind test with a scoreboard, and a
  redesigned guest page.
- Talk to your library: questions and requests in natural language («which salsa songs do I rarely play?», «something
  more upbeat from the same year as this one», «an arc that starts slow and peaks in 20 minutes»).

### Changed

- The ten-band equalizer moved from Settings to Studio, with its presets and saved values. It and Studio's sound
  enhancement are used one at a time: while one is on, the other is locked until you turn it off.
- Party mode allows up to 150 requests per minute per address (was 30) for live lyrics and reactions.

### Fixed

- Opening **On air** from the radio bar no longer blocks the menu: every link in the app stopped responding, even after
  restarting it.
- Songs, albums and artists without a picture show an icon in the theme's colors instead of a broken image, and unknown
  artists no longer get somebody else's photo.
- Song lists no longer cut off the covers and artist names when the interface scale is above 100 %.
- Album and artist pages, and the list of artists in Concert, no longer ask for their contents over and over while they
  are open, which kept the processor busy.
- Changing a setting right after opening the app no longer starts the last song from the beginning.
- Preparing the lyrics or the karaoke of a song in the background no longer cuts off the radio, a mashup or a Blind Test
  that is playing.
- Opus files start and end exactly where the song does, without the few extra milliseconds of the codec, and seeking in
  them lands on clean audio.
- Leaving the radio, a Private DJ session, a mashup or a Blind Test right after opening the app brings the queue
  back with its song, duration and saved second, instead of a 0:00 bar.
- Party mode: requesting the song that is already playing no longer queues it twice (moving to the next song used to
  replay it and move the party mark onto the one that had just played); a request for a song already in the queue
  moves it to its turn instead of duplicating it.
- On Linux the window no longer shows blank areas (an empty sidebar or header with only the moving parts drawn)
  after starting, resizing or uncovering it: WebKitGTK now composes every frame whole instead of only the regions it
  tracked as changed.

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
