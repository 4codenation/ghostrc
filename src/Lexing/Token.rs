use crate::Lexing::Scanner::{CharacterKind, Scan, SourceLine, SyntaxRules};
use crate::Support::Text::{CodeView, IsIdentifier, LeadingColumns};

const Operators: &[&str] = &[">>>=", "&^=", "===", "!==", ">>>", "<<=", ">>=", "...", "..=", "**=", "&&=", "||=", "??=", "<=>", "->*", "&^", "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<", ">>", "->", "=>", "::", "..", "??", "?.", ":=", "<-", "**"];
const MarkupOperators: &[&str] = &["</", "/>"];

#[derive(Clone, Copy, PartialEq)]
pub enum TokenKind {
    Word,
    Number,
    Text,
    Comment,
    Punctuation,
    Directive,
}

pub struct Token {
    pub Kind: TokenKind,
    pub Value: String,
    pub Breaks: usize,
    pub Gap: String,
    pub Column: usize,
    pub Verbatim: bool,
}

impl Token {
    pub fn Is(&self, Value: &str) -> bool {
        self.Kind != TokenKind::Text && self.Value == Value
    }

    pub fn IsAny(&self, Values: &[&str]) -> bool {
        self.Kind != TokenKind::Text && Values.contains(&self.Value.as_str())
    }
}

pub fn ReadTokens(Source: &str, Rules: &SyntaxRules) -> (Vec<Token>, bool) {
    let Lines = Scan(Source, Rules);
    let Markup = Rules.Markup
        && Lines.iter().any(|Line| {
            let View = CodeView(Line);
            View.contains("</") || View.contains("/>")
        });
    (Tokenize(&Lines, Rules.Preprocessor, Markup), Markup)
}

fn MatchesAt(Characters: &[char], Start: usize, Pattern: &str) -> bool {
    Pattern.chars().enumerate().all(|(Offset, Character)| Characters.get(Start + Offset) == Some(&Character))
}

fn OperatorLength(Line: &SourceLine, Start: usize, Markup: bool) -> usize {
    let Extra: &[&str] = if Markup {
        MarkupOperators
    } else {
        &[]
    };
    Extra
        .iter()
        .chain(Operators.iter())
        .find(|Operator| {
            MatchesAt(&Line.Characters, Start, Operator) && Line.Kinds[Start..Start + Operator.len()].iter().all(|Kind| *Kind == CharacterKind::Code)
        })
        .map_or(1, |Operator| Operator.len())
}

fn NumberLength(Characters: &[char], Start: usize) -> usize {
    let Hexadecimal = MatchesAt(Characters, Start, "0x") || MatchesAt(Characters, Start, "0X");
    let mut End = Start + 1;
    while End < Characters.len() {
        let Character = Characters[End];
        let Previous = Characters[End - 1];
        let Marker = if Hexadecimal {
            matches!(Previous, 'p' | 'P')
        } else {
            matches!(Previous, 'e' | 'E')
        };
        let Exponent = matches!(Character, '+' | '-') && Marker;
        let Fraction = Character == '.' && Characters.get(End + 1).map_or(false, |Next| Next.is_ascii_digit());
        let Separator = Character == '\'' && Characters.get(End + 1).map_or(false, |Next| Next.is_ascii_alphanumeric());
        if !(IsIdentifier(Character) || Exponent || Fraction || Separator) {
            break;
        }
        End += 1;
    }
    End - Start
}

fn Tokenize(Lines: &[SourceLine], Preprocessor: bool, Markup: bool) -> Vec<Token> {
    let mut Tokens: Vec<Token> = Vec::new();
    let mut Breaks = 0usize;
    let mut Continuing = false;
    let mut InDirective = false;
    for (Number, Line) in Lines.iter().enumerate() {
        if Number > 0 {
            Breaks += 1;
        }
        let Raw: String = Line.Characters.iter().collect();
        if InDirective {
            if let Some(Last) = Tokens.last_mut() {
                Last.Value.push('\n');
                Last.Value.push_str(Raw.trim_end());
            }
            InDirective = Raw.trim_end().ends_with('\\');
            Breaks = 0;
            continue;
        }
        let Column = LeadingColumns(&Line.Characters, 8);
        let Length = Line.Characters.len();
        let mut Index = 0;
        if Continuing {
            let Expected = if Line.StartsInText {
                CharacterKind::Text
            } else {
                CharacterKind::Comment
            };
            while Index < Length && Line.Kinds[Index] == Expected {
                Index += 1;
            }
            if let Some(Last) = Tokens.last_mut() {
                Last.Value.push('\n');
                Last.Value.extend(&Line.Characters[..Index]);
            }
            Breaks = 0;
            let Open = if Line.StartsInText {
                Line.EndsInText
            } else {
                Line.EndsInComment
            };
            Continuing = Open && Index == Length;
            if Index == Length {
                continue;
            }
        }
        if Preprocessor && Index == 0 && !Line.StartsInText && !Line.StartsInComment && Raw.trim_start().starts_with('#') {
            Tokens.push(Token { Kind: TokenKind::Directive, Value: Raw.trim().to_string(), Breaks, Gap: String::new(), Column, Verbatim: false });
            InDirective = Raw.trim_end().ends_with('\\');
            Breaks = 0;
            continue;
        }
        if Length == 0 && Line.StartsInText {
            Tokens.push(Token { Kind: TokenKind::Text, Value: String::new(), Breaks, Gap: String::new(), Column, Verbatim: true });
            Breaks = 0;
        }
        let mut Gap = String::new();
        while Index < Length {
            let Character = Line.Characters[Index];
            let Kind = Line.Kinds[Index];
            if Kind == CharacterKind::Code && Character.is_whitespace() {
                Gap.push(Character);
                Index += 1;
                continue;
            }
            let Start = Index;
            let Class = match Kind {
                CharacterKind::Text | CharacterKind::Comment => {
                    while Index < Length && Line.Kinds[Index] == Kind {
                        Index += 1;
                    }
                    if Kind == CharacterKind::Text {
                        TokenKind::Text
                    } else {
                        TokenKind::Comment
                    }
                }
                CharacterKind::Code if Character.is_alphabetic() || Character == '_' || Character == '$' => {
                    while Index < Length && Line.Kinds[Index] == CharacterKind::Code && (IsIdentifier(Line.Characters[Index]) || Line.Characters[Index] == '$') {
                        Index += 1;
                    }
                    TokenKind::Word
                }
                CharacterKind::Code if Character.is_ascii_digit() => {
                    Index += NumberLength(&Line.Characters, Index);
                    TokenKind::Number
                }
                CharacterKind::Code => {
                    Index += OperatorLength(Line, Index, Markup);
                    TokenKind::Punctuation
                }
            };
            let Value: String = Line.Characters[Start..Index].iter().collect();
            Tokens.push(Token { Kind: Class, Value, Breaks, Gap: std::mem::take(&mut Gap), Column, Verbatim: Start == 0 && Line.StartsInText });
            Breaks = 0;
        }
        if Breaks == 0 {
            if let Some(Last) = Tokens.last() {
                Continuing = (Line.EndsInText && Last.Kind == TokenKind::Text) || (Line.EndsInComment && Last.Kind == TokenKind::Comment);
            }
        }
    }
    Tokens
}
