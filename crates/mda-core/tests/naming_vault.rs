use mda_core::naming::{
    ACCEPTED_STEMS, NameError as E,
    rules::{OUTPUT_RULES, SEGMENT_RULES, STEM_RULES},
    slugify,
    stem::StemTitle,
};

#[test]
fn stem_rule_in_order() {
    assert_eq!(STEM_RULES.judge(".hidden"), Err(E::EdgeDot));
    assert_eq!(STEM_RULES.judge("trail."), Err(E::EdgeDot));
    assert_eq!(STEM_RULES.judge("CON"), Err(E::Reserved));
    assert_eq!(STEM_RULES.judge("con.txt"), Err(E::Reserved));
    assert_eq!(STEM_RULES.judge("a:b"), Err(E::IllegalChar));
    assert_eq!(STEM_RULES.judge("a*b"), Err(E::IllegalChar));
    assert_eq!(STEM_RULES.judge("a\"b"), Err(E::IllegalChar));
    assert_eq!(STEM_RULES.judge(" lead"), Err(E::EdgeSpace));
    assert_eq!(STEM_RULES.judge("x.md"), Err(E::MdExtension));
    assert_eq!(STEM_RULES.judge("X.MD"), Err(E::MdExtension));
    assert_eq!(STEM_RULES.judge("a\u{1}b"), Err(E::ControlChar));
    // NEL, LS and PS are White_Space: the inner-space rule claims them before `control_char`
    assert_eq!(STEM_RULES.judge("a\u{85}b"), Err(E::IllegalChar));
    assert_eq!(STEM_RULES.judge(""), Err(E::Empty));
    assert_eq!(STEM_RULES.judge("  "), Err(E::Empty));
    assert_eq!(STEM_RULES.judge(&"a".repeat(252)), Ok(()));
    assert_eq!(STEM_RULES.judge(&"a".repeat(253)), Err(E::TooLong));
    assert_eq!(STEM_RULES.judge("café"), Ok(()));
    assert_eq!(STEM_RULES.judge("日本語"), Ok(()));
    assert_eq!(STEM_RULES.judge("a.b"), Ok(()));
}

#[test]
fn first_failure_wins() {
    assert_eq!(STEM_RULES.judge(".con"), Err(E::EdgeDot));
    assert_eq!(STEM_RULES.judge("CON.md"), Err(E::Reserved));
    assert_eq!(STEM_RULES.judge("a:\u{85}b"), Err(E::IllegalChar));
}

#[test]
fn typed_title_stem_rule() {
    let stem = |t: &str| StemTitle::from_typed(t).as_str().to_owned();
    assert_eq!(stem("Button Group"), "Button_Group");
    assert_eq!(stem("  Tabs \t and\u{3000}Tips "), "Tabs_and_Tips");
    assert_eq!(stem(""), "");
    assert_eq!(stem("日本 語"), "日本_語");
    assert_eq!(stem("C# Tips"), "C#_Tips");
    // never truncated: a long title is for `STEM_RULES` to refuse
    let long = stem(&"a".repeat(300));
    assert_eq!(long.len(), 300);
    assert_eq!(STEM_RULES.judge(&long), Err(E::TooLong));
    assert_eq!(STEM_RULES.judge(&stem(" ")), Err(E::Empty));
}

#[test]
fn wikilink_whitespace_and_edge_underscore() {
    for r in [
        "a#b",
        "x^y",
        "[z]",
        "a]",
        "a b",
        "a\tb",
        "a\u{a0}b",
        "a\u{3000}b",
    ] {
        assert_eq!(STEM_RULES.judge(r), Err(E::IllegalChar), "{r:?}");
        assert_eq!(SEGMENT_RULES.judge(r), Err(E::IllegalChar), "{r:?}");
    }
    for r in ["_x", "x_", "__init__"] {
        assert_eq!(STEM_RULES.judge(r), Err(E::EdgeUnderscore), "{r:?}");
        assert_eq!(SEGMENT_RULES.judge(r), Err(E::EdgeUnderscore), "{r:?}");
    }
    assert_eq!(STEM_RULES.judge("a_b"), Ok(()));
    // edge white space is edge_space, TAB included, ahead of the inner rule
    assert_eq!(STEM_RULES.judge("a\t"), Err(E::EdgeSpace));
    assert_eq!(STEM_RULES.judge("\u{3000}a"), Err(E::EdgeSpace));
    // output names keep today's set
    for r in ["a#b", "a^b", "[a]", "a b"] {
        assert_eq!(OUTPUT_RULES.judge(r), Ok(()), "{r:?}");
    }
    assert_eq!(OUTPUT_RULES.judge("_x_"), Ok(()));
}

