#![forbid(unsafe_code)]
use std::{env, io::Read, path::Path, process::ExitCode};
fn read(path: &Path) -> Result<String, String> {
    let mut s = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(4194305).read_to_string(&mut s))
        .map_err(|_| "Cannot read UTF-8 file")?;
    if s.len() > 4194304 {
        return Err("File exceeds 4 MiB".into());
    }
    Ok(s)
}
fn main() -> ExitCode {
    match run() {
        Ok(true) => {
            println!("Check passed");
            ExitCode::SUCCESS
        }
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn targets(line: &str) -> impl Iterator<Item = &str> {
    line.split("](")
        .skip(1)
        .filter_map(|s| s.split_once(')').map(|p| p.0))
        .map(|s| s.split(['#', '?']).next().unwrap_or("").trim())
        .filter(|s| !s.is_empty() && !s.contains([':', '\\']) && !s.starts_with('/'))
}
fn run() -> Result<bool, String> {
    let a: Vec<_> = env::args_os().collect();
    let [_, file] = a.as_slice() else {
        return Err("Usage: md-pathcheck FILE.md".into());
    };
    let root = Path::new(".")
        .canonicalize()
        .map_err(|_| "Cannot resolve root")?;
    let file = Path::new(file)
        .canonicalize()
        .map_err(|_| "Cannot resolve file")?;
    if !file.starts_with(&root) || !file.is_file() {
        return Err("Choose a project file".into());
    }
    let base = file.parent().ok_or("Missing parent")?;
    let mut ok = true;
    let mut fence = false;
    for (i, line) in read(&file)?.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        for t in targets(line) {
            if !base
                .join(t)
                .canonicalize()
                .is_ok_and(|p| p.starts_with(&root))
            {
                println!("Line {}: missing or outside root: {:?}", i + 1, t);
                ok = false
            }
        }
    }
    Ok(ok)
}
#[test]
fn links() {
    assert_eq!(
        targets("[a](a.md#x) ![b](b.png)").collect::<Vec<_>>(),
        ["a.md", "b.png"]
    )
}
#[test]
fn remote() {
    assert_eq!(targets("[x](https://example.org) [y](#here)").count(), 0)
}
#[test]
fn malformed() {
    assert_eq!(targets("[x](oops").count(), 0)
}
