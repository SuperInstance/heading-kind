//! Keep true heading and magnetic heading as separate kinds.
//!
//! `heading_e1deg` is true heading. `heading_mag_e1deg` is magnetic
//! heading. Both are integer tenths of a degree. A mapper that sends
//! both predicates to catalog degrees does not make them the same
//! heading. This crate refuses that mix.
//!
//! The caller lifts first and passes predicate names and integers.
//! This crate does not parse NMEA and does not open a serial port.
//!
//! ```
//! use heading_kind::{admit_same_kind, kind_of_pred, HeadingKind, KindError};
//!
//! assert_eq!(kind_of_pred("heading_e1deg"), Ok(HeadingKind::True));
//! assert_eq!(kind_of_pred("heading_mag_e1deg"), Ok(HeadingKind::Magnetic));
//! assert_eq!(
//!     admit_same_kind(&[("heading_e1deg", 1005), ("heading_mag_e1deg", 1055)]),
//!     Err(KindError::MixedKinds {
//!         left: HeadingKind::True,
//!         right: HeadingKind::Magnetic,
//!     })
//! );
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Predicate for lifted true heading, integer tenths of a degree.
pub const PRED_TRUE: &str = "heading_e1deg";
/// Predicate for lifted magnetic heading, integer tenths of a degree.
pub const PRED_MAGNETIC: &str = "heading_mag_e1deg";
/// Catalog degree symbol used when both heading predicates are mapped.
/// The shared unit does not collapse the two kinds.
pub const UNIT_DEGREE: &str = "°";
/// Inclusive heading cap in tenths of a degree, matching the VHW lifter.
pub const HEADING_MAX_E1DEG: i64 = 3600;

/// True heading and magnetic heading stay separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeadingKind {
    /// Lifted true heading. Predicate `heading_e1deg`.
    True,
    /// Lifted magnetic heading. Predicate `heading_mag_e1deg`.
    Magnetic,
}

impl HeadingKind {
    /// Predicate name for this kind.
    pub const fn pred(self) -> &'static str {
        match self {
            HeadingKind::True => PRED_TRUE,
            HeadingKind::Magnetic => PRED_MAGNETIC,
        }
    }

    /// Stable name: `true` or `magnetic`.
    pub const fn name(self) -> &'static str {
        match self {
            HeadingKind::True => "true",
            HeadingKind::Magnetic => "magnetic",
        }
    }
}

impl fmt::Display for HeadingKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One admitted heading fact. The stored integer is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadingFact {
    pub pred: &'static str,
    pub stored_e1deg: i64,
    pub kind: HeadingKind,
}

/// Why a heading kind check was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KindError {
    /// The predicate is not a heading kind this crate names.
    UnknownPredicate(String),
    /// True heading and magnetic heading were presented as one heading.
    MixedKinds {
        left: HeadingKind,
        right: HeadingKind,
    },
    /// Two facts of the same kind carried different integers.
    DisagreeingValues {
        kind: HeadingKind,
        left: i64,
        right: i64,
    },
    /// No heading fact was present. Missing is not zero.
    Empty,
    /// The stored integer was outside `0..=3600`.
    OutOfRange(i64),
    /// A computed true-heading integer was labeled `heading_e1deg`.
    ComputedLabeledAsLifted { pred: String },
}

impl fmt::Display for KindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KindError::UnknownPredicate(pred) => write!(f, "unknown heading predicate {pred}"),
            KindError::MixedKinds { left, right } => {
                write!(f, "mixed heading kinds {left} and {right}")
            }
            KindError::DisagreeingValues { kind, left, right } => {
                write!(f, "disagreeing {kind} heading values {left} and {right}")
            }
            KindError::Empty => write!(f, "missing heading fact"),
            KindError::OutOfRange(value) => write!(f, "heading out of range {value}"),
            KindError::ComputedLabeledAsLifted { pred } => {
                write!(f, "computed true heading labeled {pred}")
            }
        }
    }
}

impl std::error::Error for KindError {}

/// Name the kind of a heading predicate.
///
/// `heading_e1deg` is [`HeadingKind::True`]. `heading_mag_e1deg` is
/// [`HeadingKind::Magnetic`]. Course `cog_e1deg` is not a heading kind.
pub fn kind_of_pred(pred: &str) -> Result<HeadingKind, KindError> {
    match pred {
        PRED_TRUE => Ok(HeadingKind::True),
        PRED_MAGNETIC => Ok(HeadingKind::Magnetic),
        other => Err(KindError::UnknownPredicate(other.to_string())),
    }
}

/// Admit one lifted heading integer under its predicate.
pub fn admit_one(pred: &str, stored_e1deg: i64) -> Result<HeadingFact, KindError> {
    let kind = kind_of_pred(pred)?;
    if !(0..=HEADING_MAX_E1DEG).contains(&stored_e1deg) {
        return Err(KindError::OutOfRange(stored_e1deg));
    }
    Ok(HeadingFact {
        pred: kind.pred(),
        stored_e1deg,
        kind,
    })
}

