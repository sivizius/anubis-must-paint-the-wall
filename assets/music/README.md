# Music

Melodies transcribed by hand from public-domain printed notation, for the game
to synthesise with Web Audio. Nothing here is newly composed: every note comes
from the source named in the file. Sources and licences are also listed in
[`CREDITS.md`](../../CREDITS.md).

## Format

One JSON file per piece, a single melodic line:

```json
{
  "title": "Doos yá lellee",
  "translation": "Tread! O my joy!",
  "source": {
    "author": "…",
    "work": "…",
    "edition": "…",
    "url": "…",
    "figure": "where in the source the notation is",
    "images": ["Gutenberg image files, for the Lane songs"],
    "licence": "Public domain"
  },
  "key_signature": "one flat (no B occurs in the tune)",
  "tempo_bpm": 96,
  "tempo_note": "optional: how the tempo was chosen",
  "time_signature": [4, 4],
  "pickup_beats": 1.0,
  "notes": [
    { "pitch": "D5", "beats": 0.75 },
    { "pitch": null, "beats": 1.0 }
  ]
}
```

- `pitch`: scientific pitch notation, `C4` is middle C; `#` raises and `b`
  lowers by a semitone (`F#4`, `Bb4`, `Db5`). Accidentals from the key
  signature are written out, so a player needs no key logic. `null` is a rest.
- `beats`: duration in quarter notes (crotchets): 1 is a crotchet, 0.5 a
  quaver, 0.75 a dotted quaver, 0.25 a semiquaver. Triplet quavers are
  0.333333; three of them make one beat.
- `tempo_bpm`: crotchets per minute. Lane gives no tempo, so for his songs it
  is our suggestion; the *Aida* tempo is the one printed in the source.
- `pickup_beats`: length of the upbeat (anacrusis) before the first bar line,
  already included in `notes`. For pieces with an upbeat the last bar is
  correspondingly short, so the melody loops without a gap.
- Ties are merged into a single longer note; repeats are written out.
- Slurs, staccato marks, dynamics and lyrics are not encoded.

## Pieces

### E. W. Lane, *Manners and Customs of the Modern Egyptians* (1836)

Lane noted these Cairo street songs “in accordance with the manner in which
they are commonly sung; without any of the embellishments”. Each was read from
the Project Gutenberg images (about 500 × 85 pixels per staff); staff lines
were located by a script and every note head checked against them.

| File | Song | Images | Bars | Confidence |
| --- | --- | --- | --- | --- |
| `lane-doos-ya-lellee.json` | No. 1, “Doos yá lellee”, p. 337 | `p3370a`–`p3370c_music.jpg` | 8 + upbeat (first strain repeated) | high; the second crotchet C5 in bar 1 sits a little low and might be meant as B♭4 |
| `lane-ya-bu-l-gelfee.json` | No. 2, “Ya-bu-l-gelfee”, p. 339 | `p3390a`–`p3390c_music.jpg` | 8 + upbeat | high; the clearest of the images |
| `lane-ma-marr-wa-sakanee.json` | No. 3, “Má marr wa-sakánee habeebee”, p. 341 | `p3410a`–`p3410c_music.jpg` | 6 + upbeat | high |
| `lane-ashik-ra-a-mubtelee.json` | No. 4, “’A′shik ra-a mubtelee”, pp. 342–343 | `p3420a`, `p3420b`, `p3430_music1.jpg` | 6 + upbeat | medium: the first note of the last line could be G4 or F♯4 (the augmentation dot sits in the F♯ space); read as G4. Contains a triplet. |

Not transcribed on purpose: the call to prayer and the chanting of the
Qur’an from the same chapter, which are religious texts and not suitable as
game music.

### Giuseppe Verdi, *Aida* (1871)

| File | Theme | Source | Bars | Confidence |
| --- | --- | --- | --- | --- |
| `aida-triumphal-march.json` | Triumphal March (Act II, scene 2), the trumpet theme, first period | “March from Aida”, arr. E. V. McIntyre (1903), p. 2 last system to p. 3 system 4, top voice of the right hand | 12 | high for pitches (checked at 400 dpi); medium for the last three notes of bar 11, three notes in one beat without a printed “3”, read as a triplet like the others |

Only Verdi’s melody is taken, not the arranger’s accompaniment. The arrangement
is in A♭ major; in Verdi’s score the trumpets play the theme first in A♭ and
then in B major.

Not available: “Possente Fthà” (Act I, scene 2). IMSLP’s scores could not be
downloaded without a browser, and the other public-domain source found (Ditson’s
libretto with “the music of all the principal airs”, Boston c. 1880) prints the
text of that scene but no music for it.
