# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.2](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.3.1...slackers_unit_macro-v0.3.2) - 2026-12-12

### Added

- implement default backer for units
- implement default backing type
- implement min helper function
- implement AddAssign and SubAssign
- implement pretty printer for ParseError mismatched vector
- implement control over what prefixes print
- make serialization pick appropriate prefix

### Fixed

- move ParseError debug printing out of serde impl
- make unit `` have a dimension of 0
- make codegen deterministic
- *(pretty printer)* fix power not applying during prefix selection
- goofy multiplication n such
- fix shitty operator precedence
- fix negative exponent bugs
- fix unit multiplier not applying

### Other

- pp tests

## [0.3.1](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.3.0...slackers_unit_macro-v0.3.1) - 2026-12-01

### Fixed

- fix bad serde path

## [0.3.0](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.2.1...slackers_unit_macro-v0.3.0) - 2026-12-01

### Added

- scientific notation in runtime parser
- serde support

### Fixed

- [**breaking**] remove fraction support
- harden runtime parser against pow overflows
- harden against overflows
- fix runtime parser power handling
- fix `0.1m^3` parsing as `(0.1m)^3` in unit macro
- tentative fix for bad multiplication handling in pretty printer
- fix pretty printer incorrectly applying multipliers
- fix faulty power handling

### Other

- Merge pull request #55 from Slacker201/dev

## [0.2.1](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.2.0...slackers_unit_macro-v0.2.1) - 2026-11-30

### Added

- implement runtime parser
- implement getters for prefix metadata
- implement getter for unit multiplier
- implement runtime metadata getters for units
- *(validation)* implement minimum base count, no derived base checks
- improve macro hygiene
- implement better debug print

### Fixed

- fix infinite recursion in trait impl
- fix no declared prefixes causing codegen issues
- fix prefix_classes declaration allowed to be anywhere in prefix definition
- *(validation)* make graph cycle detection ordering deterministic
- make feature flags affect `Unit` macro construction
- fix typenum hardcoded
- fix the `Unit` constructor requiring a Ratio
- make precision features set precision

### Other

- rename get bitmap function
- basic docs for `unit` and `ut`
- implement better generic names
- *(cleanup)* clippy + fmt
- deduplicate unit vector code

## [0.2.0](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.11...slackers_unit_macro-v0.2.0) - 2026-11-27

### Added

- implement support for prefix classes
- deny numbers inside `ut` macro
- feat! implement `ut!` parser for types
- implement PartialEq, Eq, PartialOrd, Ord, and Hash for Unit
- implement support for dimensionless units
- *(parser)* implement support for scientific notation
- *(compile parsing)* implement basic compile time parsing
- *(compile time parser)* implement system context transfer
- *(parsing)* implement prefix parsing in equality resolution
- *(parser)* require multiplier for prefixes
- *(codegen)* implement codegen for `Unit` definition, and all 4 arith ops
- *(parsing)* implement duplicate prefix alias warning
- implement basic validation pipeline
- implement full dsl parser
- *(compile parser)* implement power and `1m` notation in unit! macro
- *(number parsing)* add support for fractions for unit! macro

### Fixed

- make fully no-std
- fix dimensionless units being a compile error
- *(serializer)* fix off by 25 bug
- bubble alias errors

### Other

- refactor new_with_all to use Default::default
- remove serialization check
- debug round trip assertion for context transfer
- remove debug logging
- implement caching for unit context across `unit!` invocations
- *(cleanup)* appy fmt and clippy
- apply fmt and clippy
- *(cleanup)* apply clippy and fmt
- make prefix def use `Aliases` method to add aliases to registry
- implement default for `PrefixTrie`
- apply fmt
- [**breaking**] start rewrite
- implement caching for unit! macro
- implement bytestring context transfer
- *(macro)* implement more efficient context transfer architecture
- fmt
- expand `UnitContext` for later optimisations
- reorganize unit! macro parsing

## [0.1.11](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.10...slackers_unit_macro-v0.1.11) - 2026-11-11

### Fixed

- *(runtime parser)* fix incorrectly adding vectors when dividing

## [0.1.10](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.9...slackers_unit_macro-v0.1.10) - 2026-11-11

### Added

- *(runtime parser)* implement number suffix parsing with inferred multiply

### Fixed

- *(generator)* fix generated div impl adding unit vectors
- *(generator)* add arith bounds to backing repr for arith impls

### Other

- better error message for missing default representation declaration
- make rust analyzer default to braces for system! macro

## [0.1.9](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.8...slackers_unit_macro-v0.1.9) - 2026-11-10

### Added

