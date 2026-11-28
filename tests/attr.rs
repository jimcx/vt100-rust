mod helpers;

#[test]
fn colors() {
    helpers::fixture("colors");
}

#[test]
fn attrs() {
    helpers::fixture("attrs");
}

#[test]
fn attributes_formatted() {
    let mut parser = vt100::Parser::default();
    assert_eq!(parser.screen().attributes_formatted(), "\x1b[m");
    parser.process(b"\x1b[32mfoo\x1b[41mbar\x1b[33mbaz");
    assert_eq!(parser.screen().attributes_formatted(), "\x1b[m\x1b[33;41m");
    parser.process(b"\x1b[1m\x1b[39m");
    assert_eq!(parser.screen().attributes_formatted(), "\x1b[m\x1b[41;1m");
    parser.process(b"\x1b[m");
    assert_eq!(parser.screen().attributes_formatted(), "\x1b[m");
}

/// SGR 58 (underline colour, `58;2;r;g;b` / `58;5;i`, as crossterm sends it) and 59 (its reset)
/// are taken whole: their parameters aren't read as SGR codes of their own (`2` dim, `0` a reset).
#[test]
fn underline_color_params_are_not_other_attrs() {
    let mut parser = vt100::Parser::default();
    parser.process(
        b"\x1b[38;2;1;2;3;48;2;4;5;6mA\x1b[4;58;2;204;167;0mB\x1b[24;59mC",
    );
    parser.process(b"\x1b[58;5;7mD\x1b[58:2::30:41:7mE\x1b[1mF");
    let screen = parser.screen();
    for col in 0..6 {
        let cell = screen.cell(0, col).unwrap();
        assert_eq!(cell.fgcolor(), vt100::Color::Rgb(1, 2, 3), "col {col}");
        assert_eq!(cell.bgcolor(), vt100::Color::Rgb(4, 5, 6), "col {col}");
        assert!(!cell.dim() && !cell.inverse(), "col {col}");
        assert_eq!(cell.underline(), col == 1, "col {col}");
        assert_eq!(cell.bold(), col == 5, "col {col}");
    }
}
