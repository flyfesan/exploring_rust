use std::{error::Error, io::Write, net::TcpStream, time::Instant};
mod cli;
mod request;

use cli::Cli;
use request::Request;

fn main() -> Result<(), Box<dyn Error>> {
    let _now = Instant::now();
    let cmd = Cli::parse()?;
    let req = serde_json::to_string(&Request::new(cmd))?;

    let mut stream = TcpStream::connect("127.0.0.1:4040")?;
    let _ = stream.write_all(&req.as_bytes());

    Ok(())
}
