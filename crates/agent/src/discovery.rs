//! Lets the phone find the PC by itself.
//!
//! The Android app shouts a question into the local network (a UDP broadcast);
//! every StreamPhone agent with Wi-Fi switched on answers with its name and
//! port, and the app lists them. Finding the PC gives a phone nothing else: it
//! still has to be paired, or allowed by the person at the PC.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use serde_json::json;
use tokio::net::UdpSocket;

use crate::App;

/// What the app sends; anything else is ignored.
const QUESTION: &[u8] = b"StreamPhone?";

/// The PC's name as shown in the phone's list.
pub fn computer_name() -> String {
    sysinfo::System::host_name().filter(|name| !name.trim().is_empty()).unwrap_or_else(|| "Computer".to_owned())
}

/// Only devices on the local network (and this PC itself) get an answer.
fn local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback(),
        IpAddr::V6(_) => false,
    }
}

pub async fn run(app: Arc<App>) {
    // Broadcasts arrive on the wildcard address only; the answer itself goes
    // to private addresses alone, and only while Wi-Fi is switched on.
    let socket = match UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, app.port))).await {
        Ok(socket) => socket,
        Err(err) => {
            tracing::warn!("phones will not find this PC by themselves: {err}");
            return;
        }
    };
    let answer = json!({
        "streamphone": 1,
        "name": computer_name(),
        "port": app.port,
        "version": env!("CARGO_PKG_VERSION"),
        "tls": app.tls.is_some(),
        "fp": app.tls.as_ref().map(|t| t.fingerprint.as_str()),
    })
    .to_string();
    let mut buffer = [0u8; 64];
    loop {
        let Ok((length, from)) = socket.recv_from(&mut buffer).await else {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            continue;
        };
        if &buffer[..length] != QUESTION || !local(from.ip()) || !app.config.read().unwrap().wireless() {
            continue;
        }
        let _ = socket.send_to(answer.as_bytes(), from).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_local_network_gets_an_answer() {
        assert!(local("192.168.0.20".parse().unwrap()));
        assert!(local("10.1.2.3".parse().unwrap()));
        assert!(local("127.0.0.1".parse().unwrap()));
        assert!(!local("8.8.8.8".parse().unwrap()));
        assert!(!local("::1".parse().unwrap()));
        assert!(!computer_name().is_empty());
    }
}
