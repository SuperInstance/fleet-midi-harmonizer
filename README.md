# fleet-midi-harmonizer

**SATB voice leading meets ternary algebra.**

This crate turns balanced ternary vectors {-1, 0, +1} into four-part (SATB) chord progressions. It does not take a melody as input.

## The Key Insight

Traditional harmony is taught as rules: "no parallel fifths," "resolve the leading tone," "avoid voice crossing." This crate encodes some of them as a **cost function** that scores every allowed voicing. The cost balances:
- **Voice leading distance** (smooth transitions between chords)
- **Tension** (a penalty for dissonant chords)
- **Ternary alignment** (how well the chord matches the input vector)
- **Rule violations** (heavily penalised)

Each step takes the cheapest voicing.

## Architecture

```text
fleet-midi-harmonizer
├── src/
│   ├── harmony.rs      # Chord, ChordQuality, Mode, HarmonicContext
│   ├── voice.rs        # SATB voicing, voice ranges, interval calculations
│   ├── rules.rs        # CounterpointRules: parallel 5ths/8ves, crossing, range
│   ├── ternary.rs      # TernaryVector → chord candidate mapping
│   ├── cost.rs         # CostFunction: weighted scoring of voicing candidates
│   └── progression.rs  # ChordProgression: sequence of steps with cost tracking
├── examples/
│   └── basic.rs
└── Cargo.toml
```

### Data Flow

```text
Ternary Vector {-1, 0, +1}
        │
        ▼
   TernaryToChord ──────► Chord Candidates
        │                        │
        │                        ▼
        │              CounterpointRules ──► Valid voicings
        │                        │
        │                        ▼
        └──────────────── CostFunction ──► Best voicing (min cost)
                                         │
                                         ▼
                                  ProgressionStep
                                  (Chord + Voice + Cost)
```

## Quick Start

```rust
use fleet_midi_harmonizer::*;

let ctx = HarmonicContext::new(0, Mode::Major); // 0 = C
let prog = ChordProgression::generate(ctx, &[vec![-1, 0], vec![0, 0], vec![1, 0], vec![-1, -1]])
    .expect("every vector is non-empty and ternary");

println!("{:?}", prog.roman_analysis());
println!("{prog}");
for violation in prog.validate() {
    println!("{violation}");
}
```

## Ternary-to-Harmony Mapping

Only the sign of the vector's sum picks the chord family:

| Sum | Candidates (major key) |
|-----|------------------------|
| positive | V, vii°, V7 |
| negative | I, vi |
| zero | IV, ii, iii |

```rust
use fleet_midi_harmonizer::*;

let mapper = TernaryToChord::new(HarmonicContext::new(0, Mode::Major));
let candidates = mapper.chord_candidates(&vec![1, 1, 0, 0]);
assert_eq!(candidates[0].roman_numeral(0, Mode::Major), "V");
```

## Counterpoint Rules

Each voicing keeps every chord tone, stays in range, does not cross, and keeps
upper neighbours within an octave. Among those, the cost function penalises each
of the following equally (10.0 by default):

| Rule | What is checked |
|------|-----------------|
| Parallel fifths and octaves | both voices move the same way and keep the interval |
| Leading tone | it moves down |
| Tritone leap | a voice moves by six semitones |

These are penalties, not guarantees: `validate()` reports what remains. The
choice is made one step at a time, not over the whole progression.

## Voice Ranges

```text
Soprano: C4 (60) ──────── A5 (81)
Alto:    G3 (55) ──────── D5 (74)
Tenor:   C3 (48) ──────── A4 (69)
Bass:    C2 (36) ──────── C4 (60)
```

## API Reference

### Core Types
- `Chord` — root note + quality + inversion
- `ChordQuality` — Major, Minor, Diminished, Augmented, Dominant7, Major7, Minor7, HalfDim7
- `Voice` — SATB assignment (4 MIDI note numbers)
- `HarmonicContext` — key + mode for harmonic analysis
- `TernaryVector` — `Vec<i8>` where values are {-1, 0, +1}

### Key Functions
- `TernaryToChord::chord_candidates(&vec)` → chord options from ternary input
- `Chord::voicings()` → every allowed four-part voicing
- `CostFunction::total_cost(..)` → weighted cost of one voicing
- `CounterpointRules::check_all(&prev, &curr)` → list of violations
- `ChordProgression::add_step(vec)` → extend with the cheapest voicing

## Install

```bash
cargo add fleet-midi-harmonizer
```

## Ecosystem Role

In SuperInstance, `fleet-midi-harmonizer` is the bridge between:
- **ternary agents** (which output {-1, 0, +1} decisions) and **musical output** (MIDI harmonization)
- **spreadsheet-engine** cells (which can contain ternary values) and **audible music**

## License

MIT
