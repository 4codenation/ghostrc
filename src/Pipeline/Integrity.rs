use crate::Lexing::Scanner::{CharacterKind, Scan, SyntaxRules};
use crate::Lexing::Token::{ReadTokens, Token, TokenKind};

const GoKeywords: &[&str] = &["default", "func", "interface", "select", "case", "defer", "go", "map", "struct", "chan", "else", "goto", "package", "switch", "const", "if", "range", "type", "for", "import", "var"];

fn LineBreakFollows(Tokens: &[Token], Index: usize) -> bool {
    for Next in &Tokens[Index + 1..] {
        if Next.Breaks > 0 || (Next.Kind == TokenKind::Comment && Next.Value.contains('\n')) {
            return true;
        }
        if Next.Kind != TokenKind::Comment {
            return false;
        }
    }
    true
}

fn EndsStatement(Current: &Token, Style: &str) -> bool {
    match Style {
        "Go" => match Current.Kind {
            TokenKind::Word => !GoKeywords.contains(&Current.Value.as_str()),
            TokenKind::Number | TokenKind::Text => true,
            _ => Current.IsAny(&["++", "--", ")", "]", "}"]),
        },
        "JavaScript" => Current.IsAny(&["return", "break", "continue", "throw", "yield"]),
        _ => false,
    }
}

fn TokenSignature(Source: &str, Rules: &SyntaxRules, Offside: bool) -> Vec<String> {
    let (Tokens, _) = ReadTokens(Source, Rules);
    let mut Signature: Vec<String> = Vec::with_capacity(Tokens.len());
    let mut Widths = vec![0usize];
    let mut Depth = 0usize;
    for (Index, Current) in Tokens.iter().enumerate() {
        let Leads = Index == 0 || (Current.Breaks > 0 && !Tokens[Index - 1].Is("\\"));
        if Offside && Depth == 0 && Leads && Current.Kind != TokenKind::Comment {
            while Widths.last().map_or(false, |Last| Current.Column < *Last) {
                Widths.pop();
            }
            if Widths.last().map_or(false, |Last| Current.Column > *Last) {
                Widths.push(Current.Column);
            }
            Signature.push(format!("NewLine {}", Widths.len() - 1));
        }
        if Current.IsAny(&["(", "[", "{"]) {
            Depth += 1;
        }
        if Current.IsAny(&[")", "]", "}"]) {
            Depth = Depth.saturating_sub(1);
        }
        let Following = Tokens[Index + 1..].iter().find(|Next| Next.Kind != TokenKind::Comment);
        let Trailing = Current.Is(",") && Following.map_or(false, |Next| Next.IsAny(&[")", "]", "}"]));
        if !Trailing {
            Signature.push(match Current.Kind {
                TokenKind::Comment | TokenKind::Directive => Current.Value.lines().map(str::trim).collect::<Vec<&str>>().join("\n"),
                _ => Current.Value.clone(),
            });
        }
        if EndsStatement(Current, &Rules.SemicolonInsertion) && LineBreakFollows(&Tokens, Index) {
            Signature.push(";".to_string());
        }
    }
    if Rules.SemicolonInsertion.is_empty() {
        return Signature;
    }
    let mut Normalized: Vec<String> = Vec::with_capacity(Signature.len());
    for Value in Signature {
        let AfterSemicolon = Normalized.last().map_or(false, |Last| Last == ";");
        if Value == ";" && AfterSemicolon {
            continue;
        }
        if (Value == "}" || Value == ")") && AfterSemicolon {
            Normalized.pop();
        }
        Normalized.push(Value);
    }
    Normalized
}

fn Literals(Source: &str, Rules: &SyntaxRules) -> String {
    let mut Collected = String::new();
    for Line in Scan(Source, Rules) {
        for (Character, Kind) in Line.Characters.iter().zip(Line.Kinds.iter()) {
            if *Kind == CharacterKind::Text {
                Collected.push(*Character);
            }
        }
        if Line.EndsInText {
            Collected.push('\n');
        }
    }
    Collected
}

pub fn VerifyTokens(Original: &str, Formatted: &str, Rules: &SyntaxRules, Offside: bool) -> Result<(), String> {
    if TokenSignature(Original, Rules, Offside) != TokenSignature(Formatted, Rules, Offside) {
        return Err("Integrity Check Failed: Token Sequence Would Change".to_string());
    }
    Ok(())
}

pub fn VerifyCharacters(Original: &str, Formatted: &str, Rules: &SyntaxRules, CompareLiterals: bool) -> Result<(), String> {
    let Visible = |Character: &char| !Character.is_whitespace();
    if !Original.chars().filter(Visible).eq(Formatted.chars().filter(Visible)) {
        return Err("Integrity Check Failed: Content Would Change".to_string());
    }
    if CompareLiterals && Literals(Original, Rules) != Literals(Formatted, Rules) {
        return Err("Integrity Check Failed: Text Literal Would Change".to_string());
    }
    Ok(())
}
