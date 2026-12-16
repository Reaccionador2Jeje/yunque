use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use yunque_network::{dns, http::HttpClient, tcp::TcpClient, tcp::TcpServer};

#[derive(Debug, Parser)]
#[command(
    name = "yunque",
    version,
    about = "AtDev systems and networking toolkit"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Networking commands.
    Network {
        #[command(subcommand)]
        command: NetworkCommands,
    },
    /// Display basic host information.
    System {
        #[command(subcommand)]
        command: SystemCommands,
    },
    /// Run basic environment checks.
    Doctor,
}

#[derive(Debug, Subcommand)]
enum NetworkCommands {
    /// Resolve a hostname using the system DNS resolver.
    Dns {
        host: String,
        /// Port included in the returned socket addresses.
        #[arg(long, default_value_t = 0)]
        port: u16,
    },
    /// Test whether a TCP endpoint accepts connections.
    Check {
        /// Endpoint in host:port form.
        address: String,
    },
    /// Fetch an HTTP or HTTPS URL and print its response.
    Get {
        url: String,
    },
    /// Start a local TCP echo server.
    Serve {
        /// Address to bind. Defaults to loopback for safety.
        #[arg(long, default_value = "127.0.0.1:7878")]
        bind: SocketAddr,
    },
    /// Show the networking capabilities included in this build.
    Status,
}

#[derive(Debug, Subcommand)]
enum SystemCommands {
    /// Show operating system, architecture and logical CPU count.
    Info,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Network { command } => match command {
            NetworkCommands::Dns { host, port } => {
                let addresses = dns::resolve(&host, port).await?;
                println!("DNS results for {host}:");
                for address in addresses {
                    println!("  {address}");
                }
            }
            NetworkCommands::Check { address } => {
                let client = TcpClient::connect(address.as_str()).await?;
                println!("TCP connection successful");
                println!("  local:  {}", client.local_addr()?);
                println!("  remote: {}", client.peer_addr()?);
            }
            NetworkCommands::Get { url } => {
                let client = HttpClient::new()?;
                let response = client.get(&url).await?;
                println!("HTTP status: {}", response.status);
                if let Some(content_type) = response.content_type {
                    println!("Content-Type: {content_type}");
                }
                println!("{}", String::from_utf8_lossy(&response.body));
            }
            NetworkCommands::Serve { bind } => {
                let server = TcpServer::bind(bind).await?;
                println!(
                    "YUNQUE TCP echo server listening on {}",
                    server.local_addr()?
                );
                println!("Press Ctrl+C to stop.");
                loop {
                    tokio::select! {
                        result = server.accept() => {
                            let (client, peer) = result?;
                            println!("accepted {peer}");
                            tokio::spawn(async move {
                                let mut stream = client.into_inner();
                                let mut buffer = [0_u8; 8192];
                                loop {
                                    match stream.read(&mut buffer).await {
                                        Ok(0) => break,
                                        Ok(length) => {
                                            if stream.write_all(&buffer[..length]).await.is_err() {
                                                break;
                                            }
                                        }
                                        Err(_) => break,
                                    }
                                }
                            });
                        }
                        _ = tokio::signal::ctrl_c() => {
                            println!("stopping echo server");
                            break;
                        }
                    }
                }
            }
            NetworkCommands::Status => {
                println!("YUNQUE networking capabilities");
                println!("  TCP: available");
                println!("  UDP: available");
                println!("  DNS: system resolver");
                println!("  HTTP: available");
                println!("  HTTPS: rustls-backed; certificate validation enabled");
                println!("  WebSocket/proxy: planned");
                println!("  async runtime: Tokio");
            }
        },
        Commands::System { command } => match command {
            SystemCommands::Info => {
                let info = yunque_system::SystemInfo::collect();
                println!("YUNQUE system information");
                println!("  operating system: {}", info.operating_system);
                println!("  architecture:     {}", info.architecture);
                match info.logical_cpus {
                    Some(count) => println!("  logical CPUs:     {count}"),
                    None => println!("  logical CPUs:     unavailable"),
                }
            }
        },
        Commands::Doctor => {
            let info = yunque_system::SystemInfo::collect();
            println!(
                "  platform: {} / {}",
                info.operating_system, info.architecture
            );
            println!("YUNQUE environment check");
            println!("  async runtime: Tokio");
            println!("  TCP/UDP/DNS/HTTP(S): compiled in");
            println!("  status: ready");
        }
    }

    Ok(())
}
