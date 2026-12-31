use crate::Configuration::Profile::LanguageProfile;
use crate::Support::Text::IsIdentifier;

const RegexPrefixKeywords: [&str; 13] = ["return", "typeof", "case", "do", "else", "in", "of", "new", "delete", "void", "throw", "yield", "await"];

#[derive(Clone, Copy, PartialEq)]
pub enum CharacterKind {
    Code,
    Text,
    Comment,
}

#[derive(Clone, Default)]
pub struct SourceLine {
    pub Characters: Vec<char>,
    pub Kinds: Vec<CharacterKind>,
    pub StartsInText: bool,
    pub StartsInComment: bool,
    pub EndsInText: bool,
    pub EndsInComment: bool,
}

pub struct SyntaxRules {
    pub LineComments: Vec<String>,
    pub BlockComments: Vec<(String, String)>,
    pub BlockStrings: Vec<(String, String)>,
    pub Quotes: Vec<String>,
    pub MultilineQuotes: Vec<String>,
    pub RawQuotes: Vec<String>,
    pub RawStringStyle: String,
    pub HeredocStyle: String,
    pub SemicolonInsertion: String,
    pub NestedComments: bool,
    pub CommentNeedsBoundary: bool,
    pub CharacterLiterals: bool,
    pub Lifetimes: bool,
    pub TemplateLiterals: bool,
    pub RegexLiterals: bool,
    pub BackslashEscapesCode: bool,
    pub Preprocessor: bool,
    pub Markup: bool,
    pub ContinuationIndent: bool,
}

impl SyntaxRules {
    pub fn FromProfile(Profile: &LanguageProfile) -> SyntaxRules {
        let LongestFirst = |Key: &str| {
            let mut Values = Profile.List(Key);
            Values.sort_by_key(|Value| std::cmp::Reverse(Value.len()));
            Values
        };
        SyntaxRules {
            LineComments: LongestFirst("LineComments"),
            BlockComments: Profile.Pairs("BlockComments"),
            BlockStrings: Profile.Pairs("BlockStrings"),
            Quotes: LongestFirst("Quotes"),
            MultilineQuotes: LongestFirst("MultilineQuotes"),
            RawQuotes: LongestFirst("RawQuotes"),
            RawStringStyle: Profile.Text("RawStringStyle"),
            HeredocStyle: Profile.Text("HeredocStyle"),
            SemicolonInsertion: Profile.Text("SemicolonInsertion"),
            NestedComments: Profile.Flag("NestedComments"),
            CommentNeedsBoundary: Profile.Flag("CommentNeedsBoundary"),
            CharacterLiterals: Profile.Flag("CharacterLiterals"),
            Lifetimes: Profile.Flag("Lifetimes"),
            TemplateLiterals: Profile.Flag("TemplateLiterals"),
            RegexLiterals: Profile.Flag("RegexLiterals"),
            BackslashEscapesCode: Profile.Flag("BackslashEscapesCode"),
            Preprocessor: Profile.Flag("Preprocessor"),
            Markup: Profile.Flag("Markup"),
            ContinuationIndent: Profile.Flag("ContinuationIndent"),
        }
    }
}

struct Scanner<'a> {
    Rules: &'a SyntaxRules,
    Characters: Vec<char>,
    Position: usize,
    Lines: Vec<SourceLine>,
    Current: SourceLine,
    Interpolations: Vec<usize>,
    Heredocs: Vec<String>,
}

pub fn Scan(Source: &str, Rules: &SyntaxRules) -> Vec<SourceLine> {
    let mut Machine = Scanner {
        Rules,
        Characters: Source.chars().collect(),
        Position: 0,
        Lines: Vec::new(),
        Current: SourceLine::default(),
        Interpolations: Vec::new(),
        Heredocs: Vec::new(),
    };
    if Machine.Matches("#!") && !Machine.Matches("#![") {
        Machine.ConsumeRestOfLine(CharacterKind::Comment);
    }
    while Machine.Position < Machine.Characters.len() {
        Machine.Step();
    }
    Machine.Lines.push(Machine.Current);
    Machine.Lines
}

impl<'a> Scanner<'a> {
    fn Peek(&self, Offset: usize) -> Option<char> {
        self.Characters.get(self.Position + Offset).copied()
    }

    fn Matches(&self, Pattern: &str) -> bool {
        Pattern.chars().enumerate().all(|(Offset, Character)| self.Peek(Offset) == Some(Character))
    }

