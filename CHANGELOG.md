# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.0](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.5.1...slackers_units-v0.6.0) - 2026-12-12

### Added

- implement default backer for units
- implement default backing type
- implement min helper function
- implement AddAssign and SubAssign
- implement pretty printer for ParseError mismatched vector
- implement control over what prefixes print
- make serialization pick appropriate prefix
- [**breaking**] make serialization not require Debug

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

## [0.5.1](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.5.0...slackers_units-v0.5.1) - 2026-12-01

### Fixed

- fix bad serde path

### Other

- Merge pull request #57 from Slacker201/dev

## [0.5.0](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.4.1...slackers_units-v0.5.0) - 2026-12-01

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

- bump version
- Merge pull request #56 from Slacker201/dev
- Merge pull request #55 from Slacker201/dev

## [0.4.1](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.4.0...slackers_units-v0.4.1) - 2026-11-30

### Added

- implement runtime parser
- const prefix trie parser
- implement getters for prefix metadata
- implement getter for unit multiplier
- implement runtime metadata getters for units

### Fixed

- fix infinite recursion in trait impl
- fix no declared prefixes causing codegen issues
- fix prefix_classes declaration allowed to be anywhere in prefix definition
- fix denom sign on overflow being based on numer sign

### Other

- Merge pull request #52 from Slacker201/dev
- rename get bitmap function
- update todo
- test for prefix_classes data being anywhere in prefix definition
- make testing crate tests run on `cargo test`
- implement basic compile fail/succeed tests
- basic tests

## [0.4.0](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.3.3...slackers_units-v0.4.0) - 2026-11-27

### Other

- bump macro crate ver
- release 0.4.0 because release-plz didnt catch

## [0.3.3](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.3.2...slackers_units-v0.3.3) - 2026-11-27

### Added

- feat! implement `ut!` parser for types
- *(compile parsing)* implement basic compile time parsing
- *(number parsing)* add support for fractions for unit! macro

### Other

- basic prefix correctness test
- implement caching for unit! macro
- fix unused macro warning
- *(macro)* implement more efficient context transfer architecture
- todo
- clean up warnings in tests

## [0.3.2](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.3.1...slackers_units-v0.3.2) - 2026-11-11

### Fixed

- *(runtime parser)* fix incorrectly adding vectors when dividing

### Other

- runtime parser test coverage
- implement basic arith tests

## [0.3.1](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.3.0...slackers_units-v0.3.1) - 2026-11-11

### Other

- updated the following local packages: slackers_unit_macro

## [0.3.0](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.2.4...slackers_units-v0.3.0) - 2026-11-10

### Added

- *(runtime parser)* implement basic mul and div parsing

### Fixed

- *(runtime parser)* fix runtime parser hardcoding 256B ratio

### Other

- reset default converter feature, cleanup backer trait
- update rust.yml settings

## [0.2.4](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.2.3...slackers_units-v0.2.4) - 2026-11-10

### Other

- update ci

## [0.2.3](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.2.2...slackers_units-v0.2.3) - 2026-11-09

### Fixed

- make generated code reflect converter features

### Other

- more tests

## [0.2.2](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.2.1...slackers_units-v0.2.2) - 2026-11-09

### Added

- *(unit conversion)* implement features for 1,2,4,8,16,32,64,128,256 byte integer ratio for prefix conversion
- feat(unit conversion):

### Other

- Merge pull request #27 from Slacker201/dev

## [0.2.1](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.2.0...slackers_units-v0.2.1) - 2026-11-09

### Other

- Merge pull request #25 from Slacker201/fixes
- implement build fail tests for empty system, dup abbrev, dup units, undefined base unit

## [0.2.0](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.6...slackers_units-v0.2.0) - 2026-11-09

### Added

- implement identity conversion

### Other

- [**breaking**] fix tests. breaking cuz i forgot b4
- Create rust.yml

## [0.1.6](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.5...slackers_units-v0.1.6) - 2026-11-09

### Added

- implement default representation field

## [0.1.5](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.4...slackers_units-v0.1.5) - 2026-11-08

### Other

- implement prefix multiplier test

## [0.1.4](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.3...slackers_units-v0.1.4) - 2026-11-08

### Added

- *(ci)* implement ci v1

### Fixed

- update changelog again
- *(ci)* try and fix ci

### Other

- Update CHANGELOG.md
- release v0.1.4
- release v0.1.4
- prep 0.1.4
- release v0.1.3

## [0.1.3](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.1...slackers_units-v0.1.3) - 2026-11-07

### Added

- rewrite to use Ratio over fastnum::Dec512
- *(macro)* implement support for generic backers

### Fixed

- *(unit macro)* fix off by 1 parsing

### Other

- bump version
- release
- update. also versioning is goofy rn
- *(runtime parser)* refactor runtime parser to decrease bug surface and increase efficiency
- Merge branch 'main' into bug-fix-one
- release v0.1.2
- release

## [0.1.2](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.1...slackers_units-v0.1.2) - 2026-11-07

### Added

- rewrite to use Ratio over fastnum::Dec512

### Fixed

- *(unit macro)* fix off by 1 parsing

### Other

- update. also versioning is goofy rn
- *(runtime parser)* refactor runtime parser to decrease bug surface and increase efficiency
- Merge branch 'main' into bug-fix-one
- release v0.1.2

## [0.1.1](https://github.com/Slacker201/slackers_units/compare/slackers_units-v0.1.0...slackers_units-v0.1.1) - 2026-11-05

### Added

- *(macro)* implement support for generic backers

## [0.1.0](https://github.com/Slacker201/slackers_si_units/releases/tag/slackers_units-v0.1.0) - 2026-11-03

### Added

- *(macro)* implement super basic compile time unit parser macro
- *(macro)* implement stub for `unit` macro rewrite
- *(macro)* implement basic `unit!` macro
- *(generator)* implement is_prefixable for runtime parser
- *(generator)* implement generation of the Unit type
- *(validator)* make validation return `ValidatedSystem` with extra metadata
- *(generator)* hook up parser generator to main lib exports
- *(span)* implement spans for all types in `system!` macro
- *(types)* [**breaking**] basic algebraic type system
- *(serialization)* implement serialization and deserialization for backers that support it
- *(macro)* implement support for Unit types
- *(backers)* implement Backer for FixedI128<U8/U16/U32/U64/U96>
- *(unit types)* implement macro for generating unit types
- *(f64 backer)* implement basic support for f64 backers
- *(unit macro)* implement basic macro parsing

### Fixed

- *(serde)* add serde/derive to serde feature

### Other

- rename crates for 0.1.0 release
- *(cleanup)* apply fmt and clippy
- [**breaking**] delete old library code
- *(macro)* [**breaking**] move si_unit_parser_macros implementation in si_unit_macro
- implement ast
- release
- add serde dep
- release
- *(version)* bump version
- *(deps)* fix typo
- *(deps)* add description
- *(licence)* add licence
- *(deps)* add version to deps
- *(dev testing)* remove testing crate
- *(dev testing)* ignore test crate
- chore(fmt)
- *(dependencies)* added and re-exported the dependancies
- *(types)* init types crate
- initial commit
