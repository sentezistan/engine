use super::*;

#[test]
fn bulk_tag_history_restores_partial_membership() {
    let mut s = EditorSession::new();
    s.insert("Part");
    let a = s.primary().unwrap();
    change(&mut s, "Switch", true);
    s.insert("Part");
    let b = s.primary().unwrap();
    s.selection = vec![a, b];
    assert_eq!(collect(&s, &[a, b])["Switch"], 1);
    change(&mut s, "Switch", true);
    change(&mut s, "Switch", false);
    assert!(collect(&s, &[a, b]).is_empty());
    s.undo();
    assert_eq!(collect(&s, &[a, b])["Switch"], 2);
    s.undo();
    assert!(s.dm.borrow().has_tag(a, "Switch"));
    assert!(!s.dm.borrow().has_tag(b, "Switch"));
    s.redo();
    assert_eq!(collect(&s, &[a, b])["Switch"], 2);
}
