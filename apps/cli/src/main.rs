//! `leneditor-cli commands` lists the registry; `leneditor-cli check-preset FILE` validates a `.lenpreset`.

use std::process::ExitCode;

use len_core::{Registry, preset::Preset};
use len_photo::DevelopSettings;

fn main() -> ExitCode {
    let mut registry: Registry<DevelopSettings> = Registry::new();
    len_photo::register(&mut registry);
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["commands"] => {
            for s in registry.specs() {
                let params = serde_json::to_string(s.params).unwrap_or_default();
                println!("{}\tpreset_safe={}\t{}", s.id, s.preset_safe, params);
            }
            ExitCode::SUCCESS
        }
        ["check-preset", path] => {
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("{path}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match Preset::parse(&text).and_then(|p| p.build(&registry).map(|c| (p, c.len()))) {
                Ok((p, n)) => {
                    println!("ok: \"{}\" ({n} steps)", p.name);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: leneditor-cli commands | check-preset FILE.lenpreset");
            ExitCode::from(2)
        }
    }
}
