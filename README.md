# heading-kind

`heading-kind` names true heading and magnetic heading as separate kinds and refuses a mix. `heading_e1deg` is true heading. `heading_mag_e1deg` is magnetic heading. Both are integer tenths of a degree.

This crate does not parse NMEA and does not open a serial port. The caller lifts first and passes predicate names with stored integers.

Published `nmea-vhw` 0.1.0 emits both `heading_e1deg` and `heading_mag_e1deg`. Published `nmea-quantity` 0.1.0 maps both predicates to catalog degrees. That shared unit does not make them the same heading. This crate refuses to treat those two predicates as one heading.

This is an independent crate. The library has no dependencies.

## Install

The library name is `heading_kind`.

```rust
use heading_kind::{admit_same_kind, kind_of_pred, HeadingKind, KindError};

assert_eq!(kind_of_pred("heading_e1deg"), Ok(HeadingKind::True));
assert_eq!(kind_of_pred("heading_mag_e1deg"), Ok(HeadingKind::Magnetic));

match admit_same_kind(&[("heading_e1deg", 1005), ("heading_mag_e1deg", 1055)]) {
    Ok(fact) => println!("{} {}", fact.kind, fact.stored_e1deg),
    Err(KindError::MixedKinds { left, right }) => {
        println!("refused: mixed heading kinds {left} and {right}")
    }
    Err(reason) => println!("refused: {reason}"),
}
```

## Level 1 — name the kind

| Predicate | Kind |
|---|---|
| `heading_e1deg` | true |
| `heading_mag_e1deg` | magnetic |

`cog_e1deg` is course, not a heading kind. `wind_angle_e1deg` is not a heading kind.

A VHW lift of true heading `100.5` and magnetic heading `105.5` stores `1005` and `1055`. Those integers stay integers.

## Level 2 — refuse a mix

| Call | Result |
|---|---|
| `admit_same_kind(&[("heading_e1deg", 1005), ("heading_e1deg", 1005)])` | true heading `1005` |
| `admit_same_kind(&[("heading_mag_e1deg", 1055), ("heading_mag_e1deg", 1055)])` | magnetic heading `1055` |
| `admit_same_kind(&[("heading_e1deg", 1005), ("heading_mag_e1deg", 1055)])` | `MixedKinds` |
| `admit_same_kind(&[("heading_e1deg", 1234), ("heading_mag_e1deg", 1234)])` | `MixedKinds` |
| `admit_same_kind(&[])` | `Empty`, not zero |

Equal integers of different kinds still refuse. Mapping both predicates to `°` does not collapse the kinds.

## Level 3 — computed true heading is not a lifted fact

A computed true heading from magnetic heading and a variation pair is arithmetic. It is not an HDT fact and it is not `heading_e1deg`. Labeling that integer `heading_e1deg` returns `ComputedLabeledAsLifted`.

The caller lifts first. This crate consumes predicate names. It does not call a lifter.

## Level 4 — what a successful admit does not prove

An admitted true heading does not show that a magnetic heading was absent. An admitted magnetic heading does not show that variation was applied. A shared degree unit does not show that the two predicates are the same heading. A computed true heading does not show that an HDT sentence arrived.

The tests refuse a VHW true-and-magnetic mix, keep two true headings of the same integer, refuse a computed result labeled `heading_e1deg`, and keep course outside the heading kinds.

## For agents

1. Lift first. Pass `heading_e1deg` or `heading_mag_e1deg` with the stored integer.
2. Do not treat those two predicates as the same heading because both map to degrees.
3. On `MixedKinds`, keep the two facts separate. Do not pick one integer.
4. Do not label a computed true heading `heading_e1deg`.
5. Read [docs/guide.md](docs/guide.md) for the mix rules and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
