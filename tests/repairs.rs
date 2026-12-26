use fleet_midi_harmonizer::*;

fn pcs(v: &Voice) -> Vec<u8> {
    let mut p: Vec<u8> = v.to_array_satb().iter().map(|n| n % 12).collect();
    p.sort();
    p.dedup();
    p
}

/// Fixed seed: every voiced note belongs to the chord, and every chord tone sounds.
#[test]
fn voiced_notes_are_the_chord() {
    let mut seed = 3u64;
    for key in 0..12 {
        for mode in [Mode::Major, Mode::Minor] {
            let mut p = ChordProgression::new(HarmonicContext::new(key, mode));
            for _ in 0..8 {
                let v: Vec<i8> = (0..2)
                    .map(|_| {
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        ((seed >> 33) % 3) as i8 - 1
                    })
                    .collect();
                let step = p.add_step(v).unwrap();
                let mut want = step.chord.pitch_classes();
                want.sort();
                assert_eq!(pcs(&step.voice), want, "{step}");
                assert!(step.voice.in_range() && step.voice.no_crossing(), "{step}");
                assert_eq!(step.voice.bass % 12, step.chord.root);
            }
        }
    }
}

#[test]
fn roman_numerals_follow_the_key() {
    let n = |root, q, key| Chord::new(root, q).roman_numeral(key, Mode::Major);
    assert_eq!(n(2, ChordQuality::Major, 7), "V");
    assert_eq!(n(9, ChordQuality::Minor, 0), "vi");
    assert_eq!(n(11, ChordQuality::Diminished, 0), "vii°");
    assert_eq!(n(7, ChordQuality::Dominant7, 0), "V7");
}

#[test]
fn contrary_motion_is_not_parallel() {
    // Soprano and bass: a fifth moving outward to a twelfth.
    let a = Voice::new(67, 64, 60, 48);
    let b = Voice::new(69, 65, 57, 38);
    assert_eq!((a.soprano - a.bass) % 12, 7);
    assert_eq!((b.soprano - b.bass) % 12, 7);
    let found = CounterpointRules::c_major().check_parallel_motion(&a, &b);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn minor_seventh_has_no_tritone() {
    assert!(!ChordQuality::Minor7.has_tritone());
    assert!(ChordQuality::HalfDim7.has_tritone());
}

#[test]
fn out_of_range_fields_do_not_panic() {
    let c = Chord {
        root: 255,
        quality: ChordQuality::Major,
        bass_pc: Some(200),
    };
    let _ = (c.to_string(), c.pitch_classes(), c.voice_around(255));
    let _ = CounterpointRules::for_key(255);
    let ctx = HarmonicContext {
        key_root: 255,
        mode: Mode::Major,
        tension_budget: 0.5,
    };
    let _ = ChordProgression::new(ctx).to_string();
}
