//! xz/unxz/xzcat/lzma — multicall entry.

use sigmaos_xz::{mode_from_argv0, run};
use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let argv0 = env::args().next().unwrap_or_else(|| "xz".into());
    // `xz --format=lzma` style: first non-flag arg may be a subcommand alias
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let mode = mode_from_argv0(&argv0);
    match run(mode, &args) {
        Ok(st) => {
            if st.success() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("xz: {e}");
            ExitCode::FAILURE
        }
    }
}
