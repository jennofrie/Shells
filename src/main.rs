//! Shell-Zone — Multi-Protocol Reverse Shell Toolkit
//!
//! A cross-platform reverse shell generator and listener for authorized
//! penetration testing. Generates payloads for TCP, UDP, HTTP/S, and DNS
//! tunneling across Windows, Linux, and macOS targets.
//!
//! Author: Jennofrie Daguil
//! License: MIT
//! WARNING: For authorized security testing and educational purposes only.

mod shells;
mod encoder;
mod listener;
mod banner;

use clap::{Parser, Subcommand, ValueEnum};
use colored::Colorize;

/// Shell-Zone — Multi-Protocol Reverse Shell Toolkit
#[derive(Parser)]
#[command(
    name = "shell-zone",
    version = "1.0.0",
    author = "Jennofrie Daguil",
    about = "Multi-protocol reverse shell generator & listener for authorized penetration testing",
    long_about = None,
    after_help = "WARNING: This tool is for authorized security testing and educational purposes only.\nUnauthorized access to computer systems is illegal."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a reverse shell payload
    Generate {
        /// Target IP or hostname (attacker's listener address)
        #[arg(short = 'H', long)]
        host: String,

        /// Target port
        #[arg(short, long)]
        port: u16,

        /// Shell protocol type
        #[arg(short = 't', long, value_enum, default_value_t = ShellType::Tcp)]
        shell_type: ShellType,

        /// Target operating system
        #[arg(short, long, value_enum, default_value_t = TargetOS::Linux)]
        os: TargetOS,

        /// Output encoding format
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Raw)]
        format: OutputFormat,

        /// Shell language / runtime
        #[arg(short = 'l', long, value_enum, default_value_t = ShellLang::Bash)]
        lang: ShellLang,

        /// Obfuscate the payload
        #[arg(long, default_value_t = false)]
        obfuscate: bool,

        /// Write output to file instead of stdout
        #[arg(short = 'O', long)]
        output: Option<String>,
    },

    /// Start a reverse shell listener
    Listen {
        /// Address to bind to
        #[arg(short, long, default_value = "0.0.0.0")]
        bind: String,

        /// Port to listen on
        #[arg(short, long)]
        port: u16,

        /// Protocol to listen on
        #[arg(short = 't', long, value_enum, default_value_t = ListenerProto::Tcp)]
        proto: ListenerProto,
    },

    /// Encode or decode a payload
    Encode {
        /// Input payload (string or @file path)
        #[arg(short, long)]
        input: String,

        /// Encoding format
        #[arg(short, long, value_enum)]
        format: OutputFormat,

        /// Decode instead of encode
        #[arg(short, long, default_value_t = false)]
        decode: bool,

        /// Write output to file
        #[arg(short = 'O', long)]
        output: Option<String>,
    },

    /// List all available shell types and languages
    List,
}

#[derive(Clone, ValueEnum)]
pub enum ShellType {
    /// TCP reverse shell
    Tcp,
    /// UDP reverse shell
    Udp,
    /// HTTP/HTTPS reverse shell (polling)
    Http,
    /// DNS tunneling stub
    Dns,
}

#[derive(Clone, ValueEnum)]
pub enum TargetOS {
    Windows,
    Linux,
    Macos,
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    /// Raw plaintext
    Raw,
    /// Base64 encoded
    Base64,
    /// Hex encoded
    Hex,
    /// URL-encoded
    Url,
}

#[derive(Clone, ValueEnum)]
pub enum ShellLang {
    /// Bash one-liner
    Bash,
    /// Python reverse shell
    Python,
    /// PowerShell reverse shell
    Powershell,
    /// Perl reverse shell
    Perl,
    /// Ruby reverse shell
    Ruby,
    /// Netcat (nc) variants
    Netcat,
    /// PHP reverse shell
    Php,
    /// Lua reverse shell
    Lua,
    /// Rust source (compile on target)
    Rustlang,
}

#[derive(Clone, ValueEnum)]
pub enum ListenerProto {
    Tcp,
    Udp,
}

impl std::fmt::Display for ShellType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShellType::Tcp => write!(f, "TCP"),
            ShellType::Udp => write!(f, "UDP"),
            ShellType::Http => write!(f, "HTTP/S"),
            ShellType::Dns => write!(f, "DNS"),
        }
    }
}

impl std::fmt::Display for TargetOS {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TargetOS::Windows => write!(f, "Windows"),
            TargetOS::Linux => write!(f, "Linux"),
            TargetOS::Macos => write!(f, "macOS"),
        }
    }
}

