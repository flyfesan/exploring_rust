use std::{error::Error, io::Write, net::TcpStream, time::Instant};
mod cli;

use cli::Cli;

fn main() -> Result<(), Box<dyn Error>> {
    let _now = Instant::now();
    let _cli = Cli::parse()?;

    let str = String::from("totot");
    let mut stream = TcpStream::connect("127.0.0.1:4040")?;
    let _ = stream.write_all(&str.as_bytes());

    Ok(())
}
