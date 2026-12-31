use clap::Parser;

mod cli;
mod diagram_formatting;
mod file_tree;
mod json_formatting;
mod output;
mod path_finders;
mod tre;

fn main() {
    let inputs = cli::Interface::parse();
    if let Err(error) = std::fs::metadata(&inputs.path) {
        eprintln!("tre: {}: {}", inputs.path, error);
        std::process::exit(1);
    }
    let options: tre::RunOptions = inputs.into();
    tre::run(options)
}
