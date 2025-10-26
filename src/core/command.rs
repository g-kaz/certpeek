use crate::core::connection::load_cert;
use crate::core::certificate::Certificate;

pub fn check(domain: &str, port: &u16, json: bool) {
    println!("Checking certificate for {}:{}", domain, port);
    let x509_cert = load_cert(domain, port).unwrap();

    let cert = Certificate::new(domain, port, &x509_cert);

    if json {
        match serde_json::to_string_pretty(&cert) {
            Ok(json_string) => {
                println!("{}", json_string);
            }
            Err(e) => {
                eprintln!("Ошибка сериализации: {}", e);
            }
        }
    } else {
        println!("{}", cert)
    }
}