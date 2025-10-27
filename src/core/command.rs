use log::{debug, error};

use crate::core::connection::load_cert;
use crate::core::certificate::Certificate;

pub fn view(domain: &str, port: &u16, json: bool) {
    debug!("Отображение информации сертификата для {}:{}", domain, port);
    let x509_cert = load_cert(domain, port).unwrap();

    let cert = Certificate::new(domain, port, &x509_cert);

    if json {
        match serde_json::to_string_pretty(&cert) {
            Ok(json_string) => {
                println!("{}", json_string);
            }
            Err(e) => {
                error!("Ошибка сериализации: {}", e);
            }
        }
    } else {
        println!("{}", cert)
    }
}