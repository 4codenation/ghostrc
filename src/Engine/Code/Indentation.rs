use crate::Engine::Code::Model::Model;
use crate::Lexing::Token::TokenKind;

fn LevelFor(Widths: &[usize], Width: usize) -> usize {
    if Widths.last().map_or(false, |Last| Width > *Last) {
        Widths.len()
    } else {
        Widths.iter().rposition(|Known| *Known <= Width).unwrap_or(0)
    }
}

impl<'a> Model<'a> {
    fn SwitchLevel(&self, Start: usize, Base: usize, Labelled: &mut [bool]) -> Option<usize> {
        let Open = self.Pairs.Enclosing[Start]?;
        if !self.IsSwitch(Open) {
            return None;
        }
        let First = &self.Tokens[Start];
        if First.Is("case") || (First.Is("default") && self.Is(Start + 1, ":")) {
            Labelled[Open] = true;
            return Some(if self.Options.IndentCaseLabels {
                Base
            } else {
                Base.saturating_sub(1)
            });
        }
        if Labelled[Open] {
            return Some(if self.Options.IndentCaseLabels {
                Base + 1
            } else {
                Base
            });
        }
        None
    }

    fn AccessLevel(&self, Start: usize, End: usize, Base: usize) -> Option<usize> {
        let Label = End == Start + 2 && self.Tokens[Start].IsAny(&["public", "private", "protected"]) && self.Is(Start + 1, ":");
        if Label {
            Some(Base.saturating_sub(1))
        } else {
            None
        }
    }

    fn ContinuationLevel(&self, Start: usize, Base: usize) -> Option<usize> {
        if !self.Rules.ContinuationIndent || self.Tokens[Start].Is("{") {
            return None;
        }
        if let Some(Open) = self.Pairs.Enclosing[Start] {
            if !self.Tokens[Open].Is("{") {
                return None;
            }
        }
        let mut Index = Start;
        loop {
            if Index == 0 {
                return None;
            }
            Index -= 1;
            if self.Tokens[Index].Kind != TokenKind::Comment {
                break;
            }
        }
        let Previous = &self.Tokens[Index];
        if Previous.IsAny(&[";", "{", ","]) || Previous.Kind == TokenKind::Directive {
            return None;
        }
        let First = &self.Tokens[Start];
        let Spaced = self.Tokens.get(Start + 1).map_or(false, |Next| !Next.Gap.is_empty());
        let Leading = First.IsAny(&[".", "?.", "&&", "||"]) || (Spaced && First.IsAny(&["?", ":", "+", "-", "|"]));
        let Trailing = Previous.IsAny(&["=", ":=", "=>", "&&", "||", "+", "-", "?"]);
        let Header = self.Pairs.Partner[Index].map_or(false, |Open| Open > 0 && self.Tokens[Open - 1].IsAny(&["if", "for", "while"]));
        let Braceless = Previous.Is("else") || (Previous.Is(")") && Header);
        if Leading || Trailing || Braceless {
            Some(Base + 1)
        } else {
            None
        }
    }

    pub fn BraceLevels(&self, Lines: &[(usize, usize)]) -> Vec<usize> {
        let mut LineOf = vec![0usize; self.Tokens.len()];
        for (Order, &(Start, End)) in Lines.iter().enumerate() {
            for Index in Start..End {
                LineOf[Index] = Order;
            }
        }
        let mut Levels: Vec<usize> = Vec::with_capacity(Lines.len());
        let mut Labelled = vec![false; self.Tokens.len()];
        for &(Start, End) in Lines {
            let First = &self.Tokens[Start];
            if First.Kind == TokenKind::Directive {
                Levels.push(0);
                continue;
            }
            let mut Opening = None;
            let mut Index = Start;
            while Index < End && self.Tokens[Index].IsAny(&[")", "]", "}", "</", "/>"]) {
                match self.Pairs.Partner[Index] {
                    Some(Partner) if Partner < Index => Opening = Some(Partner),
                    _ => break,
                }
                Index += 1;
            }
            if Opening.is_none() && First.Is(">") {
                Opening = self.Pairs.Enclosing[Start].filter(|&Open| self.Tokens[Open].Is("<"));
            }
            if let Some(Open) = Opening {
                let Matching = Levels.get(LineOf[Open]).copied().unwrap_or(0);
                Levels.push(Matching);
                continue;
            }
            let Base = match self.Pairs.Enclosing[Start] {
                Some(Open) => Levels.get(LineOf[Open]).map_or(0, |Level| Level + 1),
                None => 0,
            };
            let Level = self
                .SwitchLevel(Start, Base, &mut Labelled)
                .or_else(|| self.AccessLevel(Start, End, Base))
                .or_else(|| self.ContinuationLevel(Start, Base))
                .unwrap_or(Base);
            Levels.push(Level);
        }
        Levels
    }

    pub fn OffsideLevels(&self, Lines: &[(usize, usize)]) -> Vec<usize> {
        let mut Widths = vec![0usize];
        let mut Base = 0usize;
        let mut Levels = Vec::with_capacity(Lines.len());
        for &(Start, _) in Lines {
            let First = &self.Tokens[Start];
            let Depth = self.Depth(Start);
            let Level = if Depth > 0 || First.IsAny(&[")", "]", "}"]) {
                Base + Depth
            } else if Start > 0 && self.Tokens[Start - 1].Is("\\") {
                Base + 1
            } else if First.Kind == TokenKind::Comment {
                LevelFor(&Widths, First.Column)
            } else {
                while Widths.last().map_or(false, |Last| First.Column < *Last) {
                    Widths.pop();
                }
                if Widths.last().map_or(false, |Last| First.Column > *Last) {
                    Widths.push(First.Column);
                }
                Base = Widths.len() - 1;
                Base
            };
            Levels.push(Level);
        }
        Levels
    }
}