#[test]
fn slug_unicode() {
    assert_eq!(slugify("Caf\u{e9} notes"), "caf\u{e9}-notes");
    assert_eq!(slugify("Cafe\u{301}"), "caf\u{e9}");
    assert_eq!(slugify("日本語 メモ"), "日本語-メモ");
    assert_eq!(slugify("\u{130}stanbul"), "i\u{307}stanbul");
    assert_eq!(slugify("--A--"), "a");
    assert_eq!(slugify("!!!"), "");
    assert_eq!(slugify("\u{663}"), "\u{663}");
    assert_eq!(slugify("\u{212a}elvin"), "kelvin");
    let long = slugify(&"a".repeat(10_000));
    assert_eq!(long.len(), 1024);
}

#[test]
fn format_chars_and_nfc() {
    for c in ["\u{200b}", "\u{200e}", "\u{202e}", "\u{2066}", "\u{feff}"] {
        assert_eq!(
            STEM_RULES.judge(&format!("a{c}b")),
            Err(E::ControlChar),
            "{c:?}"
        );
        assert_eq!(SEGMENT_RULES.judge(&format!("a{c}b")), Err(E::ControlChar));
        assert_eq!(OUTPUT_RULES.judge(&format!("a{c}b")), Ok(()));
    }
    assert_eq!(STEM_RULES.judge("a\u{2028}b"), Err(E::IllegalChar));
    assert_eq!(OUTPUT_RULES.judge("a\u{2028}b"), Ok(()));
    assert_eq!(STEM_RULES.judge("a\u{200c}b"), Ok(()));
    assert_eq!(STEM_RULES.judge("a\u{200d}b"), Ok(()));
    assert_eq!(STEM_RULES.judge("cafe\u{301}"), Err(E::NotNfc));
    assert_eq!(SEGMENT_RULES.judge("cafe\u{301}"), Err(E::NotNfc));
    assert_eq!(OUTPUT_RULES.judge("cafe\u{301}.txt"), Ok(()));
    assert_eq!(STEM_RULES.judge("a\u{200b}:"), Err(E::IllegalChar));
    assert_eq!(STEM_RULES.judge("a\u{200b}e\u{301}"), Err(E::ControlChar));
}

#[test]
fn reserved_complete() {
    for r in [
        "COM0",
        "lpt9.txt",
        "COM\u{b9}",
        "LPT\u{b3}",
        "CONIN$",
        "conout$.md",
    ] {
        assert_eq!(STEM_RULES.judge(r), Err(E::Reserved), "{r}");
        assert_eq!(OUTPUT_RULES.judge(r), Err(E::Reserved), "{r}");
        assert_eq!(SEGMENT_RULES.judge(r), Err(E::Reserved), "{r}");
    }
    for r in ["CON .txt", "nul .md"] {
        assert_eq!(OUTPUT_RULES.judge(r), Err(E::Reserved), "{r}");
        assert_eq!(STEM_RULES.judge(r), Err(E::IllegalChar), "{r}");
        assert_eq!(SEGMENT_RULES.judge(r), Err(E::IllegalChar), "{r}");
    }
    for r in ["COM10", "CONX", "con-x", "CON-x"] {
        assert_eq!(STEM_RULES.judge(r), Ok(()), "{r}");
    }
    assert_eq!(STEM_RULES.judge("CON "), Err(E::EdgeSpace));
    assert_eq!(STEM_RULES.judge("CON."), Err(E::EdgeDot));
}

#[test]
fn dir_segment_rules() {
    assert_eq!(SEGMENT_RULES.judge(".hidden"), Ok(()));
    assert_eq!(SEGMENT_RULES.judge("x.md"), Ok(()));
    assert_eq!(SEGMENT_RULES.judge("trail."), Err(E::EdgeDot));
    assert_eq!(SEGMENT_RULES.judge(" a"), Err(E::EdgeSpace));
    assert_eq!(SEGMENT_RULES.judge(""), Err(E::Empty));
    assert_eq!(SEGMENT_RULES.judge("a|b"), Err(E::IllegalChar));
    assert_eq!(SEGMENT_RULES.judge(&"a".repeat(255)), Ok(()));
    assert_eq!(SEGMENT_RULES.judge(&"a".repeat(256)), Err(E::TooLong));
    assert_eq!(SEGMENT_RULES.judge("sub"), Ok(()));
}

#[test]
fn accepted_stems_ok() {
    for s in ACCEPTED_STEMS {
        assert_eq!(STEM_RULES.judge(s), Ok(()), "{s:?}");
    }
    assert_eq!(ACCEPTED_STEMS.last().map(|s| s.len()), Some(252));
}
