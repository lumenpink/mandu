//! Storage Mocambo via WebDAV (#57): implementação de [`Storage`] sobre o
//! `/dav` do Mocambo, servindo todos os editores da casca de uma vez.
//!
//! Servidor real (verificado no código do Mocambo em 2026-12-12):
//! `dav-server` 0.11 sobre `LocalFs` no espaço da identidade; identidade por
//! `Authorization: Bearer <token de serviço>` (escopo `rw`); GET/HEAD/PUT
//! devolvem `ETag` e o PUT avalia `If-Match`/`If-None-Match`, respondendo
//! 412 sem gravar quando a condição falha. É isso que fecha a janela TOCTOU
//! registrada na spec #55: o storage guarda o último ETag visto por caminho
//! e grava condicional; 412 vira `io::ErrorKind::AlreadyExists`, o sinal que
//! a casca transforma em cópia de conflito. O hash base SHA-256 da
//! [`crate::shell::DocumentSession`] continua sendo a regra de conflito; o
//! ETag é só a trava da janela final entre reler e gravar.
//!
//! Autenticação: o token nunca mora em arquivo de configuração nem no
//! código. A seção `[mocambo]` guarda URL, raiz e o *nome* da variável de
//! ambiente do token (padrão `MANDU_MOCAMBO_TOKEN`); ver
//! [`crate::config::MocamboConfig`]. Offline é erro claro com o buffer do
//! editor intacto — sem cache nem fila silenciosa neste marco.
//!
//! Caminhos da trait são relativos à raiz configurada (`root`): `nota.md`
//! com raiz `Drive/Notas` vira `/dav/Drive/Notas/nota.md`. Caminho absoluto
//! ou com `..` é recusado localmente, sem rede.

use crate::config::ManduConfig;
use crate::shell::Storage;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

/// Variável de ambiente padrão do token de serviço do Mocambo.
pub const DEFAULT_TOKEN_ENV: &str = "MANDU_MOCAMBO_TOKEN";
/// Timeout global padrão por requisição, em segundos.
pub const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// O que o storage sabe do destino, para a escrita condicional.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Known {
    /// Último ETag visto (GET/HEAD/PUT).
    ETag(String),
    /// Ausência confirmada (404).
    Absent,
}

/// Storage do depósito Mocambo via WebDAV.
pub struct MocamboStorage {
    base_url: String,
    root: String,
    token: String,
    agent: ureq::Agent,
    known: RefCell<HashMap<String, Known>>,
}

impl std::fmt::Debug for MocamboStorage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MocamboStorage")
            .field("base_url", &self.base_url)
            .field("root", &self.root)
            .field("token", &"<redigido>")
            .finish_non_exhaustive()
    }
}

impl MocamboStorage {
    /// Construtor direto. `base_url` é a base da instância, sem `/dav`
    /// (ex. `https://mocambo.lohn.in`); `root` é o prefixo dentro do espaço
    /// da identidade (vazio = raiz do espaço).
    ///
    /// # Errors
    /// `InvalidInput` se a URL não for `http(s)://...` ou o token estiver
    /// vazio.
    pub fn new(base_url: &str, root: &str, token: &str) -> io::Result<Self> {
        Self::with_timeout(
            base_url,
            root,
            token,
            Duration::from_secs(DEFAULT_TIMEOUT_SECS),
        )
    }

