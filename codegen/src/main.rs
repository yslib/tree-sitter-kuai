mod emit;
mod source;

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let args: Vec<_> = env::args().skip(1).collect();
    let (path, check) = match args.as_slice() {
        [path] => (path, false),
        [path, flag] if flag == "--check" => (path, true),
        _ => return Err("usage: kuai-editor-gen <GRAMMAR.ebnf> [--check]".into()),
    };
    let source = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let grammar = source::parse(&source)?;
    let (js, query) = emit::generate(&grammar)?;
    let mut stale = false;
    for (name, text) in [("grammar.js", js), ("queries/neovim/highlights.scm", query)] {
        let target = root.join(name);
        if fs::read_to_string(&target).is_ok_and(|s| s.replace("\r\n", "\n") == text) {
            continue;
        }
        if check {
            eprintln!("out of date: {name}");
            stale = true;
        } else {
            fs::create_dir_all(target.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::write(target, text).map_err(|e| format!("{name}: {e}"))?;
            println!("updated {name}");
        }
    }
    if stale {
        Err("regenerate editor files without --check".into())
    } else {
        Ok(())
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("kuai-editor-gen: {e}");
            ExitCode::FAILURE
        }
    }
}
