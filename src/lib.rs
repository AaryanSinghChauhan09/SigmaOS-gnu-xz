//! sigmaos-xz — XZ Utils compatible CLI over the system xz backend.
//!
//! Multicall binary: argv[0] or `--format` selects xz/unxz/xzcat/lzma/
//! lzcat behavior; normalizes flags (-d/-k/-c/-f/-T/--format/--check)
//! and reports backend errors faithfully.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, ExitStatus};

/// argv0 -> backend mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Compress,
    Decompress,
    Stdout,
}

/// Determine mode from argv[0] basename.
pub fn mode_from_argv0(argv0: &str) -> Mode {
    let base = Path::new(argv0)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    match base {
        "unxz" | "unlzma" | "lzmainfo" => Mode::Decompress,
        "xzcat" | "lzcat" => Mode::Stdout,
        _ => Mode::Compress,
    }
}

/// Translate our normalized args into xz(1) arguments.
/// `mode` supplies implied -d/-c when the user didn't specify.
pub fn build_args(mode: Mode, args: &[OsString]) -> Vec<OsString> {
    let mut out: Vec<OsString> = Vec::new();
    let mut decompress = mode == Mode::Decompress;
    let mut stdout = mode == Mode::Stdout;
    let mut keep = false;
    let mut check = false;
    let mut list = false;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let s = a.to_string_lossy();
        match s.as_ref() {
            "-d" | "--decompress" | "--uncompress" => decompress = true,
            "-c" | "--stdout" | "--to-stdout" => stdout = true,
            "-k" | "--keep" => keep = true,
            "-t" | "--test" => check = true,
            "-l" | "--list" => list = true,
            "-z" | "--compress" => {}
            "-f" | "--force" | "--long-help" | "-h" | "--help" | "-V" | "--version" => {
                out.push(a.clone());
            }
            "-T" | "--threads" => {
                out.push(a.clone());
                if i + 1 < args.len() {
                    i += 1;
                    out.push(args[i].clone());
                }
            }
            "--format" | "-F" => {
                out.push(a.clone());
                if i + 1 < args.len() {
                    i += 1;
                    out.push(args[i].clone());
                }
            }
            "--robot" | "--quiet" | "-q" | "-v" | "--verbose" => {
                out.push(a.clone());
            }
            _ if s.starts_with('-') && s.len() > 1 => {
                out.push(a.clone());
            }
            _ => files.push(a.clone()),
        }
        i += 1;
    }
    if decompress && !check && !list {
        out.push(OsString::from("-d"));
    }
    if stdout {
        out.push(OsString::from("-c"));
    }
    if keep {
        out.push(OsString::from("-k"));
    }
    if check {
        out.push(OsString::from("-t"));
    }
    if list {
        out.push(OsString::from("-l"));
    }
    out.extend(files);
    out
}

/// Locate the xz backend.
pub fn find_backend() -> Option<String> {
    for cand in ["xz", "xzcat"] {
        if Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(cand.to_string());
        }
    }
    None
}

/// Run the backend; returns its exit status.
pub fn run(mode: Mode, args: &[OsString]) -> std::io::Result<ExitStatus> {
    let backend = find_backend().unwrap_or_else(|| "xz".into());
    let argv = build_args(mode, args);
    Command::new(&backend).args(&argv).status()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn argv0_modes() {
        assert_eq!(mode_from_argv0("/usr/bin/xz"), Mode::Compress);
        assert_eq!(mode_from_argv0("unxz"), Mode::Decompress);
        assert_eq!(mode_from_argv0("xzcat"), Mode::Stdout);
        assert_eq!(mode_from_argv0("lzcat"), Mode::Stdout);
    }

    #[test]
    fn args_normalize() {
        let args: Vec<OsString> = ["file.xz", "-k"].iter().map(OsString::from).collect();
        let out = build_args(Mode::Decompress, &args);
        let strs: Vec<&str> = out.iter().map(|s| s.to_str().unwrap()).collect();
        assert!(strs.contains(&"-d"));
        assert!(strs.contains(&"-k"));
        assert!(strs.contains(&"file.xz"));
    }

    #[test]
    fn decompress_dedup() {
        let args: Vec<OsString> = ["-d", "f.xz"].iter().map(OsString::from).collect();
        let out = build_args(Mode::Decompress, &args);
        let count = out.iter().filter(|a| *a == OsStr::new("-d")).count();
        assert_eq!(count, 1);
    }
}
