use std::{error::Error, fmt, net::TcpStream, sync::Arc};
mod cli;

use cli::Cli;
use common::{response::Response, tcp_reader::TcpStreamManager};
use serde::Serialize;

use crate::cli::create_request;

struct Client {
    tcp_stream_manager: TcpStreamManager,
}

struct PrintableVec(Vec<u8>);

impl fmt::Display for PrintableVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        self.0
            .iter()
            .for_each(|value| write!(f, " {} ", value).expect("couldn't display vect values"));
        write!(f, "]")?;

        Ok(())
    }
}

impl Client {
    pub fn new(addr: String) -> Result<Self, Box<dyn Error>> {
        // No need for an Arc here?
        let stream = Arc::new(TcpStream::connect(addr)?);
        let tcp_reader = TcpStreamManager::new(4096, &stream);

        Ok(Self {
            tcp_stream_manager: tcp_reader,
        })
    }

    pub fn send(&self, request: impl Serialize) {
        self.tcp_stream_manager.raw_write(request);
    }

    pub fn receive(&self) -> Response {
        let mut buffer = Vec::<u8>::new();
        self.tcp_stream_manager.raw_read(&mut buffer)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let cmd = Cli::parse()?;
    let client = Client::new("127.0.0.1:4040".to_string())?;
    client.send(create_request(cmd));
    client.receive();

    Ok(())
}