    /// Como [`Self::new`], com timeout global explícito.
    ///
    /// # Errors
    /// Idem [`Self::new`].
    pub fn with_timeout(
        base_url: &str,
        root: &str,
        token: &str,
        timeout: Duration,
    ) -> io::Result<Self> {
        let base_url = base_url.trim().trim_end_matches('/').to_string();
        if !(base_url.starts_with("https://") || base_url.starts_with("http://")) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("URL do Mocambo inválida (esperado http(s)://...): {base_url}"),
            ));
        }
        if token.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "token de serviço do Mocambo vazio",
            ));
        }
        let mut config = ureq::config::Config::builder()
            .timeout_global(Some(timeout))
            // Redirect não é seguido: atrás do Authelia ele é sintoma de
            // token ausente/recusado, e seguir carregaria o Authorization
            // para outro host. 3xx vira erro claro.
            .max_redirects(0)
            .http_status_as_error(false)
            .tls_config(
                ureq::tls::TlsConfig::builder()
                    .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                    .build(),
            );
        if is_loopback_url(&base_url) {
            // Instância local de desenvolvimento/teste não passa por proxy
            // de ambiente.
            config = config.proxy(None);
        }
        Ok(Self {
            base_url,
            root: root.trim().trim_matches('/').to_string(),
            token: token.to_string(),
            agent: ureq::Agent::new_with_config(config.build()),
            known: RefCell::new(HashMap::new()),
        })
    }

    /// Constrói a partir da seção `[mocambo]` da configuração, lendo o token
    /// da variável de ambiente nomeada. `MANDU_MOCAMBO_URL` e
    /// `MANDU_MOCAMBO_ROOT` sobrescrevem o arquivo.
    ///
    /// # Errors
    /// Erro claro nomeando o que falta: URL não configurada ou variável do
    /// token ausente/vazia.
    pub fn from_config(config: &ManduConfig) -> io::Result<Self> {
        let url = env_non_empty("MANDU_MOCAMBO_URL")
            .or_else(|| config.mocambo.url.clone())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Mocambo sem URL: configure [mocambo] url no config.toml \
                     ou a variável MANDU_MOCAMBO_URL",
                )
            })?;
        let root = env_non_empty("MANDU_MOCAMBO_ROOT")
            .or_else(|| config.mocambo.root.clone())
            .unwrap_or_default();
        let token_env = config
            .mocambo
            .token_env
            .clone()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_TOKEN_ENV.to_string());
        let token = env_non_empty(&token_env).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "token do Mocambo ausente: defina a variável de ambiente {token_env} \
                     com o token de serviço (escopo rw)"
                ),
            )
        })?;
        let timeout = Duration::from_secs(
            config
                .mocambo
                .timeout_secs
                .filter(|secs| *secs > 0)
                .unwrap_or(DEFAULT_TIMEOUT_SECS),
        );
        Self::with_timeout(&url, &root, &token, timeout)
    }

    /// Constrói só do ambiente (`MANDU_MOCAMBO_URL`, `MANDU_MOCAMBO_ROOT`,
    /// `MANDU_MOCAMBO_TOKEN`), sem arquivo de configuração.
    ///
    /// # Errors
    /// Idem [`Self::from_config`].
    pub fn from_env() -> io::Result<Self> {
        Self::from_config(&ManduConfig::default())
    }

    /// URL WebDAV do caminho relativo à raiz, com segmentos percent-encoded.
    fn url_for(&self, path: &Path) -> io::Result<String> {
        let mut segments: Vec<String> = Vec::new();
        if !self.root.is_empty() {
            segments.extend(
                self.root
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string),
            );
        }
        for component in path.components() {
            match component {
                Component::Normal(part) => {
                    segments.push(part.to_string_lossy().into_owned());
                }
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "caminho fora da raiz do Mocambo (use caminho relativo): {}",
                            path.display()
                        ),
                    ));
                }
            }
        }
        if segments.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "caminho vazio no Mocambo",
            ));
        }
        let encoded: Vec<String> = segments.iter().map(|s| percent_encode(s)).collect();
        Ok(format!("{}/dav/{}", self.base_url, encoded.join("/")))
    }

    fn remember(&self, url: &str, known: Known) {
        self.known.borrow_mut().insert(url.to_string(), known);
    }

    fn forget(&self, url: &str) {
        self.known.borrow_mut().remove(url);
    }

    /// Erro de status HTTP com mensagem clara e sem segredo.
    fn status_error(&self, status: u16, path: &Path) -> io::Error {
        let display = path.display();
        match status {
            401 | 403 => io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "Mocambo recusou o acesso a {display} (HTTP {status}): \
                     confira o token de serviço e o escopo rw"
                ),
            ),
            404 => io::Error::new(
                io::ErrorKind::NotFound,
                format!("não encontrado no Mocambo: {display}"),
            ),
            409 => io::Error::other(format!(
                "Mocambo recusou gravar {display} (HTTP 409): \
                 o diretório pai não existe no depósito"
            )),
            412 => io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("o destino mudou no Mocambo entre a leitura e a escrita: {display}"),
            ),
            _ => io::Error::other(format!("Mocambo respondeu HTTP {status} para {display}")),
        }
    }

    fn transport_error(&self, error: &ureq::Error, path: &Path) -> io::Error {
        io::Error::other(format!(
            "Mocambo inacessível em {} para {} (offline?): {error}",
            self.base_url,
            path.display()
        ))
    }
}

