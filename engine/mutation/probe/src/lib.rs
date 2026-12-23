//! Two functions alike but for this: a test looks at the first and none at the second.

pub fn tested(on: bool) -> bool {
    !on
}

pub fn untested(on: bool) -> bool {
    !on
}

#[test]
fn looks_at_the_first() {
    assert!(tested(false) && !tested(true));
}
