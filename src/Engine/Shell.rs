use crate::Configuration::Options::FormatOptions;
use crate::Lexing::Scanner::{CharacterKind, Scan, SourceLine, SyntaxRules};
use crate::Pipeline::Finalize::OutputLine;
use crate::Support::Text::{CodeView, IndentLevel};

#[derive(Clone, Copy, PartialEq)]
enum BlockKind {
    Block,
    Case,
    CaseArm,
}

struct Frame {
    Kind: BlockKind,
    Level: usize,
    SeenIn: bool,
}

impl Frame {
    fn New(Kind: BlockKind, Level: usize) -> Frame {
        Frame { Kind, Level, SeenIn: false }
    }
}

fn Flush(Word: &mut String, Tokens: &mut Vec<String>) {
    if !Word.is_empty() {
        Tokens.push(std::mem::take(Word));
    }
}

fn Tokenize(Line: &SourceLine) -> Vec<String> {
    let mut Tokens: Vec<String> = Vec::new();
    let mut Word = String::new();
    let mut AfterSeparator = false;
    for (Character, Kind) in Line.Characters.iter().copied().zip(Line.Kinds.iter().copied()) {
        let Separator = Kind == CharacterKind::Code && matches!(Character, ';' | '&' | '|');
        match Kind {
            CharacterKind::Comment => Flush(&mut Word, &mut Tokens),
            CharacterKind::Text => Word.push('"'),
            CharacterKind::Code if Separator => {
                Flush(&mut Word, &mut Tokens);
                let Count = Tokens.len();
                if AfterSeparator && Count > 0 {
                    Tokens[Count - 1].push(Character);
                } else {
                    Tokens.push(Character.to_string());
                }
            }
            CharacterKind::Code if matches!(Character, '(' | ')') => {
                Flush(&mut Word, &mut Tokens);
                Tokens.push(Character.to_string());
            }
            CharacterKind::Code if Character.is_whitespace() => Flush(&mut Word, &mut Tokens),
            CharacterKind::Code => Word.push(Character),
        }
        AfterSeparator = Separator;
    }
    Flush(&mut Word, &mut Tokens);
    Tokens
}

fn PlaceTokens(Tokens: &[String], Stack: &mut Vec<Frame>, Inherited: usize) -> usize {
    let mut Level = Inherited;
    let mut Command = true;
    for (Order, Token) in Tokens.iter().enumerate() {
        let First = Order == 0;
        let PatternPosition = Stack.last().map_or(false, |Top| Top.Kind == BlockKind::Case && Top.SeenIn);
        match Token.as_str() {
            "fi" | "done" | "}" if Command => {
                if let Some(Popped) = Stack.pop() {
                    if First {
                        Level = Popped.Level;
                    }
                }
            }
            Word @ ("else" | "elif") if Command => {
                if let Some(Popped) = Stack.pop() {
                    if First {
                        Level = Popped.Level;
                    }
                    if Word == "else" {
                        Stack.push(Frame::New(BlockKind::Block, Popped.Level));
                    }
                }
            }
            "then" | "do" if Command => Stack.push(Frame::New(BlockKind::Block, Level)),
            "{" if Command || Order + 1 == Tokens.len() => Stack.push(Frame::New(BlockKind::Block, Level)),
            "case" if Command => Stack.push(Frame::New(BlockKind::Case, Level)),
            "in" => {
                if let Some(Top) = Stack.last_mut() {
                    if Top.Kind == BlockKind::Case {
                        Top.SeenIn = true;
                    }
                }
            }
            "esac" if Command => {
                if Stack.last().map_or(false, |Top| Top.Kind == BlockKind::CaseArm) {
                    Stack.pop();
                }
                if let Some(Popped) = Stack.pop() {
                    if First {
                        Level = Popped.Level;
                    }
                }
            }
            "(" if !PatternPosition => Stack.push(Frame::New(BlockKind::Block, Level)),
            ")" if PatternPosition => Stack.push(Frame::New(BlockKind::CaseArm, Level)),
            ")" => {
                if let Some(Popped) = Stack.pop() {
                    if First {
                        Level = Popped.Level;
                    }
                }
            }
            ";;" | ";&" | ";;&" => {
                if Stack.last().map_or(false, |Top| Top.Kind == BlockKind::CaseArm) {
                    Stack.pop();
                }
            }
            _ => {}
        }
        Command = matches!(Token.as_str(), ";" | ";;" | "&" | "&&" | "|" | "||" | "(" | ")" | ";&" | ";;&" | "then" | "do" | "else" | "{" | "!" | "if" | "elif" | "while" | "until");
    }
    Level
}

pub fn Format(Source: &str, Options: &FormatOptions, Rules: &SyntaxRules) -> Vec<OutputLine> {
    let mut Stack: Vec<Frame> = Vec::new();
    let mut Continued = false;
    let mut Output = Vec::new();
    for Line in Scan(Source, Rules) {
        let Inherited = Stack.last().map_or(0, |Top| Top.Level + 1) + usize::from(Continued);
        let Level = PlaceTokens(&Tokenize(&Line), &mut Stack, Inherited);
        let View = CodeView(&Line);
        Continued = View.ends_with('\\') || View.ends_with('|') || View.ends_with("&&");
        let Raw: String = Line.Characters.iter().collect();
        let Content = Raw.trim_start();
        let Text = if Line.StartsInText {
            Raw.clone()
        } else if Content.is_empty() {
            String::new()
        } else {
            format!("{}{Content}", IndentLevel(Level, Options))
        };
        let EscapedSpace = Raw.trim_end().len() < Raw.len() && Raw.trim_end().ends_with('\\');
        Output.push(OutputLine {
            Text,
            StartsProtected: Line.StartsInText,
            EndsProtected: Line.EndsInText || EscapedSpace,
            ..OutputLine::default()
        });
    }
    Output
}
