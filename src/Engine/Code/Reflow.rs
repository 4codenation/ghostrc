use crate::Engine::Code::Model::Model;
use crate::Lexing::Token::TokenKind;

const LineEnders: &[&str] = &[",", "(", "[", "{", "+", "-", "*", "/", "%", "&&", "||", "=", "==", "!=", "<", ">", "<=", ">=", "=>", "->", ".", ":", "|", "&", "?", "??"];
const LineStarters: &[&str] = &[")", "]", "}", ".", "?.", "+", "&&", "||", "?", ":"];

impl<'a> Model<'a> {
    fn LineIndent(&self, Index: usize) -> usize {
        let Step = if self.Options.UseTabs {
            self.Options.TabWidth
        } else {
            self.Options.IndentSize
        };
        let Nested = self.Depth(Index) * Step;
        if self.Offside {
            Nested.max(self.Tokens[Index].Column)
        } else {
            Nested
        }
    }

    fn Column(&self, Index: usize) -> usize {
        let mut Start = Index;
        let mut Width = 0;
        while Start > 0 && self.Tokens[Start].Breaks == 0 && Width <= self.Options.PrintWidth {
            Width += self.Length(Start - 1) + self.Separator(Start).chars().count();
            Start -= 1;
        }
        self.LineIndent(Start) + Width
    }

    fn FlatWidth(&self, Open: usize, Close: usize, Skipped: Option<usize>) -> usize {
        let mut Width = 0;
        for Index in Open..=Close {
            if Some(Index) == Skipped || self.Dropped[Index] {
                continue;
            }
            if Index > Open {
                Width += self.Separator(Index).chars().count();
            }
            Width += self.Length(Index);
            if Width > self.Options.PrintWidth {
                break;
            }
        }
        Width
    }

    fn TailWidth(&self, Close: usize) -> usize {
        let mut Width = 0;
        let mut Index = Close + 1;
        while Index < self.Tokens.len() && self.Tokens[Index].Breaks == 0 && Width <= self.Options.PrintWidth {
            if self.Tokens[Index].Kind == TokenKind::Comment {
                break;
            }
            Width += self.Separator(Index).chars().count() + self.Length(Index);
            Index += 1;
        }
        Width
    }

    fn TopCommas(&self, Open: usize, Close: usize) -> Option<Vec<usize>> {
        let mut Commas = Vec::new();
        let mut Angle = 0usize;
        let mut Pipe = false;
        let mut Previous = Open;
        let mut Index = Open + 1;
        while Index < Close {
            let Current = &self.Tokens[Index];
            if Current.Is(";") {
                return None;
            }
            if Current.Is("<") && Current.Gap.is_empty() && self.Tokens[Index - 1].Kind == TokenKind::Word {
                Angle += 1;
            } else if Current.Is(">") {
                Angle = Angle.saturating_sub(1);
            } else if Current.Is(">>") {
                Angle = Angle.saturating_sub(2);
            } else if Current.Is("|") {
                Pipe = !Pipe && self.PreviousIs(Index, &["(", ",", "=", "move", "{"]);
            } else if Current.Is(",") && Angle == 0 && !Pipe {
                if Index == Previous + 1 {
                    return None;
                }
                Previous = Index;
                Commas.push(Index);
            }
            if let Some(Partner) = self.Pairs.Partner[Index] {
                if Partner > Index {
                    Index = Partner;
                }
            }
            Index += 1;
        }
        Some(Commas)
    }

    fn IsReflowable(&self, Open: usize, Close: usize) -> bool {
        (Open + 1..Close).all(|Index| {
            let Current = &self.Tokens[Index];
            let Nested = Current.Is("{") && self.Blocks[Index] && self.Pairs.Partner[Index] != Some(Index + 1);
            !matches!(Current.Kind, TokenKind::Comment | TokenKind::Directive)
                && !Current.Value.contains('\n')
                && !Current.Verbatim
                && !self.Pairs.Markup[Index]
                && !Nested
        })
    }

