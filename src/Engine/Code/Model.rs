use crate::Configuration::Options::FormatOptions;
use crate::Engine::Code::Pairs::{MatchPairs, Pairs};
use crate::Lexing::Scanner::SyntaxRules;
use crate::Lexing::Token::{ReadTokens, Token};
use crate::Pipeline::Finalize::OutputLine;

const MaximumDepth: usize = 64;

pub struct Model<'a> {
    pub Tokens: Vec<Token>,
    pub Pairs: Pairs,
    pub Blocks: Vec<bool>,
    pub Dropped: Vec<bool>,
    pub Appended: Vec<bool>,
    pub Options: &'a FormatOptions,
    pub Rules: &'a SyntaxRules,
    pub Offside: bool,
    pub Style: String,
}

impl<'a> Model<'a> {
    pub fn Is(&self, Index: usize, Value: &str) -> bool {
        self.Tokens.get(Index).map_or(false, |Found| Found.Is(Value))
    }

    pub fn PreviousIs(&self, Index: usize, Values: &[&str]) -> bool {
        Index > 0 && self.Tokens.get(Index - 1).map_or(false, |Found| Found.IsAny(Values))
    }

    pub fn Length(&self, Index: usize) -> usize {
        self.Tokens[Index].Value.chars().count()
    }

    pub fn Depth(&self, Index: usize) -> usize {
        let mut Depth = 0;
        let mut Current = self.Pairs.Enclosing[Index];
        while let Some(Open) = Current {
            if Depth >= MaximumDepth {
                break;
            }
            Depth += 1;
            Current = self.Pairs.Enclosing[Open];
        }
        Depth
    }
}

pub fn Format(Source: &str, Options: &FormatOptions, Rules: &SyntaxRules, Style: &str, Offside: bool, BaseLevel: usize) -> Vec<OutputLine> {
    let (Tokens, Markup) = ReadTokens(Source, Rules);
    let Matched = MatchPairs(&Tokens, Markup);
    let Count = Tokens.len();
    let mut Document = Model {
        Tokens,
        Pairs: Matched,
        Blocks: vec![false; Count],
        Dropped: vec![false; Count],
        Appended: vec![false; Count],
        Options,
        Rules,
        Offside,
        Style: Style.to_string(),
    };
    Document.ClassifyBlocks();
    if !Offside {
        if Options.BraceStyle == "Attach" {
            Document.AttachBraces();
        }
        if Options.ExpandShortBlocks {
            Document.ExpandBlocks();
            Document.SplitStatements();
        }
    }
    Document.ReflowLists();
    if Options.WrapLongLines {
        Document.WrapOperators();
    }
    Document.Render(BaseLevel)
}
