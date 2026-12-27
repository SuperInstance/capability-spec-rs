# Changelog
All notable changes to this project will be documented in this file.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.0]
### Changed
- `SemVer::is_compatible` now counts the patch number: 1.2.0 no longer satisfies 1.2.5.
- A confidence outside [0, 1] gives a NaN ("not known") score instead of being used.
### Fixed
- A `last_used` value with a multi-byte character near position 10 no longer panics.
- `rank_capabilities` and `lowest_common_ancestor` give the same answer on every run.

## [0.2.0] - 2026-06-08
### Added
- Production maturity: CI pipeline, doc comments, examples

## [0.1.0] - 2026-06-07
### Added
- Initial release
