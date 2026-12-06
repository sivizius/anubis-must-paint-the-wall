# Audio

Recordings for the cat, Anubis's footsteps and the ladder. All of them are
public domain or CC0; sources, authors and licences are listed in
[`CREDITS.md`](../../CREDITS.md).

## Format

- MP3 (MPEG-1 Layer III), mono, 44.1 kHz, constant bit rate; decodable by
  `AudioContext.decodeAudioData` in every current browser, Safari included.
- 64 kbit/s, or 48 kbit/s for the purr and for meows taken from 8 kHz
  recordings (a higher rate would not add anything).
- No ID3 tags; each file has a Xing/LAME header with the encoder delay and
  padding, so browsers that honour it decode the exact length.

## Processing

Every one-shot sound went through the same steps (FFmpeg 9.0 and SoX 14.4):

1. Decode, mix down to mono, resample to 44.1 kHz.
2. Lower by 3 dB for headroom, high-pass at 60 Hz (removes rumble and DC).
3. Trim leading and trailing silence below −45 dBFS.
4. Fade in over 5 ms and out over 10 ms, so that cuts don't click.
5. Normalise to an RMS level of −20 dBFS, but never above a peak of −1 dBFS.
6. Encode to MP3 with LAME.

Short sounds with a sharp attack (footsteps, knocks) are therefore quieter on
average than the meows, which is intended: their peaks are close to −1 dBFS.

The purr is a loop and was only normalised (steps 1, 5 and 6): no trimming,
filtering or fades, so its ends still join without a click.

## Files

| File | Length | Source file | Processing |
| --- | --- | --- | --- |
| `meow-1.mp3` | 1.00 s | Commons: “Meow of a Siamese cat - freemaster2.wav” | as above |
| `meow-2.mp3` | 1.75 s | Commons: “Maullido de gata hembra.ogg” | as above |
| `meow-3.mp3` | 1.13 s | Commons: “Maullido de gata hembra joven.ogg” | as above |
| `meow-4.mp3` | 0.64 s | Commons: “2015-11-24.νιαούρισμα.Νιάου.noise reduced.flac” | as above (+11.9 dB, a quiet recording) |
| `meow-5.mp3` | 1.17 s | Commons: “Meow of a pleading cat.oga”, 0.25–1.56 s | cut, then as above; 48 kbit/s |
| `meow-6.mp3` | 1.16 s | Commons: “Meow of a pleading cat.oga”, 3.56–4.86 s | cut, then as above; 48 kbit/s |
| `purr-loop.mp3` | 10.414 s | Commons: “Purr (10 sec loopable).ogg” | normalised only; 48 kbit/s |
| `step-wood-1.mp3` … `step-wood-5.mp3` | 0.03–0.04 s | Kenney “Impact Sounds”: `footstep_wood_000.ogg` … `footstep_wood_004.ogg` | as above (the room tone after the step is trimmed) |
| `ladder-creak-1.mp3` … `ladder-creak-3.mp3` | 0.19–0.63 s | Kenney “RPG Audio”: `creak1.ogg` … `creak3.ogg` | as above |
| `ladder-knock-1.mp3`, `ladder-knock-2.mp3` | 0.06 s | Kenney “Impact Sounds”: `impactWood_light_000.ogg`, `impactWood_light_001.ogg` | as above |
| `ladder-set-down.mp3` | 0.11 s | Kenney “Impact Sounds”: `impactPlank_medium_000.ogg` | as above |

## Looping the purr

The loop is 459,264 samples at 44.1 kHz (10.414150 s). MP3 encoders add a
short silence at the start and pad the end; browsers that read the LAME
header remove it, others may not. To loop seamlessly everywhere, play it with
an `AudioBufferSourceNode` and set `loop = true`, `loopStart` to the encoder
delay left at the start of the decoded buffer (0 when the header is honoured,
otherwise typically 1,105 samples, about 25 ms) and
`loopEnd = loopStart + 10.41415`. A decoded buffer longer than 459,264 samples
shows that the delay was not removed.
