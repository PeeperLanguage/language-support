use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

struct PeeperBinary {
    path: String,
    args: Option<Vec<String>>,
}

struct PeeperExtension;

impl PeeperExtension {
    const LANGUAGE_SERVER_ID: &'static str = "peepls";

    fn language_server_binary(
        &self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<PeeperBinary> {
        let binary_settings = LspSettings::for_worktree(Self::LANGUAGE_SERVER_ID, worktree)
            .ok()
            .and_then(|settings| settings.binary);
        let binary_args = binary_settings
            .as_ref()
            .and_then(|settings| settings.arguments.clone());

        if let Some(path) = binary_settings
            .as_ref()
            .and_then(|settings| settings.path.as_ref())
            .filter(|path| !path.trim().is_empty())
            .cloned()
        {
            return Ok(PeeperBinary {
                path,
                args: binary_args,
            });
        }

        if let Some(path) = worktree.which("peeper") {
            return Ok(PeeperBinary {
                path,
                args: binary_args,
            });
        }

        Err("The Peeper language server binary (peeper) is not available in your environment (PATH).".to_string())
    }
}

impl zed::Extension for PeeperExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = self.language_server_binary(language_server_id, worktree)?;

        Ok(zed::Command {
            command: binary.path,
            args: binary.args.unwrap_or_else(|| vec!["lsp".to_string()]),
            env: worktree.shell_env(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let settings =
            LspSettings::for_worktree(language_server_id.as_ref(), worktree).unwrap_or_default();
        Ok(settings.initialization_options)
    }

    fn label_for_completion(
        &self,
        _language_server_id: &LanguageServerId,
        completion: zed::lsp::Completion,
    ) -> Option<zed::CodeLabel> {
        completion_label(&completion)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let settings =
            LspSettings::for_worktree(language_server_id.as_ref(), worktree).unwrap_or_default();
        Ok(settings.settings)
    }
}

/// How a completion of `peeper lsp` shows: its `detail`, how the name is
/// declared on one line, from the name on (`norm(&self) -> i32` of
/// `fn Point::norm(&self) -> i32`), colored as Peeper code, and filtered by
/// the name. An import writes its module's name only inside its path, so it
/// shows whole. `None`, a plain label, for a name declared nowhere, as `i32`.
fn completion_label(completion: &zed::lsp::Completion) -> Option<zed::CodeLabel> {
    let declared = completion.detail.as_deref()?;
    let name = word_in(declared, &completion.label)?;
    // Code the grammar reads as it reads the declaration in a file.
    let declares_body = ["fn ", "struct ", "iface ", "enum "]
        .iter()
        .any(|keyword| declared.starts_with(keyword));
    let (before, after) = match completion.kind {
        Some(zed::lsp::CompletionKind::Field) => ("struct S { ", " }"),
        Some(zed::lsp::CompletionKind::Variable | zed::lsp::CompletionKind::TypeParameter) => {
            ("let ", ";")
        }
        _ if declares_body => ("", " {}"),
        _ => ("", ";"),
    };
    let from = match completion.kind {
        Some(zed::lsp::CompletionKind::Module) => 0,
        _ => name.start,
    };
    let start = before.len();
    Some(zed::CodeLabel {
        code: format!("{before}{declared}{after}"),
        spans: vec![zed::CodeLabelSpan::code_range(
            start + from..start + declared.len(),
        )],
        filter_range: (name.start - from..name.end - from).into(),
    })
}

/// Where `word` is written in `text` as a whole word: `norm` in
/// `fn Point::norm(&self)`, not the `f` of `fn` for `f`.
fn word_in(text: &str, word: &str) -> Option<std::ops::Range<usize>> {
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    let found = text.match_indices(word).map(|(at, _)| at..at + word.len());
    found.into_iter().find(|range| {
        !text[..range.start].ends_with(in_word) && !text[range.end..].starts_with(in_word)
    })
}

zed::register_extension!(PeeperExtension);

#[cfg(test)]
mod tests {
    use super::*;

    fn completion(
        label: &str,
        kind: zed::lsp::CompletionKind,
        detail: Option<&str>,
    ) -> zed::lsp::Completion {
        zed::lsp::Completion {
            label: label.to_string(),
            label_details: None,
            detail: detail.map(str::to_string),
            kind: Some(kind),
            insert_text_format: None,
        }
    }

    /// The code, what of it shows, and the name filtered, of `completion`.
    fn shown(completion: &zed::lsp::Completion) -> Option<(String, String, String)> {
        let label = completion_label(completion)?;
        let [zed::CodeLabelSpan::CodeRange(range)] = label.spans.as_slice() else {
            panic!("one span of code: {:?}", label.spans);
        };
        let shown = label.code[range.start as usize..range.end as usize].to_string();
        let filtered =
            shown[label.filter_range.start as usize..label.filter_range.end as usize].to_string();
        Some((label.code, shown, filtered))
    }

    /// Each kind of name is put in code the grammar reads, and shows its
    /// declaration from the name on, an import whole, filtered by its name.
    #[test]
    fn shows_the_declaration_as_code() {
        use zed::lsp::CompletionKind;
        let cases = [
            (
                "norm",
                CompletionKind::Method,
                "fn Point::norm(&self) -> i32",
                "fn Point::norm(&self) -> i32 {}",
                "norm(&self) -> i32",
            ),
            (
                "f",
                CompletionKind::Function,
                "fn f(a: i32) -> i32",
                "fn f(a: i32) -> i32 {}",
                "f(a: i32) -> i32",
            ),
            (
                "Point",
                CompletionKind::Struct,
                "struct Point",
                "struct Point {}",
                "Point",
            ),
            (
                "Shape",
                CompletionKind::Interface,
                "iface Shape",
                "iface Shape {}",
                "Shape",
            ),
            (
                "Meters",
                CompletionKind::Struct,
                "type Meters = i64",
                "type Meters = i64;",
                "Meters = i64",
            ),
            (
                "Limit",
                CompletionKind::Constant,
                "const Limit: u8",
                "const Limit: u8;",
                "Limit: u8",
            ),
            (
                "utils",
                CompletionKind::Module,
                "import \"app:utils\"",
                "import \"app:utils\";",
                "import \"app:utils\"",
            ),
            (
                "u",
                CompletionKind::Module,
                "import \"app:utils\" as u",
                "import \"app:utils\" as u;",
                "import \"app:utils\" as u",
            ),
            (
                "x",
                CompletionKind::Field,
                "x: i32",
                "struct S { x: i32 }",
                "x: i32",
            ),
            (
                "total",
                CompletionKind::Variable,
                "mut total: i64",
                "let mut total: i64;",
                "total: i64",
            ),
            (
                "T",
                CompletionKind::TypeParameter,
                "T: type",
                "let T: type;",
                "T: type",
            ),
        ];
        for (label, kind, detail, code, from_name) in cases {
            let shown = shown(&completion(label, kind, Some(detail)));
            let expected = (code.to_string(), from_name.to_string(), label.to_string());
            assert_eq!(shown, Some(expected), "{label}");
        }
    }

    /// A name with no declaration, or one its detail does not hold, keeps
    /// Zed's plain label.
    #[test]
    fn keeps_a_plain_label_without_a_declaration() {
        use zed::lsp::CompletionKind;
        assert!(shown(&completion("i32", CompletionKind::Struct, None)).is_none());
        assert!(shown(&completion(
            "len",
            CompletionKind::Field,
            Some("size: usize")
        ))
        .is_none());
    }
}
