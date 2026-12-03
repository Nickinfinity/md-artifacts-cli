//! Output file naming (T3.2): precedence per type, injection, final validation.
#![allow(clippy::unwrap_used)] // reason: test file

mod common;
use mda_core::document::DocumentParser;
use mda_core::naming::{
    NameError as E, NameField as F, check_injection, default_stem,
    policy::output_name,
    rules::{OUTPUT_RULES, STEM_RULES},
};

/// `fm` split into the frontmatter lines and the note head (`# title` + description lines): the
/// title and description live in the body (W7).
fn split(fm: &str) -> (String, String) {
    let (mut props, mut title, mut desc) = (vec![], String::new(), vec![]);
    for l in fm.split('\n') {
        match l.split_once(':') {
            Some(("title", v)) => title = format!("# {}\n", v.trim()),
            Some(("description", v)) => desc.push(v.trim().to_owned()),
            _ => props.push(l),
        }
    }
    let d: String = desc.iter().map(|l| format!("{l}\n")).collect();
    (props.join("\n"), title + &d)
}

/// A synthesized Template at `Templates/<stem>.md`; `fm` = extra frontmatter lines.
fn tpl(stem: &str, fm: &str) -> mda_core::model::ParsedArtifact {
    let (props, head) = split(fm);
    DocumentParser::new().parse(
        &format!("---\nMDArtifact_Type: Template\n{props}\n---\n{head}```code\nx\n```\n"),
        &format!("Templates/{stem}.md"),
    )
}

fn agent(stem: &str, fm: &str) -> mda_core::model::ParsedArtifact {
    let (props, head) = split(fm);
    DocumentParser::new().parse(
        &format!(
            "---\nMDArtifact_Type: AIAgentsInstructions\n{props}\n---\n{head}%%MD:start%%\nx\n%%MD:end%%\n"
        ),
        &format!("AIAgentsInstructions/{stem}.md"),
    )
}

fn name(p: &mda_core::model::ParsedArtifact, typed: Option<&str>) -> Result<String, E> {
    output_name(p, typed)
}

#[test]
fn template_basics() {
    let p = tpl("f", "title: Button\nTemplate_Extension: tsx");
    assert_eq!(name(&p, None).unwrap(), "Button.tsx");
    assert_eq!(name(&p, Some("Card.css")).unwrap(), "Card.css");
    assert_eq!(name(&p, Some("Card")).unwrap(), "Card.tsx");
    assert_eq!(
        name(&tpl("f", "title: B\nTemplate_Extension: .mjs"), None).unwrap(),
        "B.mjs"
    );
    assert_eq!(
        name(&tpl("f", "title: B\nTemplate_Extension: mjs"), None).unwrap(),
        "B.mjs"
    );
    assert_eq!(
        // The fence language names the extension (W6: no frontmatter `language`).
        name(
            &DocumentParser::new().parse(
                "---\nMDArtifact_Type: Template\n---\n# script\n```python\nx\n```\n",
                "Templates/f.md"
            ),
            None
        )
        .unwrap(),
        "script.py"
    );
    assert_eq!(
        name(
            &tpl("f", "title: component.test\nTemplate_Extension: tsx"),
            None
        )
        .unwrap(),
        "component.test.tsx"
    );
    assert_eq!(
        name(&tpl("f", "title: my.module\nTemplate_Extension: mjs"), None).unwrap(),
        "my.module.mjs"
    );
    let p = tpl("f", "title: B\nTemplate_Extension: tsx");
    assert_eq!(name(&p, Some("component.test")).unwrap(), "component.test");
    let mut bare = tpl("f", "title: B");
    bare.frontmatter.language = None; // the fence info-string would otherwise supply one
    assert_eq!(name(&bare, None).unwrap(), "B");
    assert_eq!(
        name(&tpl("f", "title: B\nTemplate_Extension: ."), None).unwrap(),
        "B"
    );
}

#[test]
fn template_fallbacks() {
    assert_eq!(
        name(&tpl("button", "Template_Extension: tsx"), None).unwrap(),
        "button.tsx"
    );
    assert_eq!(
        name(&tpl("button", "title: Real\nTemplate_Extension: tsx"), None).unwrap(),
        "Real.tsx"
    );
    let mut p = tpl("button", "Template_Extension: tsx");
    p.frontmatter.title = Some("   ".into()); // truthy in JS, trims to "": not the file name
    assert_eq!(name(&p, None).unwrap(), "template.tsx");
    assert_eq!(
        name(&tpl("f", "title: B.\nTemplate_Extension: tsx"), None).unwrap(),
        "B.tsx"
    );
}

