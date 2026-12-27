//! Authenticated TLS for Wi-Fi connections.
//!
//! Generates and persists a local self-signed X.509 certificate in the config
//! directory covering `localhost` and the PC's private LAN IPv4 addresses, and
//! exposes its SHA-256 fingerprint for QR pairing & Android certificate pinning.

use std::net::SocketAddr;
use std::path::Path;

#[cfg(feature = "https")]
use std::sync::Arc;

#[cfg(feature = "https")]
use sha2::{Digest, Sha256};

#[cfg(feature = "https")]
pub struct TlsIdentity {
    pub acceptor: tokio_rustls::TlsAcceptor,
    /// Colon-free lowercase SHA-256 hex digest of the DER certificate.
    pub fingerprint: String,
}

#[cfg(not(feature = "https"))]
pub struct TlsIdentity {
    pub fingerprint: String,
}

#[cfg(feature = "https")]
pub fn load_or_create(config_dir: &Path) -> Option<TlsIdentity> {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    let _ = rustls::crypto::ring::default_provider().install_default();

    let cert_path = config_dir.join("tls-cert.pem");
    let key_path = config_dir.join("tls-key.pem");

    let (cert_der, key_der) = match read_existing(&cert_path, &key_path) {
        Some(pair) => pair,
        None => {
            let mut sans = vec!["localhost".to_owned(), "127.0.0.1".to_owned()];
            for ip in crate::pairing::lan_ips() {
                sans.push(ip.to_string());
            }
            let certified = rcgen::generate_simple_self_signed(sans).ok()?;
            let cert_pem = certified.cert.pem();
            let key_pem = certified.key_pair.serialize_pem();
            let _ = std::fs::create_dir_all(config_dir);
            let _ = std::fs::write(&cert_path, &cert_pem);
            let _ = std::fs::write(&key_path, &key_pem);
            let cert_der = certified.cert.der().to_vec();
            let key_der = certified.key_pair.serialize_der();
            (cert_der, key_der)
        }
    };

    let digest = Sha256::digest(&cert_der);
    let fingerprint: String = digest.iter().map(|b| format!("{b:02x}")).collect();

    let certs = vec![CertificateDer::from(cert_der)];
    let key = PrivateKeyDer::try_from(key_der).ok()?;
    let config = rustls::ServerConfig::builder().with_no_client_auth().with_single_cert(certs, key).ok()?;
    Some(TlsIdentity {
        acceptor: tokio_rustls::TlsAcceptor::from(Arc::new(config)),
        fingerprint,
    })
}

#[cfg(feature = "https")]
fn read_existing(cert_path: &Path, key_path: &Path) -> Option<(Vec<u8>, Vec<u8>)> {
    let cert_pem = std::fs::read_to_string(cert_path).ok()?;
    let key_pem = std::fs::read_to_string(key_path).ok()?;
    let cert = pem_to_der(&cert_pem, "CERTIFICATE")?;
    let key = pem_to_der(&key_pem, "PRIVATE KEY")?;
    Some((cert, key))
}

#[cfg(feature = "https")]
fn pem_to_der(pem: &str, label: &str) -> Option<Vec<u8>> {
    let begin = format!("-----BEGIN {label}-----");
    let end = format!("-----END {label}-----");
    let start = pem.find(&begin)? + begin.len();
    let stop = pem[start..].find(&end)?;
    let b64: String = pem[start..start + stop].chars().filter(|c| !c.is_whitespace()).collect();
    base64_decode(&b64)
}

#[cfg(feature = "https")]
fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

#[cfg(not(feature = "https"))]
pub fn load_or_create(_config_dir: &Path) -> Option<TlsIdentity> {
    None
}

/// An `axum::serve::Listener` that upgrades accepted TCP sockets with TLS.
#[cfg(feature = "https")]
pub struct TlsListener {
    listener: tokio::net::TcpListener,
    acceptor: tokio_rustls::TlsAcceptor,
}

#[cfg(feature = "https")]
impl TlsListener {
    pub fn new(listener: tokio::net::TcpListener, acceptor: tokio_rustls::TlsAcceptor) -> Self {
        Self { listener, acceptor }
    }
}

#[cfg(feature = "https")]
impl axum::serve::Listener for TlsListener {
    type Io = tokio_rustls::server::TlsStream<tokio::net::TcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            let (tcp, addr) = match self.listener.accept().await {
                Ok(pair) => pair,
                Err(err) => {
                    tracing::debug!("tls accept tcp error: {err}");
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                    continue;
                }
            };
            match tokio::time::timeout(std::time::Duration::from_secs(5), self.acceptor.accept(tcp)).await {
                Ok(Ok(tls)) => return (tls, addr),
                Ok(Err(err)) => {
                    tracing::debug!("tls handshake failed from {addr}: {err}");
                }
                Err(_) => {
                    tracing::debug!("tls handshake timed out from {addr}");
                }
            }
        }
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}

/// Serves an Axum `Router` over `TlsListener` while injecting `ConnectInfo<SocketAddr>`.
#[cfg(feature = "https")]
pub async fn serve(listener: TlsListener, router: axum::Router) -> std::io::Result<()> {
    struct MakeSvc(axum::Router);

    impl<'a> tower_service::Service<axum::serve::IncomingStream<'a, TlsListener>> for MakeSvc {
        type Response = axum::Router;
        type Error = std::convert::Infallible;
        type Future = std::future::Ready<Result<Self::Response, Self::Error>>;

        fn poll_ready(&mut self, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }

        fn call(&mut self, stream: axum::serve::IncomingStream<'a, TlsListener>) -> Self::Future {
            let addr = *stream.remote_addr();
            let svc = self.0.clone().layer(axum::Extension(axum::extract::ConnectInfo(addr)));
            std::future::ready(Ok(svc))
        }
    }

    axum::serve(listener, MakeSvc(router)).await
}
