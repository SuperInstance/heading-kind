# heading-kind agent contract

## Call

- `kind_of_pred(pred) -> Result<HeadingKind, KindError>`
- `admit_one(pred, stored_e1deg) -> Result<HeadingFact, KindError>`
- `admit_same_kind(facts) -> Result<HeadingFact, KindError>`
- `refuse_mix(pred_a, pred_b) -> Result<HeadingKind, KindError>`
- `shared_degree_unit_does_not_collapse() -> Result<(), KindError>`
- `refuse_computed_as_lifted(pred) -> Result<(), KindError>`
- `PRED_TRUE` is `heading_e1deg`
- `PRED_MAGNETIC` is `heading_mag_e1deg`
- `HEADING_MAX_E1DEG` is `3600`
- `HeadingKind::True` and `HeadingKind::Magnetic`

The caller lifts first. Pass predicate names and stored integers. Do not parse NMEA here. Do not open a serial port.

## Success

`Ok(HeadingFact)` means every fact in the set shared one kind and one stored integer.

| Predicate | Kind |
|---|---|
| `heading_e1deg` | `HeadingKind::True` |
| `heading_mag_e1deg` | `HeadingKind::Magnetic` |

Two `heading_e1deg` facts with the same integer admit true heading.

## Failure

| Error | Meaning |
|---|---|
| `KindError::UnknownPredicate` | the predicate is not a heading kind. `cog_e1deg` is course. |
| `KindError::MixedKinds` | true heading and magnetic heading were presented as one heading |
| `KindError::DisagreeingValues` | two facts of the same kind carried different integers |
| `KindError::Empty` | no heading fact was present. Missing is not zero. |
| `KindError::OutOfRange` | the stored integer was outside `0..=3600` |
| `KindError::ComputedLabeledAsLifted` | a computed true-heading integer was labeled `heading_e1deg` |

On any error, emit no single heading. Do not pick true heading over magnetic heading. Do not retry a mix as true heading.

## Invariants

- True heading and magnetic heading stay separate.
- `nmea-vhw` emits both `heading_e1deg` and `heading_mag_e1deg`.
- `nmea-quantity` maps both predicates to degrees. The shared unit does not collapse the kinds.
- Equal integers of different kinds still refuse.
- A missing heading is not zero.
- A computed true heading is not a lifted `heading_e1deg` fact.
- Integers stay integers. Do not round-trip them through floating point.
- This crate does not convert heading kinds and does not apply variation.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter, mapping catalog units, applying variation, emitting an HDT fact, treating course as heading, and any change to `nmea-vhw`, `nmea-hdg`, `nmea-quantity`, or a true-heading arithmetic crate.

## does-not-prove

An admitted true heading does not prove that magnetic heading was absent.

An admitted magnetic heading does not prove that variation was applied.

A shared catalog degree unit does not prove that `heading_e1deg` and `heading_mag_e1deg` are the same heading.

A computed true heading does not prove that an HDT sentence arrived.

A successful admit does not prove that the compass is certified.
