use std::io::{Read, Write};
use std::net::TcpStream;

fn main() {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:5557".to_string());
    let mut stream = TcpStream::connect(&addr).expect("connect failed");
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("write failed");
    let mut out = String::new();
    stream.read_to_string(&mut out).expect("read failed");
    println!("{}", out);
}
