use std::{
    error::Error,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    thread::{self, JoinHandle},
};

use common::request::{Request, RequestCmd};
use common::response::Response;

use crate::timer::Timer;

mod message;
mod timer;

const MESSAGE_SIZE: usize = 4097;

// Perhaps have a state here and the message to the state of the server?
fn handle_connection(stream: &mut TcpStream) {
    let mut received_message = Vec::<u8>::new();
    let mut message_size = 0;
    loop {
        // This pattern is blocking. Either use the async/await thing or spawn a thread for this.

        let mut buf = vec![0; MESSAGE_SIZE];
        let byte_count = stream
            .read(&mut buf)
            .expect("Couldn't read size of the packet");

        received_message.extend(&buf);
        message_size += byte_count;
        if byte_count < MESSAGE_SIZE {
            stream.flush().expect("couldn't flush stream");
            break;
        }
    }

    let req: Request = serde_json::from_slice(&received_message[..message_size])
        .expect("Error while parsing the received request");

    println!("Received message: {req}");

    let timer = match req.cmd {
        RequestCmd::New => Timer::new(req.arg).expect("Couldn't create a new timer"),
        RequestCmd::Start => Timer::start(req.arg).expect("Couldn't start timer"),
        RequestCmd::Stop => Timer::stop(req.arg).expect("Couldn't stop timer"),
    };

    let response = serde_json::to_string(&Response {
        id: timer.id,
        name: timer.name,
        desc: timer.desc,
        created_at: timer.created_at,
        session_count: timer.session_count,
    })
    .expect("Cannot stringify the response");

    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().expect("could not flush stream");
}

fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:4040")?;
    let mut connection_list: Vec<JoinHandle<()>> = vec![];
    for mut stream in listener.incoming().flatten() {
        connection_list.push(thread::spawn(move || handle_connection(&mut stream)));
    }

    for connection in connection_list {
        connection.join().expect("Thread panicked");
    }

    Ok(())
}
