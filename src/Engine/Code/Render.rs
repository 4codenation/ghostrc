use crate::Engine::Code::Model::Model;
use crate::Lexing::Token::TokenKind;
use crate::Pipeline::Finalize::OutputLine;
use crate::Support::Text::IndentLevel;

const MaximumBlankRun: usize = 16;

impl<'a> Model<'a> {
    fn LineRanges(&self) -> Vec<(usize, usize)> {
        let mut Ranges: Vec<(usize, usize)> = Vec::new();
        for Index in 0..self.Tokens.len() {
            if self.Dropped[Index] {
                continue;
            }
            match Ranges.last_mut() {
                Some(Last) if self.Tokens[Index].Breaks == 0 => Last.1 = Index + 1,
                _ => Ranges.push((Index, Index + 1)),
            }
        }
        Ranges
    }

    pub fn Render(&self, BaseLevel: usize) -> Vec<OutputLine> {
        let Lines = self.LineRanges();
        let Levels = if self.Offside {
            self.OffsideLevels(&Lines)
        } else {
            self.BraceLevels(&Lines)
        };
        let mut Output = Vec::with_capacity(Lines.len());
        for (&(Start, End), Level) in Lines.iter().zip(Levels) {
            let First = &self.Tokens[Start];
            for _ in 1..First.Breaks.min(MaximumBlankRun) {
                Output.push(OutputLine::default());
            }
            let Raw = First.Verbatim || First.Kind == TokenKind::Directive;
            let mut Current = if Raw {
                String::new()
            } else {
                IndentLevel(Level + BaseLevel, self.Options)
            };
            let mut StartsProtected = First.Verbatim;
            let mut OpensBlock = false;
            for Index in Start..End {
                if self.Dropped[Index] {
                    continue;
                }
                if Index > Start {
                    Current.push_str(&self.Separator(Index));
                }
                let Found = &self.Tokens[Index];
                let mut Pieces = Found.Value.split('\n');
                Current.push_str(Pieces.next().unwrap_or_default());
                for Piece in Pieces {
                    let Literal = Found.Kind == TokenKind::Text;
                    let Starred = Found.Kind == TokenKind::Comment && Piece.trim_start().starts_with('*');
                    Output.push(OutputLine { Text: std::mem::take(&mut Current), StartsProtected, EndsProtected: Literal, ..OutputLine::default() });
                    StartsProtected = !Starred;
                    Current = if Starred {
                        format!("{} {}", IndentLevel(Level + BaseLevel, self.Options), Piece.trim_start())
                    } else {
                        Piece.to_string()
                    };
                }
                if self.Appended.get(Index + 1) == Some(&true) {
                    Current.push(',');
                }
                OpensBlock = Found.Is("{");
            }
            Output.push(OutputLine { Text: Current, StartsProtected, EndsProtected: false, OpensBlock, ClosesBlock: First.Is("}") });
        }
        Output
    }
}
