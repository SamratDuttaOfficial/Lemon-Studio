# Lemon Jam's recordings

Many of Lemon Jam's instruments and drum kits play recordings of real instruments from the free sample libraries
below. Most of their makers put them in the public domain, with the
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) dedication or, for the steel drum,
[the Unlicense](https://unlicense.org) (the bass clarinet's, from the University of Iowa, are in the public domain
outright): none of these asks for anything in return, not even credit, and they are credited here with thanks. The
Rhodes electric piano's and the dizi's recordings are under the
[Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/) licence, which asks for the credits
below.

[`pack.py`](pack.py) picks the recordings, downloads them from where the libraries are kept (GitHub, GitLab, the
Internet Archive and Zenodo), and trims, tunes, loops, levels and resamples each one into a mono, 16-bit FLAC file in this folder (one folder per
instrument or drum). It also writes [`src/dsp/recs.rs`](../src/dsp/recs.rs), which builds them into the plugin and
tells the sampler where each note's loop is. To pack them again:

    python -I pack.py --cache DIR fetch
    python -I pack.py --cache DIR pack

| Library | Made by | Licence | What Lemon Jam plays from it |
|---|---|---|---|
| [Versilian Community Sample Library](https://github.com/sgossner/VCSL) | Versilian Studios | CC0 1.0 | Grand piano (Kawai), upright piano (Yamaha), harpsichord, FM electric piano (Yamaha TX81Z), pipe organ (its pedal pipes and a manual), concert harp, folk harp, dan tranh, alto recorder, ocarina, harmonica, tenor saxophone, didgeridoo, marimba, xylophone, vibraphone, glockenspiel, tubular bells, hand chimes, balafon, kalimba, a cymbal played with a bow; tambourine, cowbell, bongos, congas, claves, agogo bells, shaker, cabasa, wood block, triangles, hand claps, cajon, timpani, concert bass drum, gong and anvil |
| [VSCO 2 Community Edition](https://github.com/sgossner/VSCO-2-CE) | Versilian Studios: recorded by Sam Gossner and Simon Dalzell, cut by Elan Hickler (Soundemote) | CC0 1.0 | Solo violin, bowed double bass, the string section (held, spiccato, pizzicato and tremolo), flute, piccolo, clarinet, oboe, bassoon, trumpet (open and with a harmon mute), trombone, French horn, tuba |
| [Virtuosity Drums](https://github.com/sfzinstruments/virtuosity_drums) | Versilian Studios; played by Austin McMahon at Virtuosity Musical Instruments, Boston | CC0 1.0 | The acoustic kit: kick, snare, rim shot, side stick, hi-hats, toms, crash, ride and ride bell |
| [Swirly Drums](https://github.com/sfzinstruments/karoryfer.swirly-drums) | Karoryfer Samples | CC0 1.0 | The jazz kit: kick, brush snare and swish, hi-hats, toms, ride and crash |
| [Karoryfer x bigcat cello](https://github.com/sfzinstruments/karoryfer-bigcat.cello) | Karoryfer Lecolds and bigcat instruments; played by Kamila Borowiak | CC0 1.0 | Solo cello |
| [Weresax](https://github.com/sfzinstruments/karoryfer.weresax) | Karoryfer Lecolds | CC0 1.0 | Alto saxophone |
| [Bear Sax](https://github.com/sfzinstruments/karoryfer.bear-sax) | Karoryfer Lecolds | CC0 1.0 | Baritone saxophone (a 1926 Conn) |
| [Squidpipes](https://github.com/sfzinstruments/karoryfer.squidpipes) | Karoryfer Samples | CC0 1.0 | Highland bagpipes' chanter |
| [Legato vocal tutorial](https://github.com/sfzinstruments/legato_vocal_tutorial) | Karoryfer Samples (the "a" vowel of their Hadzi-Fia library) | CC0 1.0 | The bass voice, and the monks' and dark choirs made from it |
| [AliExpress Erhu](https://github.com/sfzinstruments/aliexpress-erhu) | The sfzinstruments project | CC0 1.0 | Erhu |
| [Double bass](https://github.com/sfzinstruments/dsmolken.double-bass) | D. Smolken (a 1958 Otto Rubner bass) | CC0 1.0 | Plucked upright bass |
| [jSteelDrum](https://github.com/sfzinstruments/jlearman.SteelDrum) | jlearman | The Unlicense | Steel pan |
| [Emilyguitar](https://github.com/sfzinstruments/karoryfer.emilyguitar) | D. Smolken (Karoryfer Samples) | CC0 1.0 | Solid-body electric guitar (an Epiphone) |
| [Black And Green Guitars](https://github.com/sfzinstruments/karoryfer.black-and-green-guitars) | Karoryfer Lecolds; recorded by Brian Wood | CC0 1.0 | Hollow-body electric guitar (a Gretsch Anniversary) |
| [Black And Blue Basses](https://github.com/sfzinstruments/karoryfer.black-and-blue-basses) | Karoryfer Samples | CC0 1.0 | Electric bass, played with the fingers and with a pick |
| [Ganjo](https://github.com/sfzinstruments/ganjo) | itsclipping | CC0 1.0 | Banjo (a six-string one) |
| [Discord SFZ GM Bank](https://github.com/sfzinstruments/Discord-SFZ-GM-Bank) | Jeff Learman (its Martin HD28 steel-string guitar) | CC0 1.0 | Steel-string acoustic guitar |
| [Spanish classical guitar](https://github.com/freepats/spanish-classical-guitar) | The FreePats project | CC0 1.0 | Nylon-string classical guitar |
| [Ukulele](https://github.com/freepats/ukulele1) | Mateusz Dąbrowski, for FreePats | CC0 1.0 | Ukulele (a Flight Fireball tenor) |
| [Button accordion HN](https://github.com/freepats/button-accordion-HN) | Recorded by Jeff Stauffer, made into a sound bank by michael02022, for FreePats | CC0 1.0 | Accordion (a Hohner button accordion) |
| [Caveman Cosmonaut](https://github.com/sfzinstruments/karoryfer.caveman-cosmonaut) | Karoryfer Lecolds | CC0 1.0 | Combo organ (a Unitra B-11 transistor organ) |
| [jRhodes3c](https://github.com/sfzinstruments/jlearman.jRhodes3c) | Jeffrey Learman | CC BY 4.0 | Rhodes electric piano (a Mark I Stage 73) |
| [SpectMorph instruments](https://github.com/swesterfeld/spectmorph-instruments) | Stefan Westerfeld (SpectMorph): the voices sung by Claudia, Mirko and Sven; the bass clarinet from the University of Iowa Electronic Music Studios' Musical Instrument Samples | CC0 1.0 (the voices); public domain (the bass clarinet) | Soprano, tenor and baritone voices singing "ah" and "oh", the choirs made from the three, bass clarinet |
| [Hang tuned in D minor](https://github.com/freepats/hang-D-minor) | FreePats: played by Mar, recorded by Gonzalo and Roberto | CC0 1.0 | Handpan (a hang) |
| [Sonic Pi](https://github.com/sonic-pi-net/sonic-pi)'s samples | The Sonic Pi project; the tabla recorded by dio_333 for Freesound | CC0 1.0 | The tabla kit's strokes (its Dha and Dhin are a Na and a Tin with a Ge, mixed) |
| [Westerkerk Carillon Sample Library](https://archive.org/details/PeabodyEssexMuseum-WesterkerkCarillonSampleLibrary) | James Forrest, Peabody Essex Museum (the bells of the Westerkerk, Amsterdam, by François and Pieter Hemony) | CC0 1.0 | Church bells (each tuned by its strike note) |
| [A Sampled Celesta](https://gitlab.com/echoparallax/a-sampled-celesta) | Neil Bickford | CC0 1.0 | Celesta |
| [Dízi Fingering Dataset](https://zenodo.org/records/6333932) | Hsien Han Ng, Yi Xian Tan, Teck Seng Ng and Chen Jer-Ming (Singapore University of Technology and Design) | CC BY 4.0 | Dizi (a G-key bamboo flute, its membrane on) |

**The Rhodes electric piano**: its samples are from jRhodes3d - https://github.com/sfzinstruments/jlearman.jRhodes3d,
by Jeffrey Learman (taken from its jRhodes3c edition, https://github.com/sfzinstruments/jlearman.jRhodes3c), licensed
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Lemon Jam plays them trimmed, looped, levelled and
resampled.

**The dizi**: its recordings are from the Dízi Fingering Dataset: Acoustic Impedance and Audio Spectra, with Sound
Files, https://zenodo.org/records/6333932, by Hsien Han Ng, Yi Xian Tan, Teck Seng Ng and Chen Jer-Ming, licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Lemon Jam plays the standard fingering of each note, with
the membrane on, trimmed, looped, levelled and resampled.

The other sounds (the synths, the reed electric piano, the drawbar organs, the clavinet, the twelve-string guitar,
the mandolin, the music box, the singing bowl, the sitar and the other world instruments that no free recording was
found for, the humming and children's choirs, the manjira, the drum machines, most of the film sounds and more) are made by Lemon Jam's own synths as they play, from recipes in
[`src/catalog.rs`](../src/catalog.rs).
