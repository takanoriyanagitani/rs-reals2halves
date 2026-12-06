use std::io;
use std::process::ExitCode;

use rs_reals2halves::Mode;

fn io_envkey2val(key: &'static str) -> impl FnOnce() -> Result<String, io::Error> {
    move || std::env::var(key).or_else(|_| Ok(String::default()))
}

fn string2mode(s: String) -> Result<Mode, io::Error> {
    str::parse(&s)
}

fn io_bind<F, G, T, U, E>(impure: F, pure: G) -> impl FnOnce() -> Result<U, E>
where
    F: FnOnce() -> Result<T, E>,
    G: Fn(T) -> Result<U, E>,
{
    move || {
        let t: T = impure()?;
        pure(t)
    }
}

fn io_mode() -> impl FnOnce() -> Result<Mode, io::Error> {
    io_bind(io_envkey2val("ENV_HALF_MODE"), string2mode)
}

fn io_main() -> impl FnOnce() -> Result<(), io::Error> {
    || {
        let md: Mode = io_mode()()?;
        md.stdin2reals2le2halves2le2stdout()
    }
}

fn sub() -> Result<(), io::Error> {
    io_main()()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");

        let smode: String = io_envkey2val("ENV_HALF_MODE")().unwrap_or_default();
        eprintln!("ENV_HALF_MODE: {smode}");

        eprintln!("ENV_HALF_MODE=f16: f16");
        eprintln!("ENV_HALF_MODE=F16: f16");

        eprintln!("ENV_HALF_MODE=bf16: bfloat16");
        eprintln!("ENV_HALF_MODE=Bf16: bfloat16");
        eprintln!("ENV_HALF_MODE=BF16: bfloat16");
        eprintln!("ENV_HALF_MODE=bfloat16: bfloat16");

        ExitCode::FAILURE
    })
}
