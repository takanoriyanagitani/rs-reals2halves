use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;

use half::bf16;
use half::f16;

pub fn real2f16(real: f32) -> f16 {
    f16::from_f32(real)
}

pub fn real2bf16(real: f32) -> bf16 {
    bf16::from_f32(real)
}

pub fn real2f16le(real: f32) -> [u8; 2] {
    real2f16(real).to_le_bytes()
}

pub fn real2bf16le(real: f32) -> [u8; 2] {
    real2bf16(real).to_le_bytes()
}

pub fn rdr2reals2halves2wtr<R, W, C>(mut reals: R, mut sink: W, conv: C) -> Result<(), io::Error>
where
    R: BufRead,
    W: Write,
    C: Fn([u8; 4]) -> [u8; 2],
{
    let mut buf: [u8; 4] = [0; 4];
    loop {
        let rslt = reals.read_exact(&mut buf);
        if let Err(e) = rslt {
            let kind = e.kind();
            match kind {
                io::ErrorKind::UnexpectedEof => return sink.flush(),
                _ => return Err(e),
            }
        }

        rslt?;

        let converted: [u8; 2] = conv(buf);
        sink.write_all(&converted)?;
    }
}

pub fn le2real2f16le(le: [u8; 4]) -> [u8; 2] {
    real2f16le(f32::from_le_bytes(le))
}

pub fn le2real2bf16le(le: [u8; 4]) -> [u8; 2] {
    real2bf16le(f32::from_le_bytes(le))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    F16,
    Bf16,
}

impl std::str::FromStr for Mode {
    type Err = io::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "f16" | "F16" => Ok(Self::F16),
            "bf16" | "Bf16" | "BF16" | "bfloat16" => Ok(Self::Bf16),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid mode: {s}"),
            )),
        }
    }
}

impl Mode {
    pub fn rdr2wtr<R, W>(&self, reals: R, sink: W) -> Result<(), io::Error>
    where
        R: BufRead,
        W: Write,
    {
        rdr2reals2halves2wtr(
            reals,
            sink,
            match self {
                Self::F16 => le2real2f16le,
                Self::Bf16 => le2real2bf16le,
            },
        )
    }
}

impl Mode {
    pub fn stdin2reals2le2halves2le2stdout(&self) -> Result<(), io::Error> {
        let o = io::stdout();
        let mut ol = o.lock();
        self.rdr2wtr(io::stdin().lock(), BufWriter::new(&mut ol))?;
        ol.flush()
    }
}