impl Storage for MocamboStorage {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let url = self.url_for(path)?;
        let mut response = self
            .agent
            .get(&url)
            .header("Authorization", &format!("Bearer {}", self.token))
            .call()
            .map_err(|e| self.transport_error(&e, path))?;
        let status = response.status().as_u16();
        match status {
            200 => {
                if let Some(etag) = header_str(response.headers(), "etag") {
                    self.remember(&url, Known::ETag(etag));
                } else {
                    self.forget(&url);
                }
                response
                    .body_mut()
                    .read_to_vec()
                    .map_err(|e| self.transport_error(&e, path))
            }
            404 => {
                self.remember(&url, Known::Absent);
                Err(self.status_error(status, path))
            }
            _ => Err(self.status_error(status, path)),
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let url = self.url_for(path)?;
        let mut request = self
            .agent
            .put(&url)
            .header("Authorization", &format!("Bearer {}", self.token))
            .header("Content-Type", "application/octet-stream");
        // Escrita condicional com o último estado conhecido do destino:
        // fecha a janela entre a releitura da casca e esta gravação.
        match self.known.borrow().get(&url) {
            Some(Known::ETag(etag)) => {
                request = request.header("If-Match", etag);
            }
            Some(Known::Absent) => {
                request = request.header("If-None-Match", "*");
            }
            None => {}
        }
        let response = request
            .send(bytes)
            .map_err(|e| self.transport_error(&e, path))?;
        let status = response.status().as_u16();
        match status {
            200 | 201 | 204 => {
                if let Some(etag) = header_str(response.headers(), "etag") {
                    self.remember(&url, Known::ETag(etag));
                } else {
                    self.forget(&url);
                }
                Ok(())
            }
            412 => {
                // O estado conhecido está velho; a próxima leitura renova.
                self.forget(&url);
                Err(self.status_error(status, path))
            }
            _ => Err(self.status_error(status, path)),
        }
    }

    fn list(&self, dir: &Path) -> io::Result<Vec<crate::shell::ListEntry>> {
        self.list_dir(dir)
    }

    fn exists(&self, path: &Path) -> bool {
        let Ok(url) = self.url_for(path) else {
            return false;
        };
        let response = self
            .agent
            .head(&url)
            .header("Authorization", &format!("Bearer {}", self.token))
            .call();
        match response {
            Ok(response) => match response.status().as_u16() {
                200 => {
                    if let Some(etag) = header_str(response.headers(), "etag") {
                        self.remember(&url, Known::ETag(etag));
                    }
                    true
                }
                404 => {
                    self.remember(&url, Known::Absent);
                    false
                }
                // Erro (auth, servidor): não registra ausência; o read/write
                // seguinte falha com a causa.
                _ => false,
            },
            Err(_) => false,
        }
    }
}

fn header_str(headers: &ureq::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

fn env_non_empty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn is_loopback_url(url: &str) -> bool {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or_default()
        .split(['/', ':'])
        .next()
        .unwrap_or_default();
    matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1")
}

/// Percent-encoding de um segmento de caminho (UTF-8): só passa cru o
/// conjunto não reservado do RFC 3986.
fn percent_encode(segment: &str) -> String {
    let mut encoded = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(byte as char);
            }
            _ => {
                use std::fmt::Write as _;
                let _ = write!(encoded, "%{byte:02X}");
            }
        }
    }
    encoded
}

