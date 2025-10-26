use std::fmt;

use openssl::{nid::Nid, x509::X509};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Certificate {
    host: String,
    port: u16,
    subject_cn: Option<String>,
    issuer_cn: Option<String>,
    not_before: String,
    not_after: String,
    san: Vec<String>,
}

impl Certificate {
    pub fn new(domain: &str, port: &u16, cert: &X509) -> Self {
        let mut san: Vec<String> = Vec::new();
        if let Some(gen_names) = cert.subject_alt_names() {
            for gen_name in gen_names {
                if let Some(dns) = gen_name.dnsname() {
                    san.push(dns.to_string());
                }
            }
        }

        Certificate {
            host: domain.to_owned(),
            port: *port,
            subject_cn: cert.subject_name().entries_by_nid(Nid::COMMONNAME)
                            .next()
                            .and_then(|e| e.data().as_utf8().ok().map(|s| s.to_string())),
            issuer_cn: cert.issuer_name().entries_by_nid(Nid::COMMONNAME)
                           .next()
                           .and_then(|e| e.data().as_utf8().ok().map(|s| s.to_string())),
            not_before: cert.not_before().to_string(),
            not_after: cert.not_after().to_string(),
            san: san
        }
    }
}

impl fmt::Display for Certificate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Сертификат для {}:{}", self.host, self.port)?;
        
        writeln!(
            f,
            "  Субъект (Common Name): {}",
            self.subject_cn.as_deref().unwrap_or("Неизвестен")
        )?;
        writeln!(
            f,
            "  Издатель (Common Name): {}",
            self.issuer_cn.as_deref().unwrap_or("Неизвестен")
        )?;

        writeln!(f, "  Действителен с: {}", self.not_before)?;
        writeln!(f, "  Действителен до: {}", self.not_after)?;

        if !self.san.is_empty() {
            writeln!(f, "  Альтернативные имена (SAN):")?;
            for name in &self.san {
                writeln!(f, "    - {}", name)?;
            }
        } else {
            writeln!(f, "  Альтернативные имена (SAN): Нет")?;
        }

        Ok(())
    }
}