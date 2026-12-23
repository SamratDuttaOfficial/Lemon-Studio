# Lemon Jam's recordings

Many of Lemon Jam's instruments and drum kits play recordings of real instruments from the free sample libraries
below. Their makers put them in the public domain, with the [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)
dedication or, for the steel drum, [the Unlicense](https://unlicense.org): neither asks for anything in return, not
even credit, and they are credited here with thanks.

[`pack.py`](pack.py) picks the recordings, downloads them from the libraries' GitHub repositories with their licence
files, and trims, loops, levels and resamples each one into a mono, 16-bit FLAC file in this folder (one folder per
instrument or drum). It also writes [`src/dsp/recs.rs`](../src/dsp/recs.rs), which builds them into the plugin and
tells the sampler where each note's loop is. To pack them again:

    python -I pack.py --cache DIR fetch
    python -I pack.py --cache DIR pack

| Library | Made by | Licence | What Lemon Jam plays from it |
|---|---|---|---|
| [Versilian Community Sample Library](https://github.com/sgossner/VCSL) | Versilian Studios | CC0 1.0 | Grand piano (Kawai), upright piano (Yamaha), harpsichord, concert harp, alto recorder, ocarina, harmonica, tenor saxophone, marimba, xylophone, vibraphone, glockenspiel, tubular bells, kalimba; tambourine, cowbell, bongos, congas, claves, agogo bells, shaker, cabasa, wood block, triangles, hand claps, cajon, timpani, concert bass drum, gong and anvil |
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

The other sounds (synths, electric pianos, organs, guitars, the drum machines, film sounds and more) are made by
Lemon Jam's own synths as they play, from recipes in [`src/catalog.rs`](../src/catalog.rs).
