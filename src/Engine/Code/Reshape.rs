use crate::Engine::Code::Blocks::AttachWords;
use crate::Engine::Code::Model::Model;
use crate::Lexing::Token::TokenKind;

impl<'a> Model<'a> {
    fn BreakBefore(&mut self, Index: usize) {
        if Index < self.Tokens.len() && self.Tokens[Index].Breaks == 0 && self.Tokens[Index].Kind != TokenKind::Comment && !self.Pairs.Markup[Index] {
            self.Tokens[Index].Breaks = 1;
        }
    }

    pub fn AttachBraces(&mut self) {
        for Index in 1..self.Tokens.len() {
            if self.Tokens[Index].Breaks == 0 || self.Pairs.Markup[Index] {
                continue;
            }
            let Previous = &self.Tokens[Index - 1];
            if matches!(Previous.Kind, TokenKind::Comment | TokenKind::Directive) {
                continue;
            }
            let Joins = if self.Tokens[Index].Is("{") {
                Previous.IsAny(&[")", "=", "=>", ":"])
                    || (self.Style == "All" && !Previous.IsAny(&[";", "{", "}"]))
                    || (!Previous.IsAny(&["return", ";", "{", "}", "(", "[", ","]) && self.HasHeader(Index, AttachWords))
            } else {
                Previous.Is("}") && self.Tokens[Index].IsAny(&["else", "catch", "finally"])
            };
            if Joins {
                self.Tokens[Index].Breaks = 0;
                self.Tokens[Index].Gap = " ".to_string();
            }
        }
    }

    pub fn ExpandBlocks(&mut self) {
        for Open in 0..self.Tokens.len() {
            if !self.Blocks[Open] || self.Pairs.Markup[Open] {
                continue;
            }
            let Some(Close) = self.Pairs.Partner[Open] else {
                continue
            };
            if Close <= Open + 1 {
                continue;
            }
            self.BreakBefore(Open + 1);
            self.BreakBefore(Close);
            let After = Close + 1;
            if After < self.Tokens.len()
                && self.Tokens[After].Kind == TokenKind::Word
                && !self.Tokens[After].IsAny(&["else", "catch", "finally", "while"])
                && !self.Is(After + 1, ";")
                && !self.Is(After + 1, ",") {
                    self.BreakBefore(After);
                }
        }
    }

    fn InControlHeader(&self, Semicolon: usize) -> bool {
        let mut Position = Semicolon;
        while Position > 0 && self.Tokens[Position].Breaks == 0 {
            Position -= 1;
            if self.Tokens[Position].IsAny(&["{", "}"]) {
                return false;
            }
            if self.Tokens[Position].IsAny(&["if", "for", "switch"]) && !self.Is(Position + 1, "(") {
                return true;
            }
        }
        false
    }

    fn IsCaseLabel(&self, Colon: usize) -> bool {
        let Some(Open) = self.Pairs.Enclosing[Colon] else {
            return false
        };
        let mut Position = Colon;
        while Position > Open + 1 && self.Tokens[Position].Breaks == 0 && !self.Tokens[Position - 1].IsAny(&[";", "{", "}", ":"]) {
            Position -= 1;
        }
        self.Tokens[Position].IsAny(&["case", "default"]) && self.IsSwitch(Open)
    }

    pub fn SplitStatements(&mut self) {
        for Index in 0..self.Tokens.len() {
            let Next = Index + 1;
            if Next >= self.Tokens.len() || self.Pairs.Markup[Index] {
                continue;
            }
            let InBlock = self.Pairs.Enclosing[Index].map_or(true, |Open| self.Blocks[Open]);
            if !InBlock {
                continue;
            }
            if self.Tokens[Index].Is(";") && !self.Is(Next, "}") && !self.InControlHeader(Index) {
                self.BreakBefore(Next);
            }
            if self.Tokens[Index].Is(":") && self.IsCaseLabel(Index) && !self.Is(Next, "{") {
                self.BreakBefore(Next);
            }
        }
    }
}