impl MocamboStorage {
    /// PROPFIND `Depth: 1` no diretório: é a listagem que alimenta a
    /// coleta de referências sobre a casca (#67).
    fn list_dir(&self, dir: &Path) -> io::Result<Vec<crate::shell::ListEntry>> {
        let url = self.url_for(dir)?;
        // ureq não tem verbo PROPFIND pronto: monta a requisição HTTP
        // crua e roda pelo mesmo Agent (proxy, TLS e timeout da casa).
        let request = ureq::http::Request::builder()
            .method("PROPFIND")
            .uri(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Depth", "1")
            .header("Content-Type", "application/xml")
            .body(())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
        let mut response = self
            .agent
            .run(request)
            .map_err(|e| self.transport_error(&e, dir))?;
        let status = response.status().as_u16();
        match status {
            207 => {
                let body = response
                    .body_mut()
                    .read_to_string()
                    .map_err(|e| self.transport_error(&e, dir))?;
                Ok(parse_propfind_entries(&body, &self.root, dir))
            }
            404 => {
                self.remember(&url, Known::Absent);
                Err(self.status_error(status, dir))
            }
            _ => Err(self.status_error(status, dir)),
        }
    }
}

/// Extrai as entradas filhas de uma resposta multistatus do PROPFIND,
/// convertendo os `href` (caminhos absolutos sob `/dav/`, já com a raiz
/// do storage) de volta para caminhos relativos à raiz — o mesmo espaço
/// de caminhos de `read`/`write`. A própria coleção listada é excluída;
/// `href` terminado em `/` é diretório.
fn parse_propfind_entries(xml: &str, root: &str, dir: &Path) -> Vec<crate::shell::ListEntry> {
    let mut entries = Vec::new();
    for chunk in xml
        .split("<D:href>")
        .skip(1)
        .chain(xml.split("<d:href>").skip(1))
    {
        let Some(end) = chunk.find('<') else { continue };
        let href = chunk[..end].trim();
        let is_dir = href.ends_with('/');
        let decoded = percent_decode(href.trim_end_matches('/'));
        let Some(after_dav) = decoded.strip_prefix("/dav/") else {
            continue;
        };
        let relative = if root.is_empty() {
            after_dav.to_string()
        } else {
            let Some(stripped) = after_dav.strip_prefix(&format!("{root}/")) else {
                continue;
            };
            stripped.to_string()
        };
        let path = PathBuf::from(&relative);
        if path == dir {
            continue;
        }
        // Só filhos diretos do diretório listado.
        if path.parent() != Some(dir) {
            continue;
        }
        entries.push(crate::shell::ListEntry { path, is_dir });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries
}

/// Decodifica `%XX` de um segmento de href do PROPFIND.
fn percent_decode(segment: &str) -> String {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &segment[i + 1..i + 3];
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod propfind_tests {
    use super::parse_propfind_entries;
    use std::path::{Path, PathBuf};

    #[test]
    fn parse_propfind_filhos_diretos_com_raiz() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<D:multistatus xmlns:D="DAV:">
  <D:response><D:href>/dav/Drive/Notas/refs/</D:href></D:response>
  <D:response><D:href>/dav/Drive/Notas/refs/silva2024.md</D:href></D:response>
  <D:response><D:href>/dav/Drive/Notas/refs/sub/</D:href></D:response>
  <D:response><D:href>/dav/Drive/Notas/refs/sub/fundo.md</D:href></D:response>
  <D:response><D:href>/dav/Drive/Notas/refs/educa%C3%A7%C3%A3o.md</D:href></D:response>
</D:multistatus>"#;
        let entries = parse_propfind_entries(xml, "Drive/Notas", Path::new("refs"));
        assert_eq!(
            entries,
            vec![
                crate::shell::ListEntry {
                    path: PathBuf::from("refs/educação.md"),
                    is_dir: false,
                },
                crate::shell::ListEntry {
                    path: PathBuf::from("refs/silva2024.md"),
                    is_dir: false,
                },
                crate::shell::ListEntry {
                    path: PathBuf::from("refs/sub"),
                    is_dir: true,
                },
            ]
        );
    }
}
