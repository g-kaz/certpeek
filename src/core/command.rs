use std::path::PathBuf;

use log::{debug};

use crate::core::connection::load_cert;
use crate::core::certificate::Certificate;

pub fn view(domain: &str, port: &u16, json: bool) {
    debug!("Отображение информации сертификата для {}:{}", domain, port);
    let x509_cert = load_cert(domain, port).unwrap();

    let cert = Certificate::new(&x509_cert);

    cert.print(json);
}

pub fn file(filename: &PathBuf, json: bool) {
    debug!("Отображение информации сертификата по пути {:?}", filename);
    let cert = Certificate::from_pem(filename);

    cert.print(json);
}