#[test]
fn template_injection() {
    for bad in ["../x", "a/b", "a\\b", "a\0b", "a..b"] {
        let p = tpl("f", "title: B\nTemplate_Extension: tsx");
        assert_eq!(
            name(&p, Some(bad)),
            Err(E::PathInjection(F::FileName)),
            "{bad:?}"
        );
    }
    for bad in [
        "../../etc/passwd",
        "..\\..\\win.ini",
        "a/b",
        "a\\b",
        "x\0.js",
        "a..b",
    ] {
        let mut p = tpl("f", "title: B");
        p.frontmatter.extension = Some(bad.into());
        assert_eq!(
            name(&p, None),
            Err(E::PathInjection(F::Extension)),
            "{bad:?}"
        );
    }
    for bad in ["a\\b", "a..b"] {
        let mut p = agent("r", "title: x");
        p.frontmatter.target = Some(bad.into());
        assert_eq!(name(&p, None), Err(E::PathInjection(F::Target)), "{bad:?}");
    }
    assert_eq!(
        name(&tpl("f", "title: ../evil"), None),
        Err(E::PathInjection(F::Title))
    );
}

#[test]
fn agent_chain() {
    assert_eq!(
        name(
            &agent("r", "title: Reviewer\nAIAgentsIns_Target: CLAUDE.md"),
            None
        )
        .unwrap(),
        "CLAUDE.md"
    );
    let c = name(
        &agent("r", "title: R\nAIAgentsIns_Target: .cursorrules"),
        None,
    )
    .unwrap();
    assert_eq!(c, ".cursorrules");
    assert_eq!(OUTPUT_RULES.judge(&c), Ok(()));
    assert_eq!(
        name(&agent("r", "title: Claude reviewer"), None).unwrap(),
        "Claude reviewer.md"
    );
    assert_eq!(
        name(&agent("r", "title: notes.txt"), None).unwrap(),
        "notes.txt"
    );
    assert_eq!(name(&agent("stem", ""), None).unwrap(), "stem.md");
    let mut a = agent("r", "");
    a.frontmatter.title = Some("  ".into());
    assert_eq!(name(&a, None).unwrap(), "agent.md");
    assert_eq!(
        name(&agent("r", "AIAgentsIns_Target: X.md"), Some("Mine")).unwrap(),
        "Mine"
    );
    assert_eq!(
        name(&agent("r", "AIAgentsIns_Target: ../../etc/passwd"), None),
        Err(E::PathInjection(F::Target))
    );
    assert_eq!(
        name(&agent("r", "AIAgentsIns_Target: a/b.md"), None),
        Err(E::PathInjection(F::Target))
    );
    assert_eq!(
        name(&agent("r", "title: x"), Some("a/b")),
        Err(E::PathInjection(F::FileName))
    );
}

#[test]
fn validate_cases() {
    for ok in [
        "Button.tsx",
        "README.md",
        "café.ts",
        "a.b.c",
        "CONsole",
        ".cursorrules",
    ] {
        assert_eq!(OUTPUT_RULES.judge(ok), Ok(()), "{ok}");
    }
    assert_eq!(OUTPUT_RULES.judge(""), Err(E::Empty));
    assert_eq!(OUTPUT_RULES.judge("   "), Err(E::Empty));
    assert_eq!(OUTPUT_RULES.judge(" a"), Err(E::EdgeSpace));
    assert_eq!(OUTPUT_RULES.judge("a "), Err(E::EdgeSpace));
    assert_eq!(OUTPUT_RULES.judge("a."), Err(E::EdgeDot));
    assert_eq!(OUTPUT_RULES.judge(".."), Err(E::EdgeDot));
    for c in [
        "a:b", "a*b", "a\"b", "a|b", "a?b", "a<b", "a>b", "a/b", "a\\b",
    ] {
        assert_eq!(OUTPUT_RULES.judge(c), Err(E::IllegalChar), "{c}");
    }
    assert_eq!(OUTPUT_RULES.judge("a\x01b"), Err(E::ControlChar));
    assert_eq!(OUTPUT_RULES.judge("a\x7fb"), Err(E::ControlChar));
    for r in ["CON", "con", "Com1", "LPT9", "CON.txt", "nul.tar.gz"] {
        assert_eq!(OUTPUT_RULES.judge(r), Err(E::Reserved), "{r}");
    }
    assert_eq!(OUTPUT_RULES.judge(&"a".repeat(256)), Err(E::TooLong));
    assert_eq!(OUTPUT_RULES.judge(&"a".repeat(255)), Ok(()));
}