    fn Consume(&mut self, Count: usize, Kind: CharacterKind) {
        for _ in 0..Count {
            let Some(Character) = self.Peek(0) else {
                return
            };
            self.Position += 1;
            if Character == '\n' {
                self.Current.EndsInText = Kind == CharacterKind::Text;
                self.Current.EndsInComment = Kind == CharacterKind::Comment;
                let Following = SourceLine {
                    StartsInText: Kind == CharacterKind::Text,
                    StartsInComment: Kind == CharacterKind::Comment,
                    ..SourceLine::default()
                };
                self.Lines.push(std::mem::replace(&mut self.Current, Following));
            } else {
                self.Current.Characters.push(Character);
                self.Current.Kinds.push(Kind);
            }
        }
    }

    fn ConsumeRestOfLine(&mut self, Kind: CharacterKind) {
        while !matches!(self.Peek(0), None | Some('\n')) {
            self.Consume(1, Kind);
        }
    }

    fn ScanClose(&mut self, Close: &str, Escapes: bool) {
        while self.Position < self.Characters.len() {
            if self.Matches(Close) {
                self.Consume(Close.chars().count(), CharacterKind::Text);
                return;
            }
            let Width = if Escapes && self.Peek(0) == Some('\\') {
                2
            } else {
                1
            };
            self.Consume(Width, CharacterKind::Text);
        }
    }

    fn ScanBlock(&mut self, Open: &str, Close: &str, Kind: CharacterKind, Nested: bool) {
        self.Consume(Open.chars().count(), Kind);
        let mut Depth = 1usize;
        while self.Position < self.Characters.len() {
            if self.Matches(Close) {
                self.Consume(Close.chars().count(), Kind);
                Depth -= 1;
                if Depth == 0 {
                    return;
                }
            } else if Nested && self.Matches(Open) {
                self.Consume(Open.chars().count(), Kind);
                Depth += 1;
            } else {
                self.Consume(1, Kind);
            }
        }
    }

    fn ScanTemplate(&mut self) {
        while self.Position < self.Characters.len() {
            if self.Matches("`") {
                self.Consume(1, CharacterKind::Text);
                return;
            }
            if self.Matches("${") {
                self.Consume(2, CharacterKind::Text);
                self.Interpolations.push(0);
                return;
            }
            let Width = if self.Peek(0) == Some('\\') {
                2
            } else {
                1
            };
            self.Consume(Width, CharacterKind::Text);
        }
    }

    fn AtBoundary(&self) -> bool {
        self.Position == 0 || matches!(self.Characters[self.Position - 1], ' ' | '\t' | '\n' | ';' | '(')
    }

    fn Step(&mut self) {
        let Rules = self.Rules;
        let Some(Character) = self.Peek(0) else {
            return
        };
        if Character == '\n' && !self.Heredocs.is_empty() {
            self.ScanHeredocs();
            return;
        }
        if let Some((Open, Close)) = Rules.BlockComments.iter().find(|(Open, _)| self.Matches(Open)) {
            self.ScanBlock(Open, Close, CharacterKind::Comment, Rules.NestedComments);
            return;
        }
        if Rules.LineComments.iter().any(|Marker| self.Matches(Marker)) && (!Rules.CommentNeedsBoundary || self.AtBoundary()) {
            self.ConsumeRestOfLine(CharacterKind::Comment);
            return;
        }
        if Rules.BackslashEscapesCode {
            if Character == '\\' && self.Peek(1) != Some('\n') {
                self.Consume(2, CharacterKind::Text);
                return;
            }
            if self.Matches("$'") {
                self.Consume(2, CharacterKind::Text);
                self.ScanClose("'", true);
                return;
            }
        }
        if let Some((Open, Close)) = Rules.BlockStrings.iter().find(|(Open, _)| self.Matches(Open)) {
            self.ScanBlock(Open, Close, CharacterKind::Text, false);
            return;
        }
        if self.ScanRawString() {
            return;
        }
        if !Rules.HeredocStyle.is_empty() && self.Matches("<<") && self.ScanHeredocStart() {
            return;
        }
        if let Some(Quote) = Rules.RawQuotes.iter().find(|Quote| self.Matches(Quote)) {
            self.Consume(Quote.chars().count(), CharacterKind::Text);
            self.ScanClose(Quote, false);
            return;
        }
        if let Some(Quote) = Rules.MultilineQuotes.iter().find(|Quote| self.Matches(Quote)) {
            self.Consume(Quote.chars().count(), CharacterKind::Text);
            self.ScanClose(Quote, true);
            return;
        }
        if Rules.TemplateLiterals && Character == '`' {
            self.Consume(1, CharacterKind::Text);
            self.ScanTemplate();
            return;
        }
        if Character == '\'' && (Rules.CharacterLiterals || Rules.Lifetimes) && !self.IsCharacterLiteral() {
            self.Consume(1, CharacterKind::Code);
            return;
        }
        if let Some(Quote) = Rules.Quotes.iter().find(|Quote| self.Matches(Quote)) {
            if self.ClosesOnLine(Quote) {
                self.Consume(Quote.chars().count(), CharacterKind::Text);
                self.ScanClose(Quote, true);
            } else {
                self.Consume(1, CharacterKind::Code);
            }
            return;
        }
        if Rules.RegexLiterals && Character == '/' && self.StartsRegex() {
            if let Some(Length) = self.RegexLength() {
                self.Consume(Length, CharacterKind::Text);
                return;
            }
        }
        if Character == '{' || Character == '}' {
            match (Character, self.Interpolations.last().copied()) {
                ('}', Some(0)) => {
                    self.Interpolations.pop();
                    self.Consume(1, CharacterKind::Text);
                    self.ScanTemplate();
                    return;
                }
                (_, Some(Depth)) => {
                    if let Some(Top) = self.Interpolations.last_mut() {
                        *Top = if Character == '{' {
                            Depth + 1
                        } else {
                            Depth - 1
                        };
                    }
                }
                _ => {}
            }
        }
        self.Consume(1, CharacterKind::Code);
    }

