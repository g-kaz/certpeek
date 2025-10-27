use std::net::{TcpStream, ToSocketAddrs, SocketAddr};
use std::time::{Duration};
use log::{debug, error};
use openssl::ssl::{SslConnector, SslMethod, SslVerifyMode};
use openssl::x509::X509;

pub fn load_cert(domain: &str, port: &u16) -> Option<X509> {
    let addr = format!("{}:{}", domain, port);
    let duration = Duration::from_secs(5);

    let sock_addr = resolve_adress(&addr)?;

    let stream = TcpStream::connect_timeout(&sock_addr, duration);
    
    match stream {
        Ok(tcp_stream) => {
            debug!("ТСР соединение установлено!");
            ssl_connect(&tcp_stream, domain)
        }
        Err(e) => {
            error!("Ошибка установления ТСР соединения: {}", e);
            None
        }
    }
    

}

fn resolve_adress(addr: &str) -> Option<SocketAddr> {
    let result = addr.to_socket_addrs();
    match result {
        Ok(mut iter_sock) => {
            let sock_addr = iter_sock.next()?;
            debug!("Адрес после разрешения имени: {}", &sock_addr);
            Some(sock_addr)
        }
        Err(e) => {
            error!("При разрешении имени произошла ошибка: {}", e);
            None
        }
    }
}

fn ssl_connect(tcp_stream: &TcpStream, domain: &str) -> Option<X509> {
    let tls_method = SslMethod::tls_client();
    
    let mut conn_builder = SslConnector::builder(tls_method).ok()?;
    conn_builder.set_verify(SslVerifyMode::PEER);
    let ssl_conn = conn_builder.build();

    let ssl_stream = ssl_conn.connect(domain, tcp_stream).ok()?;

    ssl_stream.ssl().peer_certificate()
}