impl std::fmt::Display for ShellLang {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShellLang::Bash => write!(f, "Bash"),
            ShellLang::Python => write!(f, "Python"),
            ShellLang::Powershell => write!(f, "PowerShell"),
            ShellLang::Perl => write!(f, "Perl"),
            ShellLang::Ruby => write!(f, "Ruby"),
            ShellLang::Netcat => write!(f, "Netcat"),
            ShellLang::Php => write!(f, "PHP"),
            ShellLang::Lua => write!(f, "Lua"),
            ShellLang::Rustlang => write!(f, "Rust"),
        }
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Raw => write!(f, "raw"),
            OutputFormat::Base64 => write!(f, "base64"),
            OutputFormat::Hex => write!(f, "hex"),
            OutputFormat::Url => write!(f, "url"),
        }
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate {
            host,
            port,
            shell_type,
            os,
            format,
            lang,
            obfuscate,
            output,
        } => {
            banner::print_banner();
            println!(
                "{} Generating {} {} reverse shell for {} -> {}:{}",
                "[*]".cyan(),
                lang,
                shell_type,
                os,
                host.bold(),
                port.to_string().bold()
            );
            println!(
                "{} Format: {} | Obfuscate: {}",
                "[*]".cyan(),
                format,
                if obfuscate { "yes" } else { "no" }
            );
            println!();

            let payload = shells::generate(&shell_type, &os, &lang, &host, port, obfuscate);

            let encoded = encoder::encode_payload(&payload, &format);

            if let Some(path) = output {
                match std::fs::write(&path, &encoded) {
                    Ok(_) => println!("{} Payload written to {}", "[+]".green(), path.bold()),
                    Err(e) => {
                        eprintln!("{} Failed to write file: {}", "[-]".red(), e);
                        std::process::exit(1);
                    }
                }
            } else {
                println!("{}", "--- PAYLOAD START ---".dimmed());
                println!("{}", encoded);
                println!("{}", "--- PAYLOAD END ---".dimmed());
            }

            println!();
            println!(
                "{} Payload size: {} bytes",
                "[*]".cyan(),
                encoded.len()
            );
        }

        Commands::Listen { bind, port, proto } => {
            banner::print_banner();
            let proto_str = match proto {
                ListenerProto::Tcp => "TCP",
                ListenerProto::Udp => "UDP",
            };
            println!(
                "{} Starting {} listener on {}:{}",
                "[*]".cyan(),
                proto_str,
                bind.bold(),
                port.to_string().bold()
            );

            match proto {
                ListenerProto::Tcp => listener::tcp_listener(&bind, port),
                ListenerProto::Udp => listener::udp_listener(&bind, port),
            }
        }

        Commands::Encode {
            input,
            format,
            decode,
            output,
        } => {
            let data = if input.starts_with('@') {
                let path = &input[1..];
                match std::fs::read_to_string(path) {
                    Ok(contents) => contents,
                    Err(e) => {
                        eprintln!("{} Failed to read file '{}': {}", "[-]".red(), path, e);
                        std::process::exit(1);
                    }
                }
            } else {
                input
            };

            let result = if decode {
                encoder::decode_payload(&data, &format)
            } else {
                encoder::encode_payload(&data, &format)
            };

            if let Some(path) = output {
                match std::fs::write(&path, &result) {
                    Ok(_) => println!("{} Output written to {}", "[+]".green(), path.bold()),
                    Err(e) => {
                        eprintln!("{} Failed to write file: {}", "[-]".red(), e);
                        std::process::exit(1);
                    }
                }
            } else {
                println!("{}", result);
            }
        }

        Commands::List => {
            banner::print_banner();
            print_shell_matrix();
        }
    }
}

fn print_shell_matrix() {
    println!("{}", "  Shell Types".bold().underline());
    println!();
    println!(
        "  {:<12} {:<50}",
        "TYPE".bold(),
        "DESCRIPTION".bold()
    );
    println!("  {}", "-".repeat(62));
    println!("  {:<12} Full duplex interactive shell over TCP", "tcp");
    println!("  {:<12} Connectionless shell over UDP", "udp");
    println!("  {:<12} HTTP/S polling-based reverse shell", "http");
    println!("  {:<12} DNS tunneling payload stub", "dns");
    println!();

    println!("{}", "  Languages".bold().underline());
    println!();
    println!(
        "  {:<12} {:<12} {:<12} {:<12}",
        "LANG".bold(),
        "WINDOWS".bold(),
        "LINUX".bold(),
        "MACOS".bold()
    );
    println!("  {}", "-".repeat(48));

    let langs = [
        ("bash", false, true, true),
        ("python", true, true, true),
        ("powershell", true, false, false),
        ("perl", false, true, true),
        ("ruby", false, true, true),
        ("netcat", false, true, true),
        ("php", true, true, true),
        ("lua", false, true, true),
        ("rustlang", true, true, true),
    ];

    for (name, win, lin, mac) in &langs {
        let w = if *win { "Y".green() } else { "-".dimmed() };
        let l = if *lin { "Y".green() } else { "-".dimmed() };
        let m = if *mac { "Y".green() } else { "-".dimmed() };
        println!("  {:<12} {:<12} {:<12} {:<12}", name, w, l, m);
    }
    println!();

    println!("{}", "  Output Formats".bold().underline());
    println!();
    println!("  raw        Plaintext (default)");
    println!("  base64     Base64 encoded");
    println!("  hex        Hexadecimal encoded");
    println!("  url        URL / percent encoded");
    println!();
}
