use crate::Engine::Code::Model::Model;
use crate::Lexing::Token::TokenKind;

pub const AttachWords: &[&str] = &["func", "fn", "function", "class", "interface", "impl", "trait", "namespace", "if", "else", "for", "while", "switch", "select", "try", "do", "finally", "catch", "loop", "match", "unsafe", "extern", "struct", "enum", "union", "record", "object"];
const HeaderWords: &[&str] = &["func", "fn", "function", "class", "interface", "impl", "trait", "namespace", "if", "else", "for", "while", "switch", "select", "try", "do", "finally", "catch", "loop", "match", "unsafe", "extern"];
const DefinitionWords: &[&str] = &["class", "interface", "impl", "trait", "namespace", "func", "fn", "function"];
const StatementWords: &[&str] = &["return", "if", "for", "while", "break", "continue", "var", "let", "const", "defer", "go", "throw", "switch"];

impl<'a> Model<'a> {
    pub fn HasHeader(&self, Open: usize, Words: &[&str]) -> bool {
        let mut Index = Open;
        while Index > 0 {
            if Index != Open && self.Tokens[Index].Breaks > 0 {
                return false;
            }
            Index -= 1;
            let Current = &self.Tokens[Index];
            if Current.IsAny(&[")", "]", "}"]) {
                match self.Pairs.Partner[Index] {
                    Some(Partner) if !Current.Is("}") || Partner + 1 == Index => Index = Partner,
                    _ => return false,
                }
                continue;
            }
            if Current.IsAny(&["{", "(", "["]) || Current.Kind == TokenKind::Directive {
                return false;
            }
            if Current.Kind == TokenKind::Word && Words.contains(&Current.Value.as_str()) {
                return true;
            }
        }
        false
    }

    pub fn IsSwitch(&self, Open: usize) -> bool {
        self.HasHeader(Open, &["switch", "select"])
    }

    fn DetectBlock(&self, Open: usize) -> bool {
        if self.Style == "All" {
            return !self.PreviousIs(Open, &["#"]);
        }
        if self.Style == "None" {
            return false;
        }
        let Some(Close) = self.Pairs.Partner[Open] else {
            return true
        };
        if Close == Open + 1 {
            return false;
        }
        if self.PreviousIs(Open, &["else", "try", "do", "finally", "=>"]) {
            return true;
        }
        let mut HasComma = false;
        let mut Index = Open + 1;
        while Index < Close {
            let Current = &self.Tokens[Index];
            if Current.Is(";") {
                return true;
            }
            if Current.Is(",") {
                HasComma = true;
            }
            let Starts = Index == Open + 1 || Current.Breaks > 0;
            if Starts && Current.IsAny(StatementWords) && !self.Is(Index + 1, ":") {
                return true;
            }
            if let Some(Partner) = self.Pairs.Partner[Index] {
                if Partner > Index {
                    Index = Partner;
                }
            }
            Index += 1;
        }
        let Brace = &self.Tokens[Open];
        let Adjacent = Brace.Gap.is_empty()
            && Brace.Breaks == 0
            && Open > 0
            && (self.Tokens[Open - 1].Kind == TokenKind::Word || self.PreviousIs(Open, &["]", ">"]));
        if Adjacent && !self.HasHeader(Open, DefinitionWords) {
            return false;
        }
        if self.HasHeader(Open, HeaderWords) {
            return !self.PreviousIs(Open, &[",", "=", ":", "(", "[", "return", ":="]);
        }
        self.PreviousIs(Open, &[")"]) && !HasComma
    }

    pub fn ClassifyBlocks(&mut self) {
        for Index in 0..self.Tokens.len() {
            if self.Tokens[Index].Is("{") {
                let Block = self.DetectBlock(Index);
                self.Blocks[Index] = Block;
            }
        }
    }
}
