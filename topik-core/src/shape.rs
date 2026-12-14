#[doc(hidden)]
pub enum Segment {
    Literal { value: &'static str },
    Dynamic { field: &'static str },
}

#[doc(hidden)]
pub const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

#[doc(hidden)]
pub const fn same_shape(a: &[Segment], b: &[Segment]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        let matched = match (&a[i], &b[i]) {
            (Segment::Literal { value: x }, Segment::Literal { value: y }) => str_eq(x, y),
            (Segment::Dynamic { field: x }, Segment::Dynamic { field: y }) => str_eq(x, y),
            _ => false,
        };
        if !matched {
            return false;
        }
        i += 1;
    }
    true
}

#[doc(hidden)]
pub const fn accepts_same_text(a: &Segment, b: &Segment) -> bool {
    match (a, b) {
        (Segment::Literal { value: x }, Segment::Literal { value: y }) => str_eq(x, y),
        (Segment::Dynamic { .. }, Segment::Dynamic { .. }) => true,
        // a dynamic segment may accept the other's literal text
        (Segment::Dynamic { .. }, Segment::Literal { .. })
        | (Segment::Literal { .. }, Segment::Dynamic { .. }) => true,
    }
}

#[doc(hidden)]
pub const fn overlaps(a: &[Segment], b: &[Segment]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if !accepts_same_text(&a[i], &b[i]) {
            return false;
        }
        i += 1;
    }
    true
}
