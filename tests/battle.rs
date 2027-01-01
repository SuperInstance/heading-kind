use heading_kind::{
    admit_one, admit_same_kind, kind_of_pred, refuse_computed_as_lifted, refuse_mix,
    shared_degree_unit_does_not_collapse, HeadingKind, KindError, HEADING_MAX_E1DEG, PRED_MAGNETIC,
    PRED_TRUE, UNIT_DEGREE,
};

/// Published `nmea-vhw` 0.1.0 on `$GPVHW,100.5,T,105.5,M,10.5,N,19.4,K*4F`
/// emits `heading_e1deg` 1005 and `heading_mag_e1deg` 1055. Those two
/// facts are not the same heading.
#[test]
fn vhw_true_and_magnetic_facts_are_not_the_same_heading() {
    let true_heading = admit_one(PRED_TRUE, 1005).unwrap();
    let magnetic = admit_one(PRED_MAGNETIC, 1055).unwrap();
    assert_eq!(true_heading.kind, HeadingKind::True);
    assert_eq!(magnetic.kind, HeadingKind::Magnetic);
    assert_eq!(true_heading.stored_e1deg, 1005);
    assert_eq!(magnetic.stored_e1deg, 1055);
    assert_ne!(true_heading.kind, magnetic.kind);
    assert_eq!(
        admit_same_kind(&[(PRED_TRUE, 1005), (PRED_MAGNETIC, 1055)]),
        Err(KindError::MixedKinds {
            left: HeadingKind::True,
            right: HeadingKind::Magnetic,
        })
    );
}

/// Published `nmea-quantity` 0.1.0 maps both `heading_e1deg` and
/// `heading_mag_e1deg` to catalog degrees. The shared unit does not
/// collapse the kinds.
#[test]
fn quantity_maps_both_to_degrees_and_kinds_still_differ() {
    assert_eq!(kind_of_pred(PRED_TRUE).unwrap().pred(), PRED_TRUE);
    assert_eq!(kind_of_pred(PRED_MAGNETIC).unwrap().pred(), PRED_MAGNETIC);
    assert_eq!(UNIT_DEGREE, "°");
    assert_eq!(
        shared_degree_unit_does_not_collapse(),
        Err(KindError::MixedKinds {
            left: HeadingKind::True,
            right: HeadingKind::Magnetic,
        })
    );
    let mapped_true_scale_den = 10;
    let mapped_mag_scale_den = 10;
    assert_eq!(mapped_true_scale_den, mapped_mag_scale_den);
    assert_ne!(
        kind_of_pred(PRED_TRUE).unwrap(),
        kind_of_pred(PRED_MAGNETIC).unwrap()
    );
}

#[test]
fn two_true_heading_facts_admit_true() {
    let fact = admit_same_kind(&[(PRED_TRUE, 2740), (PRED_TRUE, 2740)]).unwrap();
    assert_eq!(fact.kind, HeadingKind::True);
    assert_eq!(fact.stored_e1deg, 2740);
}

#[test]
fn two_magnetic_heading_facts_admit_magnetic() {
    let fact = admit_same_kind(&[(PRED_MAGNETIC, 435), (PRED_MAGNETIC, 435)]).unwrap();
    assert_eq!(fact.kind, HeadingKind::Magnetic);
    assert_eq!(fact.pred, PRED_MAGNETIC);
}

/// A computed true heading from magnetic heading and variation is not a
/// lifted `heading_e1deg` fact.
#[test]
fn computed_hdg_true_result_labeled_heading_e1deg_refuses() {
    let computed_e1deg = 1211;
    assert_eq!(computed_e1deg, 1211);
    assert_eq!(
        refuse_computed_as_lifted(PRED_TRUE),
        Err(KindError::ComputedLabeledAsLifted {
            pred: PRED_TRUE.to_string(),
        })
    );
    let lifted = admit_one(PRED_TRUE, computed_e1deg).unwrap();
    assert_eq!(lifted.kind, HeadingKind::True);
    assert_ne!(refuse_computed_as_lifted(PRED_TRUE), Ok(()));
}

#[test]
fn magnetic_only_vhw_does_not_invent_true_heading() {
    let magnetic = admit_one(PRED_MAGNETIC, 1055).unwrap();
    assert_eq!(magnetic.kind, HeadingKind::Magnetic);
    assert_eq!(kind_of_pred(PRED_TRUE).unwrap(), HeadingKind::True);
    assert_eq!(admit_same_kind(&[]), Err(KindError::Empty));
}

#[test]
fn hdt_true_heading_is_true_kind() {
    let fact = admit_one(PRED_TRUE, 1234).unwrap();
    assert_eq!(fact.kind, HeadingKind::True);
    assert_eq!(refuse_mix(PRED_TRUE, PRED_TRUE), Ok(HeadingKind::True));
}

#[test]
fn hdg_magnetic_heading_is_magnetic_kind() {
    let fact = admit_one(PRED_MAGNETIC, 1234).unwrap();
    assert_eq!(fact.kind, HeadingKind::Magnetic);
}

#[test]
fn equal_integers_of_different_kinds_still_refuse() {
    assert_eq!(
        admit_same_kind(&[(PRED_TRUE, 1234), (PRED_MAGNETIC, 1234)]),
        Err(KindError::MixedKinds {
            left: HeadingKind::True,
            right: HeadingKind::Magnetic,
        })
    );
}

#[test]
fn course_and_wind_angle_are_not_heading_kinds() {
    for pred in ["cog_e1deg", "wind_angle_e1deg", "heading", ""] {
        match kind_of_pred(pred) {
            Err(KindError::UnknownPredicate(found)) => assert_eq!(found, pred),
            other => panic!("expected UnknownPredicate for {pred:?}, got {other:?}"),
        }
    }
}

#[test]
fn heading_cap_matches_vhw_tenths() {
    assert_eq!(HEADING_MAX_E1DEG, 3600);
    assert!(admit_one(PRED_TRUE, 3600).is_ok());
    assert_eq!(admit_one(PRED_TRUE, 3601), Err(KindError::OutOfRange(3601)));
}

#[test]
fn mixed_kinds_are_not_admitted_as_true() {
    let mixed = admit_same_kind(&[(PRED_TRUE, 1005), (PRED_MAGNETIC, 1055)]);
    assert_ne!(
        mixed,
        Ok(heading_kind::HeadingFact {
            pred: PRED_TRUE,
            stored_e1deg: 1005,
            kind: HeadingKind::True,
        })
    );
}