#[test]
fn code_strings_pinned() {
    assert_eq!(E::PathInjection(F::Title).code(), "naming.path_injection");
    assert_eq!(E::TooLong.code(), "naming.too_long");
    assert_eq!(F::FileName.as_str(), "fileName");
    assert_eq!(F::Extension.as_str(), "extension");
    assert_eq!(F::Target.as_str(), "target");
    assert_eq!(F::Title.as_str(), "title");
}

#[test]
fn check_injection_substring_rule() {
    assert_eq!(
        check_injection("a..b", F::Title),
        Err(E::PathInjection(F::Title))
    );
    assert_eq!(check_injection("a.b", F::Title), Ok(()));
}

#[test]
fn fuzz_ok_names_are_safe() {
    for s in common::fuzz_strings(0x7A31, 5_000, 30) {
        let q = |v: &str| v.replace(['\n', '\r'], " ").replace('\'', "''");
        let q = q(&s);
        let arts = [
            tpl("f", &format!("title: '{q}'")),
            tpl("f", &format!("title: B\nTemplate_Extension: '{q}'")),
            agent("f", &format!("AIAgentsIns_Target: '{q}'")),
            agent("f", &format!("title: '{q}'")),
        ];
        for p in &arts {
            for typed in [None, Some(s.as_str())] {
                if let Ok(n) = output_name(p, typed) {
                    assert_eq!(OUTPUT_RULES.judge(&n), Ok(()), "{n:?}");
                    assert!(!n.contains(['/', '\\', '\0']) && !n.contains(".."), "{n:?}");
                }
            }
        }
    }
}

#[test]
fn slugify_cases() {
    use mda_core::naming::slugify;
    for (i, o) in [
        ("Hello World", "hello-world"),
        ("Hello World!!", "hello-world"),
        ("foo   bar___baz", "foo-bar-baz"),
        ("---hello---", "hello"),
        ("   ", ""),
        ("Phase 0.5", "phase-0-5"),
        ("caf\u{e9}", "caf\u{e9}"),
        ("My Snippet Title", "my-snippet-title"),
        ("Hello, World!", "hello-world"),
        ("  Trim  Me  ", "trim-me"),
        ("\u{212a}elvin", "kelvin"),
        ("\u{130}", "i\u{307}"),
        ("!!!", ""),
        ("a__b", "a-b"),
    ] {
        assert_eq!(slugify(i), o, "{i:?}");
    }
    let frags = [
        "a", "Z", "9", " ", "-", "_", "!", "e", "\u{301}", "\u{e9}", "日", "本", "\u{200b}",
        "\u{202e}", "\u{130}",
    ];
    let mut r = common::XorShift(0x1DE7);
    for i in 0..2_000 {
        // Every 10th input is long, so the 252-byte cut runs on non-ASCII text.
        let n = if i % 10 == 0 {
            100 + r.next_u64() % 200
        } else {
            r.next_u64() % 20
        };
        let x: String = (0..n as usize)
            .map(|_| frags[(r.next_u64() % frags.len() as u64) as usize])
            .collect();
        let s = slugify(&x);
        assert!(unicode_normalization::is_nfc(&s), "{x:?} {s:?}");
        assert!(
            !s.contains("--") && !s.starts_with('-') && !s.ends_with('-'),
            "{x:?} {s:?}"
        );
        let v = STEM_RULES.judge(&default_stem(&x));
        assert!(
            !matches!(v, Err(E::NotNfc | E::TooLong | E::ControlChar)),
            "{x:?} {v:?}"
        );
    }
}

#[test]
fn node_stem_cases() {
    use mda_core::naming::node_stem;
    for (i, o) in [
        ("Button.tsx", "Button"),
        ("a.tar.gz", "a.tar"),
        (".cursorrules", ".cursorrules"),
        ("a.", "a"),
        ("CLAUDE.md", "CLAUDE"),
        ("x", "x"),
    ] {
        assert_eq!(node_stem(i), o);
    }
}
