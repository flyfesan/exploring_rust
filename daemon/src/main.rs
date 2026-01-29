use std::{
    error::Error,
    io::Read,
    net::{TcpListener, TcpStream},
};

fn handle_conn(stream: &mut TcpStream) {
    let mut buf = [0; 128];
    let _ = stream.read(&mut buf);
    println!("Received message:\n{:?}", str::from_utf8(&buf));
}

fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:4040")?;
    for stream in listener.incoming() {
        if let Ok(mut stream) = stream {
            std::thread::spawn(move || handle_conn(&mut stream));
        }
    }

    Ok(())
}
