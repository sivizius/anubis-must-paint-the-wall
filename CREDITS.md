# Credits

Third-party material used in *Anubis MUST Paint the Wall*. The recordings and
melodies are in the public domain or dedicated to it under CC0 1.0, so no
licence requires attribution, in the game or elsewhere; we credit every source
anyway. The font of the native version is under the SIL Open Font License 1.1,
which asks for its licence to come with it (see [Font](#font-native-version)).
All licences were checked on the source pages on 6 December 2026, the date
on which every file was downloaded.

If an asset under a licence that does require attribution (such as CC BY) is
ever added, its credit must also be shown in the game (for example on the
title or about screen) and shipped with every release, next to this file;
a comment in the code is not enough.

The processing of the audio files is described in
[`assets/audio/README.md`](assets/audio/README.md), the notation format and
transcriptions in [`assets/music/README.md`](assets/music/README.md).

## Cat sounds (Wikimedia Commons)

| Asset | Title | Author | Licence as stated | Source page | Changes |
| --- | --- | --- | --- | --- | --- |
| `assets/audio/meow-1.mp3` | Meow of a Siamese cat - freemaster2.wav (2009-01-23; from Freesound #66518) | freemaster2 | Creative Commons Zero (CC0 1.0), licence reviewed on Commons | <https://commons.wikimedia.org/wiki/File:Meow_of_a_Siamese_cat_-_freemaster2.wav> | trimmed, filtered, normalised, converted to MP3 |
| `assets/audio/meow-2.mp3` | Maullido de gata hembra.ogg (2012-07-17) | George Miquilena | CC0 1.0 | <https://commons.wikimedia.org/wiki/File:Maullido_de_gata_hembra.ogg> | mixed to mono, trimmed, filtered, normalised, converted to MP3 |
| `assets/audio/meow-3.mp3` | Maullido de gata hembra joven.ogg (2012-07-17) | George Miquilena | CC0 1.0 | <https://commons.wikimedia.org/wiki/File:Maullido_de_gata_hembra_joven.ogg> | mixed to mono, trimmed, filtered, normalised, converted to MP3 |
| `assets/audio/meow-4.mp3` | 2015-11-24.νιαούρισμα.Νιάου.noise reduced.flac | Tsester | CC0 1.0 | <https://commons.wikimedia.org/wiki/File:2015-11-24.%CE%BD%CE%B9%CE%B1%CE%BF%CF%8D%CF%81%CE%B9%CF%83%CE%BC%CE%B1.%CE%9D%CE%B9%CE%AC%CE%BF%CF%85.noise_reduced.flac> | trimmed, filtered, normalised, converted to MP3 |
| `assets/audio/meow-5.mp3`, `assets/audio/meow-6.mp3` | Meow of a pleading cat.oga (2010-10-08) | Heismark | Public domain (released by the author, “PD-self”) | <https://commons.wikimedia.org/wiki/File:Meow_of_a_pleading_cat.oga> | two meows cut out (0.25–1.56 s and 3.56–4.86 s), trimmed, filtered, normalised, converted to MP3 |
| `assets/audio/purr-loop.mp3` | Purr (10 sec loopable).ogg (2007-07-18) | Insanejeff at English Wikipedia | Public domain (`PD-user-en`) | <https://commons.wikimedia.org/wiki/File:Purr_(10_sec_loopable).ogg> | normalised, converted to MP3; loop untouched |

Considered but not used: “Whiskers’ purr.ogg” (Adam Cuerden, PD) and
“Purring cat.oga” (Mysid, PD), as the loopable purr needed no editing.

## Sound effects (Kenney)

Both packs: by Kenney Vleugels (<https://www.kenney.nl>), licence
“Creative Commons Zero, CC0” (<http://creativecommons.org/publicdomain/zero/1.0/>),
as stated on the asset pages and in the `License.txt` inside each download.
“Credit (Kenney or `www.kenney.nl`) would be nice but is not mandatory.”

| Asset | Pack and file | Source page | Changes |
| --- | --- | --- | --- |
| `assets/audio/step-wood-1.mp3` … `step-wood-5.mp3` | Impact Sounds 1.0 (2019): `Audio/footstep_wood_000.ogg` … `footstep_wood_004.ogg` | <https://kenney.nl/assets/impact-sounds> | trimmed, filtered, normalised, converted to MP3 |
| `assets/audio/ladder-knock-1.mp3`, `ladder-knock-2.mp3` | Impact Sounds: `Audio/impactWood_light_000.ogg`, `impactWood_light_001.ogg` | <https://kenney.nl/assets/impact-sounds> | as above |
| `assets/audio/ladder-set-down.mp3` | Impact Sounds: `Audio/impactPlank_medium_000.ogg` | <https://kenney.nl/assets/impact-sounds> | as above |
| `assets/audio/ladder-creak-1.mp3` … `ladder-creak-3.mp3` | RPG Audio: `Audio/creak1.ogg` … `creak3.ogg` | <https://kenney.nl/assets/rpg-audio> | as above |

## Font (native version)

The native drawing backend (`crates/game-render-skia`) draws its text with Noto
Sans, embedded in the program. The browser version uses the system's font.

| Asset | Font | Author | Licence as stated | Source | Changes |
| --- | --- | --- | --- | --- | --- |
| `crates/game-render-skia/fonts/NotoSans-Regular.ttf`, `NotoSans-Bold.ttf` | Noto Sans 2.015 (variable font `NotoSans.ttf`, as packaged in nixpkgs' `noto-fonts` 2026.11.01) | The Noto Project Authors (<https://github.com/notofonts/latin-greek-cyrillic>) | SIL Open Font License 1.1, no Reserved Font Name; licence text in [`crates/game-render-skia/fonts/OFL.txt`](crates/game-render-skia/fonts/OFL.txt) | <https://notofonts.github.io/> | static instances at weight 400 and 700 (fontTools `varLib.instancer`), reduced to Latin letters, Latin-1, Latin Extended-A, π and common punctuation, without hinting and layout tables (`pyftsubset`) |

The OFL allows bundling the font with software under any licence, as long as
the font is not sold on its own and `OFL.txt` comes with it: native releases
must ship `OFL.txt` next to `CREDITS.md`.

## Music (transcribed from public-domain notation)

The JSON files contain only the melodies, transcribed by hand; no image or
text of the sources is included.

| Asset | Work | Author | Edition used | Licence as stated | Source page | Changes |
| --- | --- | --- | --- | --- | --- | --- |
| `assets/music/lane-doos-ya-lellee.json` | “Doos yá lellee”, Songs No. 1, p. 337 | Edward William Lane (1801–1876), *An Account of the Manners and Customs of the Modern Egyptians* (1836), chapter XVIII | Project Gutenberg eBook #70796 (released 19 May 2023) | public domain (Gutenberg: “not protected by U.S. copyright law”; author died 1876) | <https://www.gutenberg.org/files/70796/70796-h/70796-h.htm> | transcribed to JSON; repeat written out; tempo added |
| `assets/music/lane-ya-bu-l-gelfee.json` | “Ya-bu-l-gelfee”, Songs No. 2, p. 339 | as above | as above | as above | as above | transcribed to JSON; tempo added |
| `assets/music/lane-ma-marr-wa-sakanee.json` | “Má marr wa-sakánee habeebee”, Songs No. 3, p. 341 | as above | as above | as above | as above | transcribed to JSON; tempo added |
| `assets/music/lane-ashik-ra-a-mubtelee.json` | “’A′shik ra-a mubtelee”, Songs No. 4, pp. 342–343 | as above | as above | as above | as above | transcribed to JSON; tempo added |
| `assets/music/aida-triumphal-march.json` | *Aida* (1871), Act II, “Marcia trionfale”, trumpet theme | Giuseppe Verdi (1813–1901) | “March from Aida”, piano arrangement by Edwin Vaile McIntyre, St. Louis: Thiebes-Stierlin Music Co., 1903; scan by Washington University in St. Louis, Gaylord Music Library | Verdi’s music is in the public domain (died 1901); the 1903 arrangement is in the public domain in the US (published before 1931), and only Verdi’s melody was taken from it | <https://archive.org/details/b10010178> | top voice of the theme transcribed to JSON; ties merged |

Suggested credit line, for example on an about screen: “Cat sounds from
Wikimedia Commons (freemaster2, George Miquilena, Tsester, Heismark,
Insanejeff), public domain / CC0. Sound effects by Kenney (`www.kenney.nl`), CC0.
Melodies after E. W. Lane, *Manners and Customs of the Modern Egyptians*
(1836), and Giuseppe Verdi, *Aida* (1871), public domain.”
