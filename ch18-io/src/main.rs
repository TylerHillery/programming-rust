use std::io::{self, ErrorKind, Read, Write}; 
use std::io::prelude::*;
use std::thread;
use std::net::TcpListener;

const DEFAULT_BUF_SIZE: usize = 8 * 1024;

pub fn copy<R, W>(reader: &mut R, writer: &mut W) -> io::Result<u64>
where
    R: Read + ?Sized,
    W: Write + ?Sized,
{
    let mut buf = [0; DEFAULT_BUF_SIZE];
    let mut written = 0;

    loop {
        let len = match reader.read(&mut buf) {
            Ok(0) => return Ok(written),
            Ok(len) => len,
            Err(ref e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        writer.write_all(&buf[..len])?;
        written += len as u64;
    }
}

fn grep<R>(target: &str, reader: R) -> io::Result<()> 
where
    R: BufRead,
{
    for line_result in reader.lines() {
        let line = line_result?;
        if line.contains(target) {
            println!("{line}");
        }
    }
    Ok(())
}

fn echo_main(addr: &str) -> io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    println!("Listening on {addr}");
    loop {
        let (mut stream, addr) = listener.accept()?;
        println!("connection recieved from {addr}");

        let mut write_stream = stream.try_clone()?;

        thread::spawn(move || {
            io::copy(&mut stream, &mut write_stream)
                .expect("error in client thread");   
            println!("connection closed");
        });
    }
}

 
fn main() {
    echo_main("127.0.0.1:17007").expect("error: ");
}
