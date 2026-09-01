use std::env;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use uuid4::{uuid_v4, validate};

const USAGE: &str = "usage: uuid4 [--count N] [--validate] [--help]\n\n  --count N    print N UUIDs (default: 1)\n  --validate  read candidate UUIDs from stdin\n  --help      show this message";

fn main() {
    if let Err(code) = run() {
        std::process::exit(code);
    }
}

fn run() -> Result<(), i32> {
    let mut count = 1usize;
    let mut validate_mode = false;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--count" => {
                let Some(raw) = args.next() else {
                    eprintln!("missing value for --count");
                    return Err(2);
                };
                count = raw.parse::<usize>().map_err(|_| {
                    eprintln!("--count expects a positive integer");
                    2
                })?;
                if count == 0 {
                    eprintln!("--count must be at least 1");
                    return Err(2);
                }
            }
            "--validate" => validate_mode = true,
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            other => {
                eprintln!("unknown argument: {other}");
                print_usage();
                return Err(2);
            }
        }
    }

    if validate_mode {
        validate_stdin()
    } else {
        write_uuids(count)
    }
}

fn write_uuids(count: usize) -> Result<(), i32> {
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    for _ in 0..count {
        let id = uuid_v4().map_err(|err| {
            eprintln!("failed to read random bytes: {err}");
            1
        })?;
        writeln!(out, "{id}").map_err(|err| {
            eprintln!("failed to write output: {err}");
            1
        })?;
    }

    out.flush().map_err(|err| {
        eprintln!("failed to flush output: {err}");
        1
    })?;
    Ok(())
}

fn validate_stdin() -> Result<(), i32> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let mut failed = false;

    for line in reader.lines() {
        let line = line.map_err(|err| {
            eprintln!("failed to read stdin: {err}");
            1
        })?;
        let candidate = line.trim();
        if candidate.is_empty() {
            continue;
        }

        match validate(candidate) {
            Ok(()) => {
                writeln!(out, "ok {candidate}").map_err(|err| {
                    eprintln!("failed to write output: {err}");
                    1
                })?;
            }
            Err(err) => {
                failed = true;
                writeln!(out, "invalid {candidate}: {err}").map_err(|err| {
                    eprintln!("failed to write output: {err}");
                    1
                })?;
            }
        }
    }

    out.flush().map_err(|err| {
        eprintln!("failed to flush output: {err}");
        1
    })?;

    if failed {
        Err(1)
    } else {
        Ok(())
    }
}

fn print_usage() {
    println!("{USAGE}");
}
