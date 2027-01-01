**English** · [Français](sound.fr.md)

# Sound chip

Code: `software/core/src/sound.rs` and `sound_text.rs`. Reasons of the choices: study, D12.

| Item | Value | State |
|---|---|---|
| Voices | 16 voices, shared between music and effects | ✓ |
| When all are taken | the voice with the lowest priority is cut, the oldest first; music: 3, effect: 5 unless set from 0 to 9 | ✓ |
| Waves | square with adjustable width, triangle, sawtooth, sine, noise, drawn wave of 32 points | ✓ |
| Samples | 64 samples, as 8, 16 or 24-bit WAV or computed by the game; reduced to one channel; looping from start to end | ✓ |
| Sound memory | 2 MB for all samples, that is 21 s at 48 kHz | ✓ |
| Settings of a sound | volume, pan, envelope, length, slide, vibrato, sequence of notes, echo, priority | ✓ |
| Global effect | an echo of 10 to 500 ms, dosed sound by sound | ✓ |
| Music | played by the console, one song at a time, looping or once | ✓ |
| Output | 48 kHz stereo, 16 bits, that is 800 samples per frame | ✓ |
| Computation | with integers, identical everywhere, included in the hashes and in the save states | ✓ |
| Free stream | the game or a library sends its own samples continuously | ○ |
| Loop starting in the middle of a sample | for held sounds | ○ |
| FM synthesis, MP3 and OGG | later | ◐ |

The volume follows the ear: 50 gives a quarter of the signal. Two voices at full volume reach the limit; beyond that, the sound
saturates and the report says so.

## The sounds file

A single text file, `sounds.txt`, for every language: the sounds, then the songs. One line per track.

```text
echo delay=250 feedback=35 volume=50
sound lead wave=square duty=25 decay=80 echo=30
sound coin wave=square notes=B5,E6 step=70 length=300
sound snare sample=0

song theme tempo=132 beats=2
lead:  C4 - E4 . G4! - - - | A4 - - - G4 - - .
snare: . . . . x . . .     | . . . . x . . x
```

A beat has 4 steps and a measure 4 beats, unless `steps=` or `beats=` is given. A step is a note, `x` for the usual note of the
sound, `-` to hold, `.` for silence; `!` plays louder. `lead#2:` is a second track of the sound `lead`. A short track repeats. A
mistake gives its line and the accepted values; playing a sound whose sample is not loaded is an error too. All the settings and
their default values are in the guide of each game, `AGENTS.md`.

## In the window and in the browser

A short queue absorbs the gap between the screen and the sound card, in both. The [window](window.md) can play at once, and the player sets its volume in OPTIONS.

In a page, the Worker sends the sound of each frame to an `AudioWorklet`, without `SharedArrayBuffer`. The queue has two frames;
it gets longer if frames arrive late. The speed varies by 0.5% at most to keep it stable.
The browser stays silent until the first key.

Delay measured in Chromium without a screen: 34 ms, to which the browser adds its own. The page shows it under the game, except inside a site.

## For an agent, which cannot hear

`fablecart run FILE.wasm … --sound-report FILE` writes a text: level, voices in use, saturation, voices cut, sounds not played, silences, then
each note and each effect with its frame number. `--wav FILE` writes the sound (✓).

## Contract functions

Those that fail return -1, and `last_error` says why. A note is in semitones: 60 is C4.

| Function | Role |
|---|---|
| `load_sounds(text, len)` | replaces all the sounds and all the songs; what was playing stops |
| `load_wav(sample, ptr, len)` | reads a WAV file, 8 MB at most |
| `load_sample(sample, rate, ptr, len)` | computed sample, 16-bit values, `rate` of them per second: 1000 to 48,000 |
| `play_sound(name, len, note, volume, pan)` | plays a sound; returns its number, or 0 if all voices were more important; negative note: that of the sound |
| `tune_sound(sound, note, volume, pan)` | changes it while it plays; negative note or volume, or pan below -100: unchanged |
| `stop_sound(sound)` | stops it with its release; no effect if it is finished |
| `play_music(name, len, looped)` | replaces the current song |
| `stop_music()` | stops it |
| `last_error(ptr, len)` | copies the message of the last function that failed, for sounds and pictures; returns its length |
