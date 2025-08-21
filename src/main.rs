use std::{
    env,
    io::{self, BufRead},
    net::UdpSocket,
    thread,
};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <local_port> <target_ip:port>", args[0]);
        std::process::exit(1);
    }

    let local_port = &args[1];
    let target_addr = &args[2];

    // Bind UDP socket to local port
    let socket = UdpSocket::bind(format!("0.0.0.0:{}", local_port))?;
    socket.set_nonblocking(true)?; // So recv won't block if nothing is received
    println!("Bound to local port: {}", local_port);
    println!("Sending to target: {}", target_addr);
    println!("Type messages below to send via UDP:");

    // Clone the socket for the receive thread
    let recv_socket = socket.try_clone()?;

    // Spawn a thread to listen for incoming messages
    thread::spawn(move || {
        let mut buf = [0u8; 1024];
        loop {
            match recv_socket.recv_from(&mut buf) {
                Ok((amt, src)) => {
                    let msg = String::from_utf8_lossy(&buf[..amt]);
                    println!("[RECV from {}] {}", src, msg);
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    // No data received; sleep briefly to avoid busy-wait
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                Err(e) => {
                    eprintln!("Receive error: {}", e);
                    break;
                }
            }
        }
    });

    // Read input lines from stdin
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        match socket.send_to(line.as_bytes(), target_addr) {
            Ok(bytes_sent) => println!("Sent {} bytes", bytes_sent),
            Err(e) => eprintln!("Failed to send: {}", e),
        }
    }

    Ok(())
}
