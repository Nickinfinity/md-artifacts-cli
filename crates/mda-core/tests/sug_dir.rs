//! `MDArtifact_SugDir` survives a full rewrite (read → model → write) on the file-delivered kinds (D-135).

use mda_core::document::{DocumentMapper, DocumentParser, DocumentWriter, SerializeError};

const MAX: usize = 1 << 20;

fn rewrite(src: &str, path: &str) -> Result<String, SerializeError> {
    let parsed = DocumentParser::new().parse(src, path);
    let model = DocumentMapper.model_of(&parsed);
    DocumentWriter::new().write(&model, MAX)
}

#[test]
fn template_keeps_sug_dir_byte_for_byte() {
    let src = "---\nMDArtifact_Type: Template\nMDArtifact_SugDir:\n  - src/routes\nTemplate_Extension: js\ntags:\n  - express\n---\n# Express_Route\nA route\n\n```js\nexport default 1;\n```\n";
    assert_eq!(rewrite(src, "Templates/Express_Route.md").unwrap(), src);
}

#[test]
fn agent_keeps_sug_dir_byte_for_byte() {
    let src = "---\nMDArtifact_Type: AIAgentsInstructions\nMDArtifact_SugDir:\n  - .\nAIAgentsIns_Provider: OpenAI\nAIAgentsIns_Target: AGENTS.md\n---\n# AGENTS\nMinimal\n\n%%MD:start%%\n# hi\n%%MD:end%%\n";
    assert_eq!(rewrite(src, "AIAgentsInstructions/AGENTS.md").unwrap(), src);
}

/// D-135: Snippet, Command and AIPrompt have no `MDArtifact_SugDir`; the key is a foreign key like
/// any other (ignored on read), and a model that carries `sugDir` is refused by the guard (D-67).
#[test]
fn fragment_kinds_have_no_sug_dir() {
    for (t, dir) in [
        ("Snippet", "Snippets"),
        ("Command", "Commands"),
        ("AIPrompt", "AIPrompts"),
    ] {
        let src = format!(
            "---\nMDArtifact_Type: {t}\nMDArtifact_SugDir:\n  - a/b\n---\n# x\n\n```sh\necho\n```\n"
        );
        let out = rewrite(&src, &format!("{dir}/x.md")).unwrap();
        assert!(!out.contains("MDArtifact_SugDir"), "{t}: {out}");
        let mut model =
            DocumentMapper.model_of(&DocumentParser::new().parse(&out, &format!("{dir}/x.md")));
        model.sug_dir = vec!["a/b".into()];
        assert!(DocumentWriter::new().write(&model, MAX).is_err(), "{t}");
    }
}
