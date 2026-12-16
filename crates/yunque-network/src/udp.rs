//! UDP socket wrapper.

use std::net::SocketAddr;
use tokio::net::UdpSocket;

use crate::Result;

/// A bound UDP socket.
#[derive(Debug)]
pub struct UdpEndpoint {
    socket: UdpSocket,
}

impl UdpEndpoint {
    /// Bind a UDP socket to an address.
    pub async fn bind<A: tokio::net::ToSocketAddrs>(address: A) -> Result<Self> {
        Ok(Self {
            socket: UdpSocket::bind(address).await?,
        })
    }

    /// Return the bound local address.
    pub fn local_addr(&self) -> Result<SocketAddr> {
        Ok(self.socket.local_addr()?)
    }

    /// Send one datagram.
    pub async fn send_to(&self, data: &[u8], target: SocketAddr) -> Result<usize> {
        Ok(self.socket.send_to(data, target).await?)
    }

    /// Receive one datagram and return its byte count and sender.
    pub async fn recv_from(&self, buffer: &mut [u8]) -> Result<(usize, SocketAddr)> {
        Ok(self.socket.recv_from(buffer).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sends_and_receives_datagrams() {
        let receiver = UdpEndpoint::bind("127.0.0.1:0").await.unwrap();
        let sender = UdpEndpoint::bind("127.0.0.1:0").await.unwrap();
        let target = receiver.local_addr().unwrap();

        sender.send_to(b"yunque", target).await.unwrap();
        let mut buffer = [0_u8; 16];
        let (length, _) = receiver.recv_from(&mut buffer).await.unwrap();

        assert_eq!(&buffer[..length], b"yunque");
    }
}
