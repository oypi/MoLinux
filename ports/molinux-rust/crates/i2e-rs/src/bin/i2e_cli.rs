use clap::{Parser, ValueEnum};
use i2e_rs::{Dictionary, Direction, MatchMode};

#[derive(Copy, Clone, ValueEnum)]
enum CliDir {
    En2es,
    Es2en,
}

#[derive(Parser)]
#[command(name = "i2e-cli", about = "Diccionario Inglés↔Español Molinux (CLI)")]
struct Args {
    #[arg(short, long, value_enum, default_value_t = CliDir::En2es)]
    direction: CliDir,
    #[arg(short, long, help = "Coincidencia exacta de palabra")]
    exact: bool,
    word: String,
}

fn main() {
    let args = Args::parse();
    let dict = Dictionary::load_default();
    let dir = match args.direction {
        CliDir::En2es => Direction::EnglishToSpanish,
        CliDir::Es2en => Direction::SpanishToEnglish,
    };
    let mode = if args.exact {
        MatchMode::Exact
    } else {
        MatchMode::Raw
    };
    let results = dict.search(&args.word, dir, mode);
    if results.is_empty() {
        println!("Sin resultados para '{}'.", args.word);
        return;
    }
    for entry in results.iter().take(50) {
        match dir {
            Direction::EnglishToSpanish => println!("{} : {}", entry.english, entry.spanish),
            Direction::SpanishToEnglish => println!("{} : {}", entry.spanish, entry.english),
        }
    }
    if results.len() > 50 {
        println!("... ({} coincidencias totales)", results.len());
    }
}
