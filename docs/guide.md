# heading-kind guide

## Why the kinds stay separate

True heading and magnetic heading are different measurements. A VHW sentence can carry both. HDG carries magnetic heading. HDT carries true heading. The stored unit is tenths of a degree in each case. The kind is the predicate name.

`nmea-quantity` maps `heading_e1deg` and `heading_mag_e1deg` with the same scale `1/10` and the same catalog unit `°`. That map names the unit. It does not name the heading kind. `heading-kind` names the kind and refuses a mix.

## Caller job

1. Lift the sentence with the caller's lifter.
2. If the lift is rejected, record reject. Do not invent a heading.
3. Pass each present heading predicate with its stored integer.
4. Call `kind_of_pred` or `admit_same_kind`.
5. On `MixedKinds`, keep true heading and magnetic heading as two facts.

This library does not call `nmea-vhw`, `nmea-hdg`, `nmea-quantity`, or a true-heading arithmetic crate. Those crates stay separate. Published `nmea-vhw` 0.1.0 and `nmea-quantity` 0.1.0 are the contracts this crate names. A later HDT lifter that emits `heading_e1deg` is still true heading.

## Mix rules

| Facts | Result |
|---|---|
| one or more `heading_e1deg` with the same integer | true heading |
| one or more `heading_mag_e1deg` with the same integer | magnetic heading |
| `heading_e1deg` with `heading_mag_e1deg` | refusal: mixed kinds |
| two true headings with different integers | refusal: disagreeing values |
| no heading fact | refusal: empty, not zero |
| integer outside `0..=3600` | refusal: out of range |

An empty VHW true-heading field emits no `heading_e1deg` fact. A missing heading is not zero. This crate does not invent the missing kind.

## Worked VHW mix

`$GPVHW,100.5,T,105.5,M,10.5,N,19.4,K*4F` lifts true heading `1005` and magnetic heading `1055`.

```rust
use heading_kind::{admit_same_kind, KindError, HeadingKind};

assert_eq!(
    admit_same_kind(&[("heading_e1deg", 1005), ("heading_mag_e1deg", 1055)]),
    Err(KindError::MixedKinds {
        left: HeadingKind::True,
        right: HeadingKind::Magnetic,
    })
);
```

A later query that needs one heading must name which kind it wants. It must not average the two integers.

## Worked degree map

`heading_e1deg` `1005` and `heading_mag_e1deg` `1055` both map to tenths of a catalog degree. After that map they are still different kinds.

```rust
use heading_kind::{shared_degree_unit_does_not_collapse, KindError, HeadingKind};

assert_eq!(
    shared_degree_unit_does_not_collapse(),
    Err(KindError::MixedKinds {
        left: HeadingKind::True,
        right: HeadingKind::Magnetic,
    })
);
```

## Computed true heading

True heading computed from magnetic heading and variation is a derived integer. Labeling that integer `heading_e1deg` is refused. The derived integer may still be true heading as arithmetic. It is not a lifted HDT or VHW true-heading fact.

## Integers

Keep `stored_e1deg` as the lifted integer. Do not round-trip it through floating point before a later equality check. Heading `100.5` degrees is `1005`, not `100.5`.
