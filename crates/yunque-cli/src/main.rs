use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use yunque_backend::BackendApp;
use yunque_network::{
    dns,
    http::HttpClient,
    service::{development_router, HttpServer, NetworkMetrics},
    tcp::{TcpClient, TcpServer},
};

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
    /// Run a YUNQUE HTTP backend.
    Backend {
        #[command(subcommand)]
        command: BackendCommands,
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
enum BackendCommands {
    /// Start the self-hosted Tokio/Axum backend runtime.
    Start {
        /// Bind address. Defaults to loopback; expose publicly only behind suitable network controls.
        #[arg(long, default_value = "127.0.0.1:8080")]
        bind: SocketAddr,
    },
    /// Describe available backend execution modes.
    Info,
}

#[derive(Debug, Subcommand)]
enum NetworkCommands {
    /// Resolve a hostname using the system DNS resolver.
    Dns {
        host: String,
        #[arg(long, default_value_t = 0)]
        port: u16,
    },
    /// Test whether a TCP endpoint accepts connections.
    Check {
        address: String,
    },
    /// Fetch an HTTP or HTTPS URL and print its response.
    Get {
        url: String,
        #[arg(long)]
        proxy: Option<String>,
    },
    /// Start a local TCP echo server.
    Serve {
        #[arg(long, default_value = "127.0.0.1:7878")]
        bind: SocketAddr,
    },
    /// Start a basic HTTP service.
    ServeHttp {
        #[arg(long, default_value = "127.0.0.1:8080")]
        bind: SocketAddr,
    },
    /// Show networking capabilities.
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
        Commands::Backend { command } => match command {
            BackendCommands::Start { bind } => {
                let router = BackendApp::new().into_router();
                let server = HttpServer::bind(bind).await?;
                let address = server.local_addr()?;
                println!("YUNQUE Backend listening on http://{address}");
                println!("  GET /health  health check");
                println!("  GET /ws      WebSocket echo");
                println!("  GET /metrics request counters");
                println!("Press Ctrl+C to stop.");
                server
                    .serve_with_shutdown(router, async {
                        let _ = tokio::signal::ctrl_c().await;
                    })
                    .await?;
            }
            BackendCommands::Info => {
                println!("YUNQUE Backend execution modes");
                println!("  self-hosted: Tokio + Axum HTTP server");
                println!("  embedded:    exportable Axum application router");
                println!("  functions:   route handlers run inside the host runtime");
                println!("  scale-to-zero / autoscaling: requires an external provider");
            }
        },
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
            NetworkCommands::Get { url, proxy } => {
                let client = match proxy {
                    Some(proxy_url) => HttpClient::with_proxy(&proxy_url)?,
                    None => HttpClient::new()?,
                };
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
            NetworkCommands::ServeHttp { bind } => {
                let metrics = NetworkMetrics::default();
                let app = development_router(metrics.clone());
                let server = HttpServer::bind(bind).await?;
                let address = server.local_addr()?;
                println!("YUNQUE HTTP service listening on http://{address}");
                println!("  GET /health  health check");
                println!("  GET /ws      WebSocket echo");
                println!("  GET /metrics request counters");
                server
                    .serve_with_shutdown(app, async {
                        let _ = tokio::signal::ctrl_c().await;
                    })
                    .await?;
                let snapshot = metrics.snapshot();
                println!("Requests served: {}", snapshot.requests_total);
                println!("Server errors: {}", snapshot.server_errors_total);
            }
            NetworkCommands::Status => {
                println!("YUNQUE networking capabilities");
                println!("  TCP, UDP, DNS: available");
                println!("  HTTP(S) client/server: available");
                println!("  HTTPS certificate validation: enabled");
                println!("  WebSocket, outbound proxy, request metrics: available");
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
            println!("  HTTP server/WebSocket/proxy/metrics: compiled in");
            println!("  backend app runtime: compiled in");
            println!("  status: ready");
        }
    }
    Ok(())
}
