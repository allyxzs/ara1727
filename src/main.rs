use ara1727::grafico::grafico_svg;
use ara1727::nucleo::{analyze, demo_input, parse_input};
use ara1727::web::serve;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1727 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => {
            println!("{}", analyze(&demo_input()).expect("demo valid").to_json());
            ExitCode::SUCCESS
        }
        Some("rotate") => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1727 rotate <file.json>");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(path)
                .map_err(|e| e.to_string())
                .and_then(|t| parse_input(&t))
                .and_then(|inp| analyze(&inp))
            {
                Ok(r) => { println!("{}", r.to_json()); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
        },
        _ => {
            eprintln!("usage: ara1727 <demo|rotate <file.json>|grafico [out.svg]|serve|--version>");
            ExitCode::FAILURE
        }
    }
}
