use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use serde::Serialize;
use serde::de::Deserialize;

pub struct TcpStreamManager {
    message_chunk: usize,
    stream: Arc<TcpStream>,
}

impl<'a> TcpStreamManager {
    pub fn new(message_size: usize, stream: &TcpStream) -> Self {
        Self {
            message_chunk: message_size,
            stream: Arc::new(stream.try_clone().expect("Couldn't clone client stream")),
        }
    }

    pub fn raw_read<T>(&self, buffer: &'a mut Vec<u8>) -> T
    where
        T: Deserialize<'a>,
    {
        let mut size = 0;
        loop {
            let mut byte_list = vec![0; self.message_chunk];
            let byte_count = (&*self.stream)
                .read(&mut byte_list)
                .expect("couldn't read mesage");

            buffer.extend(byte_list);
            size += byte_count;
            if byte_count < self.message_chunk {
                (&*self.stream).flush().expect("Couldn't flush");
                break;
            }
        }

        serde_json::from_slice::<T>(&buffer[..size]).expect("Couln't parse object")
    }

    pub fn raw_write(&self, message: impl Serialize) {
        let req = serde_json::to_vec(&message).expect("couldn't jsonify the request");
        (&*self.stream)
            .write_all(&req)
            .expect("Couldn't send message to server");

        (&*self.stream).flush().expect("Couldn't flush stream");
    }

    pub fn buf_read<T>(&self) -> T
    where
        T: Deserialize<'a>,
    {
        let mut reader = BufReader::new(*self.stream);
        let recv = Arc::new(
            reader
                .fill_buf()
                .expect("Couldn't read received message from stream")
                .to_vec(),
        );

        serde_json::from_slice(&*recv).expect("Couldn't parse received object")
    }
}
