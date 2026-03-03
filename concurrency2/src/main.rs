use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const PORT: u16 = 8080;
const BUF_SIZE: usize = 1024;

fn handle_client(mut stream: TcpStream) {
    let peer = stream.peer_addr().unwrap();
    println!("[{}] Connection established", peer);

    let mut buf = [0u8; BUF_SIZE];
    let mut iteration = 0;

    loop {
        let n = match stream.read(&mut buf) {
            Ok(0) => {
                println!("[{}] Client disconnected", peer);
                break;
            }
            Ok(n) => n,
            Err(e) => {
                eprintln!("[{}] Read error: {}", peer, e);
                break;
            }
        };

        let received = String::from_utf8_lossy(&buf[..n]);
        println!("[{}] Read {} bytes: {:?}", peer, n, received.trim());

        iteration += 1;
        let sleep_ms = 200 + (iteration % 5) * 100;
        println!(
            "[{}] Processing (iteration {})... sleeping {}ms",
            peer, iteration, sleep_ms
        );
        thread::sleep(Duration::from_millis(sleep_ms));

        let processed: Vec<u8> = buf[..n].iter().map(|&b| b ^ 0xAB).collect();
        let checksum: u64 = processed.iter().map(|&b| b as u64).sum();
        println!("[{}] Processing done. Checksum: {}", peer, checksum);

        let response = format!(
            "OK iteration={} bytes_read={} checksum={} sleep_ms={}\n",
            iteration, n, checksum, sleep_ms
        );
        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("[{}] Write error: {}", peer, e);
            break;
        }
        println!("[{}] Wrote {} bytes", peer, response.len());
    }

    println!("[{}] Handler exiting", peer);
}

fn main() {
    let addr = format!("0.0.0.0:{}", PORT);
    let listener = TcpListener::bind(&addr).expect("Failed to bind");
    println!("Listening on {}", addr);
    println!("Connect with: nc localhost {}", PORT);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || handle_client(stream));
            }
            Err(e) => {
                eprintln!("Accept error: {}", e);
            }
        }
    }
}
