#![allow(non_snake_case, non_upper_case_globals)]

mod Application;

mod CommandLine {
    pub mod Arguments;
}

mod Configuration {
    pub mod Options;
    pub mod Profile;
    pub mod Settings;
}

mod Engine {
    pub mod Code {
        pub mod Blocks;
        pub mod Indentation;
        pub mod Model;
        pub mod Pairs;
        pub mod Reflow;
        pub mod Render;
        pub mod Reshape;
        pub mod Spacing;
    }
    pub mod Markdown;
    pub mod Markup;
    pub mod Shell;
    pub mod Whitespace;
    pub mod Yaml;
}

mod Lexing {
    pub mod Scanner;
    pub mod Token;
}

mod Pipeline {
    pub mod Finalize;
    pub mod Format;
    pub mod Integrity;
}

mod Support {
    pub mod Json;
    pub mod Logger;
    pub mod Text;
}

mod Workspace {
    pub mod Difference;
    pub mod Discovery;
    pub mod Processing;
    pub mod Watch;
    pub mod Writer;
}

fn main() {
    std::process::exit(Application::Run(std::env::args().skip(1).collect()));
}
