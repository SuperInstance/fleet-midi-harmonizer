# Changelog
All notable changes will be documented here.
## [0.2.0]
### Fixed
- Voiced notes always belong to the chord (notes were clamped into range, changing their pitch).
- Roman numerals follow the key and use the usual case and symbols.
- Contrary motion is not reported as parallel; a minor seventh has no tritone.
- Large values in public fields no longer overflow.

### Changed (breaking)
- `ChordProgression::generate` returns `Result` instead of skipping bad vectors.
- New `Chord::voicings`.

## [0.1.0] - 2026-06-08
### Added
- Initial release