- *(runtime parser)* implement basic mul and div parsing

### Fixed

- *(runtime parser)* make suffix parser return correct remainder
- *(runtime parser)* fix runtime parser hardcoding 256B ratio

### Other

- reset default converter feature, cleanup backer trait
- *(runtime parser)* refactor runtime parser

## [0.1.8](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.7...slackers_unit_macro-v0.1.8) - 2026-11-09

### Fixed

- make generated code reflect converter features

## [0.1.7](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.6...slackers_unit_macro-v0.1.7) - 2026-11-09

### Added

- *(unit conversion)* implement features for 1,2,4,8,16,32,64,128,256 byte integer ratio for prefix conversion
- feat(unit conversion):

### Other

- Merge pull request #27 from Slacker201/dev

## [0.1.6](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.5...slackers_unit_macro-v0.1.6) - 2026-11-09

### Other

- implement build fail tests for empty system, dup abbrev, dup units, undefined base unit

## [0.1.5](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.4...slackers_unit_macro-v0.1.5) - 2026-11-09

### Added

- implement default representation field
- *(generator)* increased macro hygiege

## [0.1.4](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.3...slackers_unit_macro-v0.1.4) - 2026-11-08

### Added

- *(generator)* make `unit!` work regardless of where system! is declared, so long as it is reachable
- *(generator)* make generation more hygienic

### Fixed

- *(changelog)* fix dup entries

### Other

- Update CHANGELOG.md
- release v0.1.4
- release v0.1.4
- prep 0.1.4
- release v0.1.3

## [0.1.3](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.1...slackers_unit_macro-v0.1.3) - 2026-11-07

### Added

- rewrite to use Ratio over fastnum::Dec512
- *(runtime parser)* implement better error messages
- *(macro)* implement support for generic backers

### Fixed

- *(unit macro)* fix off by 1 parsing
- *(repo url)* fix repo url
- *(validator)* make validator use declaration order for base-type mapping
- *(generator)* make `Unit` struct actually use B as backer type
- *(parser)* make words sharing the same prefix not overwrite each other
- *(generator)* fix None prefix type being emitted multiple times
- *(compile time parser)* fix bad error
- *(parser)* apply prefix, group power, and sign
- *(generator)* replace old library name with correct path

### Other

- bump version
- release
- remove eprintln
- *(generator)* remove translation tables
- *(generator)* rename variable to be clearer
- update. also versioning is goofy rn
- apply fmt and clippy
- rename functions for clarity
- add explanation for unsafe usage
- *(runtime parser)* refactor runtime parser to decrease bug surface and increase efficiency
- Merge branch 'main' into bug-fix-one
- release v0.1.2
- release

## [0.1.2](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.1...slackers_unit_macro-v0.1.2) - 2026-11-07

### Added

- rewrite to use Ratio over fastnum::Dec512
- *(runtime parser)* implement better error messages
- *(macro)* implement support for generic backers

### Fixed

- *(unit macro)* fix off by 1 parsing
- *(repo url)* fix repo url
- *(validator)* make validator use declaration order for base-type mapping
- *(generator)* make `Unit` struct actually use B as backer type
- *(parser)* make words sharing the same prefix not overwrite each other
- *(generator)* fix None prefix type being emitted multiple times
- *(compile time parser)* fix bad error
- *(parser)* apply prefix, group power, and sign
- *(generator)* replace old library name with correct path

### Other

- remove eprintln
- *(generator)* remove translation tables
- *(generator)* rename variable to be clearer
- update. also versioning is goofy rn
- apply fmt and clippy
- rename functions for clarity
- add explanation for unsafe usage
- *(runtime parser)* refactor runtime parser to decrease bug surface and increase efficiency
- Merge branch 'main' into bug-fix-one
- release v0.1.2
- release

## [0.1.1](https://github.com/Slacker201/slackers_units/compare/slackers_unit_macro-v0.1.0...slackers_unit_macro-v0.1.1) - 2026-11-05

### Added

- *(macro)* implement support for generic backers

### Fixed

- *(validator)* make validator use declaration order for base-type mapping
- *(generator)* make `Unit` struct actually use B as backer type
- *(parser)* make words sharing the same prefix not overwrite each other
- *(generator)* fix None prefix type being emitted multiple times
- *(compile time parser)* fix bad error
- *(parser)* apply prefix, group power, and sign
- *(generator)* replace old library name with correct path

## [0.1.0](https://github.com/Slacker201/slackers_si_units/releases/tag/slackers_unit_macro-v0.1.0) - 2026-11-03

### Other

- rename crates for 0.1.0 release
