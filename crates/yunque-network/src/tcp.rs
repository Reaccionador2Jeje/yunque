//! TCP client and listener wrappers.

use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};

use crate::Result;

/// An established TCP connection.
#[derive(Debug)]
pub struct TcpClient {
    stream: TcpStream,
}

impl TcpClient {
    /// Connect to a socket address or any value accepted by Tokio's
    /// `ToSocketAddrs` implementation.
    pub async fn connect<A: tokio::net::ToSocketAddrs>(address: A) -> Result<Self> {
        Ok(Self {
            stream: TcpStream::connect(address).await?,
        })
    }

    /// Return the remote peer address.
    pub fn peer_addr(&self) -> Result<SocketAddr> {
        Ok(self.stream.peer_addr()?)
    }

    /// Return the local socket address.
    pub fn local_addr(&self) -> Result<SocketAddr> {
        Ok(self.stream.local_addr()?)
    }

    /// Borrow the underlying Tokio stream for async reads and writes.
    pub fn stream_mut(&mut self) -> &mut TcpStream {
        &mut self.stream
    }

    /// Consume this wrapper and return the Tokio stream.
    pub fn into_inner(self) -> TcpStream {
        self.stream
    }

    /// Wrap a stream accepted by a listener.
    pub(crate) fn from_stream(stream: TcpStream) -> Self {
        Self { stream }
    }
}

/// A TCP listener that accepts incoming connections.
#[derive(Debug)]
pub struct TcpServer {
    listener: TcpListener,
}

impl TcpServer {
    /// Bind a listener to the supplied address.
    pub async fn bind<A: tokio::net::ToSocketAddrs>(address: A) -> Result<Self> {
        Ok(Self {
            listener: TcpListener::bind(address).await?,
        })
    }

    /// Return the actual local address (useful with port zero).
    pub fn local_addr(&self) -> Result<SocketAddr> {
        Ok(self.listener.local_addr()?)
    }

    /// Accept the next incoming connection.
    pub async fn accept(&self) -> Result<(TcpClient, SocketAddr)> {
        let (stream, peer) = self.listener.accept().await?;
        Ok((TcpClient::from_stream(stream), peer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn listener_accepts_and_transfers_data() {
        let server = TcpServer::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();

        let task = tokio::spawn(async move {
            let (mut client, _) = server.accept().await.unwrap();
            let mut buffer = [0_u8; 4];
            client.stream_mut().read_exact(&mut buffer).await.unwrap();
            client.stream_mut().write_all(&buffer).await.unwrap();
        });

        let mut client = TcpClient::connect(address).await.unwrap();
        client.stream_mut().write_all(b"rust").await.unwrap();
        let mut response = [0_u8; 4];
        client.stream_mut().read_exact(&mut response).await.unwrap();

        assert_eq!(&response, b"rust");
        task.await.unwrap();
    }
}