    fn IsJoinable(&self, Open: usize, Close: usize) -> bool {
        (Open + 1..=Close).all(|Index| {
            let Current = &self.Tokens[Index];
            let Expanded = Current.Is("{")
                && self.Options.PreserveExpandedObjects
                && self.Tokens.get(Index + 1).map_or(false, |Next| Next.Breaks > 0)
                && self.Pairs.Partner[Index] != Some(Index + 1);
            if Expanded {
                return false;
            }
            Current.Breaks == 0 || self.Tokens[Index - 1].IsAny(LineEnders) || Current.IsAny(LineStarters)
        })
    }

    fn ForceBreak(&mut self, Index: usize) {
        if self.Tokens[Index].Breaks == 0 {
            self.Tokens[Index].Breaks = 1;
        }
    }

    fn Explode(&mut self, Open: usize, Close: usize, Commas: &[usize]) {
        self.ForceBreak(Open + 1);
        for &Comma in Commas {
            if Comma + 1 < Close {
                self.ForceBreak(Comma + 1);
            }
        }
        self.ForceBreak(Close);
    }

    fn Join(&mut self, Open: usize, Close: usize) {
        for Index in Open + 1..=Close {
            if self.Tokens[Index].Breaks == 0 {
                continue;
            }
            let Tight = self.Tokens[Index].IsAny(&[".", "?.", ")", "]", "}"]) || self.Tokens[Index - 1].IsAny(&["(", "[", "{", "."]);
            self.Tokens[Index].Gap = if Tight {
                String::new()
            } else {
                " ".to_string()
            };
            self.Tokens[Index].Breaks = 0;
        }
    }

    pub fn ReflowLists(&mut self) {
        for Open in 0..self.Tokens.len() {
            if !self.Tokens[Open].IsAny(&["(", "[", "{"]) || self.Pairs.Markup[Open] || self.Blocks[Open] {
                continue;
            }
            let Some(Close) = self.Pairs.Partner[Open] else {
                continue
            };
            if Close <= Open + 1 {
                continue;
            }
            let Some(Commas) = self.TopCommas(Open, Close) else {
                continue
            };
            if Commas.is_empty() || !self.IsReflowable(Open, Close) {
                continue;
            }
            let Trailing = Commas.last() == Some(&(Close - 1));
            let Items = Commas.len() + usize::from(!Trailing);
            let Removable = Trailing && Items > 1 && !self.PreviousIs(Open, &["!"]);
            let Fits = self.Options.ListStyle == "Fit";
            let Preserved = Fits && self.Tokens[Open].Is("{") && self.Tokens[Open + 1].Breaks > 0 && self.Options.PreserveExpandedObjects;
            let Skipped = if Trailing {
                Some(Close - 1)
            } else {
                None
            };
            let Width = self.Column(Open) + self.FlatWidth(Open, Close, Skipped) + self.TailWidth(Close);
            if Preserved || Width > self.Options.PrintWidth {
                self.Explode(Open, Close, &Commas);
                if !Trailing && self.Options.TrailingComma == "Required" {
                    self.Appended[Close] = true;
                }
                if Removable && self.Options.TrailingComma == "None" {
                    self.Dropped[Close - 1] = true;
                }
            } else if Fits && self.IsJoinable(Open, Close) {
                self.Join(Open, Close);
                if Removable && self.Options.TrailingComma != "Keep" {
                    self.Dropped[Close - 1] = true;
                }
            }
        }
    }

    pub fn WrapOperators(&mut self) {
        let mut Width = 0usize;
        let mut Candidate: Option<(usize, usize)> = None;
        for Index in 0..self.Tokens.len() {
            if Index == 0 || self.Tokens[Index].Breaks > 0 {
                Width = self.LineIndent(Index);
                Candidate = None;
            } else {
                Width += self.Separator(Index).chars().count();
            }
            Width += self.Length(Index);
            if Width > self.Options.PrintWidth {
                if let Some((Break, Before)) = Candidate {
                    self.Tokens[Break].Breaks = 1;
                    Width = self.LineIndent(Break) + self.Options.IndentSize + Width.saturating_sub(Before);
                    Candidate = None;
                }
            }
            let Next = Index + 1;
            if Next < self.Tokens.len() && self.Tokens[Index].IsAny(&["&&", "||"]) && self.Tokens[Next].Breaks == 0 && !self.Pairs.Markup[Index] {
                Candidate = Some((Next, Width));
            }
        }
    }
}
