# Spotifast Romanized

A personal fork of [Spotifast](https://github.com/crmne/spotifast) that shows
song lyrics in Latin letters, for people who can't read kana, kanji or hangul.

> [!IMPORTANT]
> **Unofficial personal project.** This fork is not affiliated with, endorsed
> by, or supported by the official Spotifast project or its author, nor by
> Spotify. I make it for my own use and share it as is, with no warranty and no
> promise of support or updates. For the official app, go to
> [spotifast.rocks](https://spotifast.rocks/).
>
> **Proyek pribadi, bukan rilis resmi.** Fork ini tidak berafiliasi dengan
> Spotifast resmi maupun Spotify, dan dibuat hanya untuk keperluan pribadi.

## What this fork changes

### Romanized lyrics

The romanized line is the large main line, with the original words smaller
below it. It appears as soon as the lyrics load, in the side panel and in full
screen.

| Original | Shown as |
|---|---|
| 二人 | futari |
| もう一回 | mou ikkai |

- **Japanese** uses dictionary readings, including the irregular ones for
  numbers and counters.
- **Korean** follows Revised Romanization, with its sound changes.
- **Other scripts**, such as Chinese, Cyrillic, Arabic, Hebrew and Thai, are
  spelled out letter by letter.
- Lyrics already in Latin letters are left alone.

### An equalizer for Soloist on Windows

Official Spotifast has no equalizer for Soloist on Windows. This fork adds
Soloist's own six-band one in **Settings → Equalizer**. Each change restarts
Soloist, so the music pauses briefly. Spotify does not document this setting,
and a Soloist update could stop it working.

Everything else comes from Spotifast 0.18.0.

## Known limits

- A kanji with several readings can come out wrong, as can a word sung
  differently from how it is written.
- Chinese has no tone marks, and Arabic and Hebrew are rough because their
  vowels are mostly not written.
- Only Windows x64 is built here.

## Download

1. Open the [latest builds](https://github.com/Rkn12/spotifast/actions/workflows/romanization-build.yml?query=branch%3Aromanization+is%3Asuccess)
   and pick the newest one. You need to be signed in to GitHub.
2. Under **Artifacts**, download `spotifast-romanization-windows-x64` and
   unzip it. GitHub deletes artifacts after a while.
3. Close any running Spotifast, including in the tray, then open
   `spotifast.exe`.

Turn off **Update automatically** in Settings, or an official release can
replace this version. This build shares its sign-in, settings and cache with an
official Spotifast on the same computer.

Playback needs Spotify Premium. Signing in and everything else work as in the
[official guide](https://spotifast.rocks/getting-started/).

## Build from source

Install what the
[official build guide](https://spotifast.rocks/getting-started/#build-from-source)
lists, then:

```sh
git clone -b romanization https://github.com/Rkn12/spotifast.git
cd spotifast
cargo build --release
```

## Problems

Please don't report problems with this fork to the official project, unless
they also happen in the official app.

## Credits and license

Spotifast is made by [Carmine Paolino](https://github.com/crmne) and its
contributors, and nearly all of the code here is theirs. Romanization uses
[Lindera](https://github.com/lindera/lindera) with the IPADIC dictionary,
[wana_kana](https://crates.io/crates/wana_kana) and
[deunicode](https://crates.io/crates/deunicode).

Licensed under the [MIT License](LICENSE), like the original. Spotify is a
trademark of Spotify AB.