    fn IsCharacterLiteral(&self) -> bool {
        if self.Rules.Lifetimes {
            return self.Peek(1) == Some('\\') || self.Peek(2) == Some('\'');
        }
        let mut Start = self.Position;
        while Start > 0 && (IsIdentifier(self.Characters[Start - 1]) || self.Characters[Start - 1] == '\'') {
            Start -= 1;
        }
        !(Start < self.Position && self.Characters[Start].is_ascii_digit())
    }

    fn ClosesOnLine(&self, Quote: &str) -> bool {
        let Some(Closing) = Quote.chars().next() else {
            return false
        };
        let mut Offset = 1;
        while let Some(Character) = self.Peek(Offset) {
            if Character == '\\' {
                if self.Peek(Offset + 1) == Some('\n') {
                    return true;
                }
                Offset += 2;
                continue;
            }
            if Character == Closing {
                return true;
            }
            if Character == '\n' {
                return false;
            }
            Offset += 1;
        }
        false
    }

    fn StartsRegex(&self) -> bool {
        if matches!(self.Peek(1), None | Some('/' | '*' | '>' | '\n')) {
            return false;
        }
        let Written = &self.Current.Characters;
        let End = Written.iter().rposition(|Character| !Character.is_whitespace()).map_or(0, |Position| Position + 1);
        if End == 0 {
            return true;
        }
        let Last = Written[End - 1];
        if Last == '>' {
            return End >= 2 && Written[End - 2] == '=';
        }
        if "(,=:[!&|?{};+-*%^~".contains(Last) {
            return true;
        }
        let mut Start = End;
        while Start > 0 && IsIdentifier(Written[Start - 1]) {
            Start -= 1;
        }
        let LastWord: String = Written[Start..End].iter().collect();
        RegexPrefixKeywords.contains(&LastWord.as_str())
    }

    fn RegexLength(&self) -> Option<usize> {
        let mut Offset = 1;
        let mut InClass = false;
        while let Some(Character) = self.Peek(Offset) {
            match Character {
                '\\' => Offset += 1,
                '[' => InClass = true,
                ']' => InClass = false,
                '/' if !InClass => return Some(Offset + 1),
                '\n' => return None,
                _ => {}
            }
            Offset += 1;
        }
        None
    }