/// Admit a set of heading facts only when every fact shares one kind
/// and one stored integer.
///
/// `heading_e1deg` with `heading_mag_e1deg` is [`KindError::MixedKinds`],
/// even when both integers would map to catalog degrees. Two
/// `heading_e1deg` facts with the same integer admit true heading.
/// An empty set is [`KindError::Empty`], not zero.
pub fn admit_same_kind(facts: &[(&str, i64)]) -> Result<HeadingFact, KindError> {
    let Some((first_pred, first_value)) = facts.first().copied() else {
        return Err(KindError::Empty);
    };
    let admitted = admit_one(first_pred, first_value)?;
    for (pred, value) in facts.iter().copied().skip(1) {
        let next = admit_one(pred, value)?;
        if next.kind != admitted.kind {
            return Err(KindError::MixedKinds {
                left: admitted.kind,
                right: next.kind,
            });
        }
        if next.stored_e1deg != admitted.stored_e1deg {
            return Err(KindError::DisagreeingValues {
                kind: admitted.kind,
                left: admitted.stored_e1deg,
                right: next.stored_e1deg,
            });
        }
    }
    Ok(admitted)
}

/// Refuse treating two predicates as the same heading when their kinds
/// differ. A shared catalog degree unit is not a kind match.
pub fn refuse_mix(pred_a: &str, pred_b: &str) -> Result<HeadingKind, KindError> {
    let left = kind_of_pred(pred_a)?;
    let right = kind_of_pred(pred_b)?;
    if left != right {
        return Err(KindError::MixedKinds { left, right });
    }
    Ok(left)
}

/// Both heading predicates map to catalog degrees. That shared unit
/// does not make `heading_e1deg` and `heading_mag_e1deg` the same heading.
pub fn shared_degree_unit_does_not_collapse() -> Result<(), KindError> {
    refuse_mix(PRED_TRUE, PRED_MAGNETIC).map(|_| ())
}

/// A computed true-heading integer is arithmetic on magnetic heading
/// and variation. It is not a lifted `heading_e1deg` fact. Labeling
/// that integer `heading_e1deg` is refused.
pub fn refuse_computed_as_lifted(pred: &str) -> Result<(), KindError> {
    if pred == PRED_TRUE {
        return Err(KindError::ComputedLabeledAsLifted {
            pred: pred.to_string(),
        });
    }
    Err(KindError::UnknownPredicate(pred.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn true_and_magnetic_predicates_are_distinct_kinds() {
        assert_eq!(kind_of_pred(PRED_TRUE), Ok(HeadingKind::True));
        assert_eq!(kind_of_pred(PRED_MAGNETIC), Ok(HeadingKind::Magnetic));
        assert_ne!(HeadingKind::True, HeadingKind::Magnetic);
        assert_ne!(PRED_TRUE, PRED_MAGNETIC);
    }

    #[test]
    fn mix_of_true_and_magnetic_is_refused() {
        assert_eq!(
            refuse_mix(PRED_TRUE, PRED_MAGNETIC),
            Err(KindError::MixedKinds {
                left: HeadingKind::True,
                right: HeadingKind::Magnetic,
            })
        );
        assert_eq!(
            admit_same_kind(&[(PRED_TRUE, 1005), (PRED_MAGNETIC, 1055)]),
            Err(KindError::MixedKinds {
                left: HeadingKind::True,
                right: HeadingKind::Magnetic,
            })
        );
    }

    #[test]
    fn two_true_headings_with_the_same_integer_admit() {
        let fact = admit_same_kind(&[(PRED_TRUE, 1005), (PRED_TRUE, 1005)]).unwrap();
        assert_eq!(fact.kind, HeadingKind::True);
        assert_eq!(fact.stored_e1deg, 1005);
        assert_eq!(fact.pred, PRED_TRUE);
    }

    #[test]
    fn shared_degree_mapping_does_not_collapse_kinds() {
        assert_eq!(
            shared_degree_unit_does_not_collapse(),
            Err(KindError::MixedKinds {
                left: HeadingKind::True,
                right: HeadingKind::Magnetic,
            })
        );
        assert_eq!(UNIT_DEGREE, "°");
    }

    #[test]
    fn computed_true_heading_labeled_heading_e1deg_is_refused() {
        assert_eq!(
            refuse_computed_as_lifted(PRED_TRUE),
            Err(KindError::ComputedLabeledAsLifted {
                pred: PRED_TRUE.to_string(),
            })
        );
    }

    #[test]
    fn course_is_not_a_heading_kind() {
        assert_eq!(
            kind_of_pred("cog_e1deg"),
            Err(KindError::UnknownPredicate("cog_e1deg".into()))
        );
    }

    #[test]
    fn empty_set_is_refused_and_is_not_zero() {
        assert_eq!(admit_same_kind(&[]), Err(KindError::Empty));
        assert_ne!(admit_same_kind(&[]), admit_one(PRED_TRUE, 0));
    }

    #[test]
    fn disagreeing_true_headings_are_refused() {
        assert_eq!(
            admit_same_kind(&[(PRED_TRUE, 1005), (PRED_TRUE, 1010)]),
            Err(KindError::DisagreeingValues {
                kind: HeadingKind::True,
                left: 1005,
                right: 1010,
            })
        );
    }

    #[test]
    fn heading_outside_cap_is_refused() {
        assert_eq!(admit_one(PRED_TRUE, 3601), Err(KindError::OutOfRange(3601)));
        assert_eq!(admit_one(PRED_MAGNETIC, -1), Err(KindError::OutOfRange(-1)));
        assert!(admit_one(PRED_TRUE, 3600).is_ok());
        assert!(admit_one(PRED_MAGNETIC, 0).is_ok());
    }
}
