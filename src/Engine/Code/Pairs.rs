use crate::Lexing::Token::{Token, TokenKind};
use crate::Support::Text::FirstWord;

pub struct Pairs {
    pub Partner: Vec<Option<usize>>,
    pub Enclosing: Vec<Option<usize>>,
    pub Markup: Vec<bool>,
}

#[derive(Clone)]
struct Frame {
    Index: usize,
    Opener: char,
    Content: bool,
}

fn TrackDirective(Value: &str, Stack: &mut Vec<Frame>, Snapshots: &mut Vec<Vec<Frame>>) {
    match FirstWord(Value.trim_start_matches('#').trim_start()) {
        "if" | "ifdef" | "ifndef" => Snapshots.push(Stack.clone()),
        "else" | "elif" => {
            if let Some(Snapshot) = Snapshots.last() {
                Stack.clone_from(Snapshot);
            }
        }
        "endif" => {
            Snapshots.pop();
        }
        _ => {}
    }
}

fn OpensTag(Tokens: &[Token], Index: usize, InContent: bool) -> bool {
    let Some(Next) = Tokens.get(Index + 1) else {
        return false
    };
    if !Next.Gap.is_empty() || Next.Breaks > 0 || !(Next.Kind == TokenKind::Word || Next.Is(">")) {
        return false;
    }
    if InContent {
        return true;
    }
    if Tokens.get(Index + 2).map_or(false, |After| After.Is(",") || After.Is("extends")) {
        return false;
    }
    match Index.checked_sub(1).map(|Position| &Tokens[Position]) {
        None => true,
        Some(Previous) => Previous.IsAny(&["(", "{", "[", "=", ",", ":", "?", "&&", "||", "=>", ">", ";", "return", "|", "&"]),
    }
}

fn Close(Found: &mut Pairs, Stack: &mut Vec<Frame>, Index: usize, Opener: char) {
    let Some(Position) = Stack.iter().rposition(|Entry| Entry.Opener == Opener || Entry.Opener == '<') else {
        return
    };
    if Stack[Position].Opener != Opener {
        return;
    }
    let Open = Stack[Position].Index;
    Stack.truncate(Position);
    Found.Partner[Open] = Some(Index);
    Found.Partner[Index] = Some(Open);
    Found.Enclosing[Index] = Stack.last().map(|Top| Top.Index);
    Found.Markup[Index] = Stack.last().map_or(false, |Top| Top.Opener == '<');
}

pub fn MatchPairs(Tokens: &[Token], Markup: bool) -> Pairs {
    let Count = Tokens.len();
    let mut Found = Pairs { Partner: vec![None; Count], Enclosing: vec![None; Count], Markup: vec![false; Count] };
    let mut Stack: Vec<Frame> = Vec::new();
    let mut Snapshots: Vec<Vec<Frame>> = Vec::new();
    let mut ClosingTag = false;
    for (Index, Current) in Tokens.iter().enumerate() {
        Found.Enclosing[Index] = Stack.last().map(|Top| Top.Index);
        Found.Markup[Index] = ClosingTag || Stack.last().map_or(false, |Top| Top.Opener == '<');
        if Current.Kind == TokenKind::Directive {
            TrackDirective(&Current.Value, &mut Stack, &mut Snapshots);
            continue;
        }
        if Current.Kind != TokenKind::Punctuation {
            continue;
        }
        match Current.Value.as_str() {
            "(" => Stack.push(Frame { Index, Opener: '(', Content: false }),
            "[" => Stack.push(Frame { Index, Opener: '[', Content: false }),
            "{" => Stack.push(Frame { Index, Opener: '{', Content: false }),
            ")" => Close(&mut Found, &mut Stack, Index, '('),
            "]" => Close(&mut Found, &mut Stack, Index, '['),
            "}" => Close(&mut Found, &mut Stack, Index, '{'),
            "<" if Markup => {
                let InContent = Stack.last().map_or(false, |Top| Top.Opener == '<' && Top.Content);
                if OpensTag(Tokens, Index, InContent) {
                    Stack.push(Frame { Index, Opener: '<', Content: false });
                    Found.Markup[Index] = true;
                }
            }
            "</" if Markup => {
                Close(&mut Found, &mut Stack, Index, '<');
                Found.Markup[Index] = true;
                ClosingTag = true;
            }
            "/>" if Markup => {
                if Stack.last().map_or(false, |Top| Top.Opener == '<' && !Top.Content) {
                    Close(&mut Found, &mut Stack, Index, '<');
                }
                Found.Markup[Index] = true;
            }
            ">" if Markup => {
                if ClosingTag {
                    ClosingTag = false;
                } else if let Some(Top) = Stack.last_mut() {
                    if Top.Opener == '<' {
                        Top.Content = true;
                    }
                }
            }
            _ => {}
        }
    }
    Found
}
