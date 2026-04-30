//! Reverse shell listeners — catch incoming TCP or UDP connections.

use colored::Colorize;
use std::io::{self, BufRead, Read, Write};
use std::net::{TcpListener, UdpSocket};

/// Start a TCP listener that accepts one connection and provides an
/// interactive shell session. Reads from the remote and writes stdin
/// commands back.
pub fn tcp_listener(bind: &str, port: u16) {
    let addr = format!("{}:{}", bind, port);

    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("{} Failed to bind on {}: {}", "[-]".red(), addr, e);
            std::process::exit(1);
        }
    };

    println!(
        "{} Listening on {} (TCP)...",
        "[*]".cyan(),
        addr.bold()
    );
    println!(
        "{} Waiting for incoming connection... (Ctrl+C to abort)\n",
        "[*]".cyan()
    );

    let (mut stream, peer) = match listener.accept() {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{} Accept failed: {}", "[-]".red(), e);
            std::process::exit(1);
        }
    };

    println!(
        "{} Connection received from {}",
        "[+]".green(),
        peer.to_string().bold()
    );
    println!(
        "{} Interactive session — type commands below. Ctrl+C to exit.\n",
        "[*]".cyan()
    );

    // Clone stream for the reader thread
    let mut reader_stream = match stream.try_clone() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{} Failed to clone stream: {}", "[-]".red(), e);
            std::process::exit(1);
        }
    };

    // Spawn a thread to read from the remote and print to stdout
    let reader_handle = std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match reader_stream.read(&mut buf) {
                Ok(0) => {
                    eprintln!("\n{} Connection closed by remote.", "[!]".yellow());
                    std::process::exit(0);
                }
                Ok(n) => {
                    let text = String::from_utf8_lossy(&buf[..n]);
                    print!("{}", text);
                    io::stdout().flush().ok();
                }
                Err(e) => {
                    eprintln!("\n{} Read error: {}", "[-]".red(), e);
                    std::process::exit(1);
                }
            }
        }
    });

    // Main thread: read stdin and send to remote
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        match line {
            Ok(cmd) => {
                let cmd = cmd + "\n";
                if let Err(e) = stream.write_all(cmd.as_bytes()) {
                    eprintln!("{} Write error: {}", "[-]".red(), e);
                    break;
                }
                stream.flush().ok();
            }
            Err(e) => {
                eprintln!("{} Stdin error: {}", "[-]".red(), e);
                break;
            }
        }
    }

    drop(stream);
    reader_handle.join().ok();
}

/// Start a UDP listener that receives datagrams and prints them.
/// Sends stdin lines back to the last-seen peer address.
pub fn udp_listener(bind: &str, port: u16) {
    let addr = format!("{}:{}", bind, port);

    let socket = match UdpSocket::bind(&addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{} Failed to bind on {}: {}", "[-]".red(), addr, e);
            std::process::exit(1);
        }
    };

    println!(
        "{} Listening on {} (UDP)...",
        "[*]".cyan(),
        addr.bold()
    );
    println!(
        "{} Waiting for incoming data... (Ctrl+C to abort)\n",
        "[*]".cyan()
    );

    let recv_socket = match socket.try_clone() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{} Failed to clone socket: {}", "[-]".red(), e);
            std::process::exit(1);
        }
    };

    // Shared peer address (last seen)
    use std::sync::{Arc, Mutex};
    let peer = Arc::new(Mutex::new(None::<std::net::SocketAddr>));
    let peer_clone = Arc::clone(&peer);

    // Receiver thread
    let _recv_handle = std::thread::spawn(move || {
        let mut buf = [0u8; 65535];
        loop {
            match recv_socket.recv_from(&mut buf) {
                Ok((n, src)) => {
                    {
                        let mut p = peer_clone.lock().unwrap();
                        if p.is_none() {
                            println!(
                                "{} Received data from {}",
                                "[+]".green(),
                                src.to_string().bold()
                            );
                        }
                        *p = Some(src);
                    }
                    let text = String::from_utf8_lossy(&buf[..n]);
                    print!("{}", text);
                    io::stdout().flush().ok();
                }
                Err(e) => {
                    eprintln!("{} Receive error: {}", "[-]".red(), e);
                    break;
                }
            }
        }
    });

    // Sender: read stdin, send to last-known peer
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        match line {
            Ok(cmd) => {
                let cmd = cmd + "\n";
                let target = { peer.lock().unwrap().clone() };
                if let Some(addr) = target {
                    if let Err(e) = socket.send_to(cmd.as_bytes(), addr) {
                        eprintln!("{} Send error: {}", "[-]".red(), e);
                    }
                } else {
                    eprintln!(
                        "{} No peer connected yet — waiting for first datagram",
                        "[!]".yellow()
                    );
                }
            }
            Err(e) => {
                eprintln!("{} Stdin error: {}", "[-]".red(), e);
                break;
            }
        }
    }
}