    fn ScanRawString(&mut self) -> bool {
        let Rules = self.Rules;
        let Some(Character) = self.Peek(0) else {
            return false
        };
        match Rules.RawStringStyle.as_str() {
            "Rust" => {
                if Character != 'r' {
                    return false;
                }
                if self.Position > 0 {
                    let Previous = self.Characters[self.Position - 1];
                    let BytePrefix = matches!(Previous, 'b' | 'c') && (self.Position < 2 || !IsIdentifier(self.Characters[self.Position - 2]));
                    if IsIdentifier(Previous) && !BytePrefix {
                        return false;
                    }
                }
                let Hashes = self.CountHashes(1);
                if self.Peek(1 + Hashes) != Some('"') {
                    return false;
                }
                let Close = format!("\"{}", "#".repeat(Hashes));
                self.Consume(2 + Hashes, CharacterKind::Text);
                self.ScanClose(&Close, false);
                true
            }
            "Swift" => {
                let Hashes = self.CountHashes(0);
                if Hashes == 0 || self.Peek(Hashes) != Some('"') {
                    return false;
                }
                let Close = format!("\"{}", "#".repeat(Hashes));
                self.Consume(1 + Hashes, CharacterKind::Text);
                self.ScanClose(&Close, false);
                true
            }
            "CPlusPlus" => {
                if Character != 'R' || self.Peek(1) != Some('"') {
                    return false;
                }
                let mut Delimiter = String::new();
                let mut Offset = 2;
                while let Some(Next) = self.Peek(Offset).filter(|Next| *Next != '(' && *Next != '\n') {
                    Delimiter.push(Next);
                    Offset += 1;
                }
                if self.Peek(Offset) != Some('(') {
                    return false;
                }
                let Close = format!("){Delimiter}\"");
                self.Consume(Offset + 1, CharacterKind::Text);
                self.ScanClose(&Close, false);
                true
            }
            "CSharp" => {
                let Some(Prefix) = ["$@\"", "@$\"", "@\""].into_iter().find(|Prefix| self.Matches(Prefix)) else {
                    return false
                };
                self.Consume(Prefix.len(), CharacterKind::Text);
                while self.Position < self.Characters.len() {
                    if self.Matches("\"\"") {
                        self.Consume(2, CharacterKind::Text);
                    } else if self.Matches("\"") {
                        self.Consume(1, CharacterKind::Text);
                        break;
                    } else {
                        self.Consume(1, CharacterKind::Text);
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn CountHashes(&self, From: usize) -> usize {
        let mut Count = 0;
        while self.Peek(From + Count) == Some('#') {
            Count += 1;
        }
        Count
    }

    fn ScanHeredocStart(&mut self) -> bool {
        let Rules = self.Rules;
        let Style = Rules.HeredocStyle.as_str();
        let mut Offset = 2;
        if Style == "Php" {
            if self.Peek(2) != Some('<') {
                return false;
            }
            Offset = 3;
        } else {
            if self.Peek(2) == Some('<') {
                self.Consume(3, CharacterKind::Code);
                return true;
            }
            if matches!(self.Peek(2), Some('-' | '~')) {
                Offset = 3;
            }
            let Written: String = self.Current.Characters.iter().collect();
            if Written.matches("((").count() > Written.matches("))").count() {
                return false;
            }
        }
        while self.Peek(Offset) == Some(' ') {
            Offset += 1;
        }
        let Quote = self.Peek(Offset).filter(|Character| matches!(Character, '\'' | '"'));
        if Quote.is_some() {
            Offset += 1;
        }
        let First = self.Peek(Offset);
        if !First.map_or(false, |Character| Character.is_alphabetic() || Character == '_') {
            return false;
        }
        if Style == "Ruby" && Quote.is_none() && Offset == 2 && !First.map_or(false, char::is_uppercase) {
            return false;
        }
        let mut Terminator = String::new();
        while let Some(Character) = self.Peek(Offset).filter(|Character| IsIdentifier(*Character)) {
            Terminator.push(Character);
            Offset += 1;
        }
        if Quote.is_some() && self.Peek(Offset) == Quote {
            Offset += 1;
        }
        self.Consume(Offset, CharacterKind::Code);
        self.Heredocs.push(Terminator);
        true
    }

    fn ScanHeredocs(&mut self) {
        let Rules = self.Rules;
        let Terminators = std::mem::take(&mut self.Heredocs);
        self.Consume(1, CharacterKind::Text);
        let Total = Terminators.len();
        for (Order, Terminator) in Terminators.iter().enumerate() {
            while self.Position < self.Characters.len() {
                let Line: String = self.Characters[self.Position..].iter().take_while(|Character| **Character != '\n').collect();
                self.Consume(Line.chars().count(), CharacterKind::Text);
                let Trimmed = Line.trim();
                let Closed = Trimmed == Terminator.as_str()
                    || (Rules.HeredocStyle != "Shell" && Trimmed.strip_prefix(Terminator.as_str()).map_or(false, |Rest| !Rest.starts_with(IsIdentifier)));
                if Closed && Order + 1 == Total {
                    return;
                }
                self.Consume(1, CharacterKind::Text);
                if Closed {
                    break;
                }
            }
        }
    }
}
