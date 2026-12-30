use super::closed;

#[test]
fn simplified_surfaces_require_paired_edges() {
    let tetra = [0, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3];
    assert!(closed(&tetra));
    assert!(!closed(&tetra[..9]));
    let mut flipped = tetra;
    flipped.swap(0, 1);
    assert!(!closed(&flipped));
    assert!(!closed(&[tetra, tetra].concat()));
}
