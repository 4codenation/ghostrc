use crate::Engine::Code::Model::Model;
use crate::Lexing::Token::TokenKind;

const Assignments: &[&str] = &["=", "==", "===", "!=", "!==", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=", "&&=", "||=", "??=", ":=", "=>"];
const Logical: &[&str] = &["&&", "||", "??"];
const Arithmetic: &[&str] = &["+", "-", "/", "%"];
const Comparisons: &[&str] = &["<", ">"];
const KeywordsBeforeParenthesis: &[&str] = &["if", "for", "while", "switch", "catch", "return"];
const NonOperandWords: &[&str] = &["return", "case", "else", "throw", "yield", "await", "typeof", "delete", "in", "of", "new", "goto", "sizeof", "range", "and", "or", "not", "if", "while", "print", "echo", "lambda", "assert"];
const Lookahead: usize = 40;

impl<'a> Model<'a> {
    pub fn Separator(&self, Index: usize) -> String {
        if Index == 0 {
            return String::new();
        }
        let Current = &self.Tokens[Index];
        if self.Pairs.Markup[Index] || self.Pairs.Markup[Index - 1] {
            return Current.Gap.clone();
        }
        match self.Requested(Index) {
            Some(true) => " ".to_string(),
            Some(false) => String::new(),
            None if Current.Gap.is_empty() => String::new(),
            None if self.Options.CollapseSpaces => " ".to_string(),
            None => Current.Gap.clone(),
        }
    }

    fn Requested(&self, Index: usize) -> Option<bool> {
        let Previous = &self.Tokens[Index - 1];
        let Current = &self.Tokens[Index];
        if Current.Kind == TokenKind::Comment {
            return if Current.Gap.is_empty() && !Current.Value.starts_with("/*") {
                Some(true)
            } else {
                None
            };
        }
        if Current.Kind == TokenKind::Directive || Previous.Kind == TokenKind::Comment {
            return None;
        }
        if self.Pairs.Enclosing[Index].map_or(false, |Open| self.PreviousIs(Open, &["url"])) {
            return None;
        }
        if self.Options.BracketSpacing && self.PadsBrace(Index) {
            return Some(true);
        }
        if Current.Is(",") {
            return if Previous.IsAny(&["(", "[", ","]) {
                None
            } else {
                Some(false)
            };
        }
        if Current.Is(";") {
            return if Previous.IsAny(&["(", ";"]) {
                None
            } else {
                Some(false)
            };
        }
        if Previous.Is(",") {
            if !self.Options.SpaceAfterComma {
                return None;
            }
            if Current.IsAny(&[")", "]", "}"]) {
                return Some(false);
            }
            let Repetition = Current.IsAny(&["*", "+", "?"]) && Index >= 2 && self.Tokens[Index - 2].Is(")");
            return if Repetition {
                None
            } else {
                Some(true)
            };
        }
        if Previous.Is(";") {
            return Some(!Current.Is(")"));
        }
        if Previous.IsAny(&["(", "["]) || Current.IsAny(&[")", "]"]) {
            return Some(false);
        }
        if Previous.Is("{") && Current.Is("}") {
            return Some(false);
        }
        let Member = Index >= 2 && self.Tokens[Index - 2].IsAny(&[".", "->", "::"]);
        if Current.Is("(") && self.Options.SpaceAfterKeyword && Previous.IsAny(KeywordsBeforeParenthesis) && !Member {
            return Some(true);
        }
        if Current.Is("{") && self.BraceNeedsSpace(Index) {
            return Some(true);
        }
        if Previous.Is("}") && Current.IsAny(&["else", "catch", "finally"]) {
            return Some(true);
        }
        if Previous.Is(":") && self.SpacesColon(Index - 1) {
            return Some(true);
        }
        if Current.Is(":") && self.Options.SpaceAfterColon == "Declarations" && self.IsDeclaration(Index) {
            return Some(false);
        }
        if Current.Is(":") && self.Options.SpaceAfterColon == "Always" {
            return Some(false);
        }
        self.OperatorSpacing(Index)
    }

    fn PadsBrace(&self, Index: usize) -> bool {
        let AfterOpening = self.PreviousIs(Index, &["{"]);
        let Closing = self.Tokens[Index].Is("}");
        if AfterOpening {
            return !Closing && !self.Blocks[Index - 1];
        }
        Closing && self.Pairs.Partner[Index].map_or(false, |Open| !self.Blocks[Open])
    }

    fn BraceNeedsSpace(&self, Index: usize) -> bool {
        match self.Options.SpaceBeforeBrace.as_str() {
            "Always" => !self.PreviousIs(Index, &["#", "@", "{", "("]),
            "Keywords" => !self.PreviousIs(Index, &["(", "[", "{"]) && (self.Blocks[Index] || self.PreviousIs(Index, &[")", "else", "try", "do", "finally"])),
            _ => false,
        }
    }

    fn SpacesColon(&self, Colon: usize) -> bool {
        match self.Options.SpaceAfterColon.as_str() {
            "Always" => true,
            "Declarations" => self.IsDeclaration(Colon),
            "Literals" => {
                Colon >= 2
                    && self.Pairs.Enclosing[Colon].map_or(false, |Open| self.Tokens[Open].Is("{") && !self.Blocks[Open])
                    && matches!(self.Tokens[Colon - 1].Kind, TokenKind::Word | TokenKind::Text | TokenKind::Number)
                    && self.Tokens[Colon - 2].IsAny(&["{", ","])
            }
            _ => false,
        }
    }

    fn IsDeclaration(&self, Colon: usize) -> bool {
        let Some(Open) = self.Pairs.Enclosing[Colon] else {
            return false
        };
        if !self.Blocks[Open] {
            return false;
        }
        let mut Start = Colon;
        while Start > 0 && self.Tokens[Start].Breaks == 0 && (self.Tokens[Start - 1].Kind == TokenKind::Word || self.Tokens[Start - 1].Is("-")) {
            Start -= 1;
        }
        let Anchored = Start == 0 || self.Tokens[Start].Breaks > 0 || self.Tokens[Start - 1].IsAny(&["{", ";"]);
        let Selector = self.Tokens[Colon + 1..].iter().find(|Found| Found.IsAny(&[";", "}", "{"])).map_or(false, |Found| Found.Is("{"));
        Anchored && Start < Colon && !Selector
    }

    fn IsOperand(&self, Index: usize) -> bool {
        let Found = &self.Tokens[Index];
        match Found.Kind {
            TokenKind::Number | TokenKind::Text => true,
            TokenKind::Word => !Found.IsAny(NonOperandWords),
            _ => Found.IsAny(&["]"]),
        }
    }

    fn IsOperandStart(&self, Index: usize) -> bool {
        let Found = &self.Tokens[Index];
        matches!(Found.Kind, TokenKind::Word | TokenKind::Number | TokenKind::Text) || Found.Is("(")
    }

    fn IsBareOperator(&self, Index: usize) -> bool {
        if Index == 0 || Index + 1 >= self.Tokens.len() {
            return false;
        }
        let Current = &self.Tokens[Index];
        let Next = &self.Tokens[Index + 1];
        Current.Gap.is_empty()
            && Next.Gap.is_empty()
            && Current.Breaks == 0
            && Next.Breaks == 0
            && self.IsOperand(Index - 1)
            && self.IsOperandStart(Index + 1)
    }

    fn IsGeneric(&self, Index: usize) -> bool {
        if self.Tokens[Index].Is("<") {
            self.Tokens[Index + 1..]
                .iter()
                .take(Lookahead)
                .take_while(|Found| Found.Breaks == 0 && !Found.IsAny(&[";", "{"]))
                .any(|Found| Found.IsAny(&[">", ">>", ">>>"]))
        } else {
            self.Tokens[..Index].iter().rev().take(Lookahead).take_while(|Found| !Found.IsAny(&[";", "{", "}"])).any(|Found| Found.Is("<"))
        }
    }

    fn OperatorSpacing(&self, Index: usize) -> Option<bool> {
        if !self.Options.SpaceAroundOperators {
            return None;
        }
        for Position in [Index, Index - 1] {
            if Position == 0 || Position + 1 >= self.Tokens.len() {
                continue;
            }
            let Operator = &self.Tokens[Position];
            if Operator.IsAny(Assignments) {
                let Overload = self.Tokens[Position - 1].Is("operator");
                let Argument = self.Offside && Operator.Is("=") && self.Pairs.Enclosing[Position].is_some();
                if !Overload && !Argument {
                    return Some(true);
                }
            }
            let Balanced = !Operator.Gap.is_empty() || self.Tokens[Position + 1].Gap.is_empty();
            if Operator.IsAny(Logical) && self.IsOperand(Position - 1) && Balanced {
                return Some(true);
            }
            if !self.Options.SpaceAroundArithmetic || !self.IsBareOperator(Position) {
                continue;
            }
            if Operator.IsAny(Arithmetic) || (Operator.IsAny(Comparisons) && !self.IsGeneric(Position)) {
                return Some(true);
            }
        }
        None
    }
}
