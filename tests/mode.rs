mod helpers;

#[test]
fn modes() {
    helpers::fixture("modes");
}

#[test]
fn alternate_buffer() {
    helpers::fixture("alternate_buffer");
}

#[test]
fn origin_mode_and_scroll_region() {
    let mut parser = vt100::Parser::default();
    assert!(!parser.screen().origin_mode());
    assert_eq!(parser.screen().scroll_region(), (0, 23));
    parser.process(b"\x1b[5;10r\x1b[?6h\x1b[2;3H");
    assert!(parser.screen().origin_mode());
    assert_eq!(parser.screen().scroll_region(), (4, 9));
    assert_eq!(parser.screen().cursor_position(), (5, 2));
    parser.process(b"\x1b[?6l\x1b[r");
    assert!(!parser.screen().origin_mode());
    assert_eq!(parser.screen().scroll_region(), (0, 23));
}
