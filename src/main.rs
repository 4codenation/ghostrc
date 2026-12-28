#![allow(non_snake_case, non_upper_case_globals)]

mod Application;
mod CommandLine;
mod Configuration;
mod Engine;
mod FileDiscovery;
mod Formatter;
mod Json;
mod Layout;
mod Lexer;
mod Logger;

fn main() {
    std::process::exit(Application::Run(std::env::args().skip(1).collect()));
}
