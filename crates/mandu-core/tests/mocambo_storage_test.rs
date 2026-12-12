//! Storage Mocambo via WebDAV (#57): servidor HTTP local de teste que
//! reproduz a semântica verificada do Mocambo real (dav-server 0.11 sobre
//! LocalFs): GET/HEAD/PUT em `/dav`, ETag nas respostas, `If-Match` /
//! `If-None-Match` avaliados no PUT com 412, 401 sem token válido, 404 para
//! ausente. O comportamento do servidor real é verificado ao vivo à parte
//! (laudo na spec #57); aqui o storage é provado contra a mesma semântica.
#![cfg(feature = "storage-mocambo")]

use mandu_core::config::ManduConfig;
use mandu_core::mocambo::MocamboStorage;
use mandu_core::shell::{EditorShell, SaveOutcome, Storage};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

const TOKEN: &str = "token-de-teste";

#[derive(Clone)]
struct StoredFile {
    bytes: Vec<u8>,
    etag: String,
}

#[derive(Default)]
struct DavState {
    files: HashMap<String, StoredFile>,
    next_etag: u64,
    requests: Vec<String>,
}

struct TestDav {
    base_url: String,
    state: Arc<Mutex<DavState>>,
}

impl TestDav {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind do servidor de teste");
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(DavState::default()));
        let server_state = Arc::clone(&state);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                let state = Arc::clone(&server_state);
                thread::spawn(move || handle(stream, &state));
            }
        });
        Self {
            base_url: format!("http://{addr}"),
            state,
        }
    }

    fn storage(&self, root: &str) -> MocamboStorage {
        MocamboStorage::new(&self.base_url, root, TOKEN).expect("storage de teste")
    }

    /// Escrita externa direta no servidor, como outro cliente faria.
    fn external_write(&self, dav_path: &str, bytes: &[u8]) {
        let mut state = self.state.lock().unwrap();
        state.next_etag += 1;
        let etag = format!("\"externo-{}\"", state.next_etag);
        state.files.insert(
            dav_path.to_string(),
            StoredFile {
                bytes: bytes.to_vec(),
                etag,
            },
        );
    }

    fn stored(&self, dav_path: &str) -> Option<Vec<u8>> {
        self.state
            .lock()
            .unwrap()
            .files
            .get(dav_path)
            .map(|f| f.bytes.clone())
    }

    fn requests(&self) -> Vec<String> {
        self.state.lock().unwrap().requests.clone()
    }
}

fn handle(mut stream: TcpStream, state: &Arc<Mutex<DavState>>) {
    let mut buf = Vec::new();
    let mut chunk = [0_u8; 4096];
    let header_end;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = find(&buf, b"\r\n\r\n") {
                    header_end = pos + 4;
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let headers_text = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = headers_text.lines();
    let request_line = lines.next().unwrap_or_default().to_string();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let raw_path = parts.next().unwrap_or_default().to_string();
    let mut headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }
    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = buf[header_end..].to_vec();
    while body.len() < content_length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }
    body.truncate(content_length);

    let mut state = state.lock().unwrap();
    state.requests.push(format!("{method} {raw_path}"));
    let authorized = headers
        .get("authorization")
        .is_some_and(|v| v == &format!("Bearer {TOKEN}"));
    if !authorized {
        respond(&mut stream, 401, "Unauthorized", None, b"sem token");
        return;
    }
    let path = percent_decode(&raw_path);
    match method.as_str() {
        "GET" | "HEAD" => match state.files.get(&path) {
            Some(file) => {
                let etag = file.etag.clone();
                let bytes = if method == "GET" {
                    file.bytes.clone()
                } else {
                    Vec::new()
                };
                respond(&mut stream, 200, "OK", Some(&etag), &bytes);
            }
            None => respond(&mut stream, 404, "Not Found", None, b"ausente"),
        },
        "PUT" => {
            let current = state.files.get(&path).map(|f| f.etag.clone());
            if let Some(if_match) = headers.get("if-match") {
                if current.as_deref() != Some(if_match.as_str()) {
                    respond(&mut stream, 412, "Precondition Failed", None, b"mudou");
                    return;
                }
            }
            if let Some(if_none) = headers.get("if-none-match") {
                if if_none == "*" && current.is_some() {
                    respond(&mut stream, 412, "Precondition Failed", None, b"existe");
                    return;
                }
            }
            state.next_etag += 1;
            let etag = format!("\"etag-{}\"", state.next_etag);
            let created = current.is_none();
            state.files.insert(
                path,
                StoredFile {
                    bytes: body,
                    etag: etag.clone(),
                },
            );
            if created {
                respond(&mut stream, 201, "Created", Some(&etag), b"");
            } else {
                respond(&mut stream, 204, "No Content", Some(&etag), b"");
            }
        }
        _ => respond(&mut stream, 405, "Method Not Allowed", None, b""),
    }
}

fn respond(stream: &mut TcpStream, status: u16, reason: &str, etag: Option<&str>, body: &[u8]) {
    let mut head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(etag) = etag {
        head.push_str(&format!("ETag: {etag}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let decoded = if bytes[i] == b'%' && i + 2 < bytes.len() {
            std::str::from_utf8(&bytes[i + 1..i + 3])
                .ok()
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        } else {
            None
        };
        if let Some(byte) = decoded {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[test]
fn escreve_le_e_confere_existencia_na_raiz_configurada() {
    let dav = TestDav::start();
    let storage = dav.storage("Drive/Notas");

    assert!(!storage.exists(Path::new("nota.md")));
    let erro = storage.read(Path::new("nota.md")).unwrap_err();
    assert_eq!(erro.kind(), io::ErrorKind::NotFound);

    storage
        .write(Path::new("nota.md"), b"# Ola\n")
        .expect("PUT de arquivo novo");
    assert!(storage.exists(Path::new("nota.md")));
    assert_eq!(storage.read(Path::new("nota.md")).unwrap(), b"# Ola\n");
    assert_eq!(
        dav.stored("/dav/Drive/Notas/nota.md").unwrap(),
        b"# Ola\n",
        "caminho relativo resolve sob /dav/<root>"
    );

    storage
        .write(Path::new("nota.md"), b"# Ola de novo\n")
        .expect("PUT sobrescrevendo com ETag conhecido");
    assert_eq!(
        storage.read(Path::new("nota.md")).unwrap(),
        b"# Ola de novo\n"
    );
}

#[test]
fn nome_com_espaco_e_acento_e_codificado_na_url() {
    let dav = TestDav::start();
    let storage = dav.storage("");
    storage
        .write(Path::new("anotação da manhã.md"), "conteúdo".as_bytes())
        .expect("PUT com acento e espaço");
    assert_eq!(
        storage.read(Path::new("anotação da manhã.md")).unwrap(),
        "conteúdo".as_bytes()
    );
    let requests = dav.requests();
    assert!(
        requests.iter().all(|r| r
            .split_once(' ')
            .is_some_and(|(_, path)| !path.contains(' '))),
        "espaço do nome não pode vazar cru na linha de requisição: {requests:?}"
    );
    assert!(
        requests.iter().any(|r| r.contains("%20")),
        "espaço deve ir percent-encoded: {requests:?}"
    );
}

#[test]
fn caminho_absoluto_e_parent_dir_sao_recusados() {
    let dav = TestDav::start();
    let storage = dav.storage("Drive");
    for path in ["/etc/passwd", "../fora.md", "sub/../../fora.md"] {
        let erro = storage.write(Path::new(path), b"x").unwrap_err();
        assert_eq!(erro.kind(), io::ErrorKind::InvalidInput, "path {path}");
        let erro = storage.read(Path::new(path)).unwrap_err();
        assert_eq!(erro.kind(), io::ErrorKind::InvalidInput, "path {path}");
    }
    assert!(dav.requests().is_empty(), "recusa é local, sem rede");
}

#[test]
fn token_errado_e_erro_de_autenticacao_claro_sem_vazar_segredo() {
    let dav = TestDav::start();
    let storage = MocamboStorage::new(&dav.base_url, "", "token-errado-secreto").unwrap();
    let erro = storage.read(Path::new("nota.md")).unwrap_err();
    assert_eq!(erro.kind(), io::ErrorKind::PermissionDenied);
    assert!(
        !erro.to_string().contains("token-errado-secreto"),
        "erro não pode conter o token: {erro}"
    );
    assert!(
        !format!("{storage:?}").contains("token-errado-secreto"),
        "Debug não pode conter o token"
    );
}

#[test]
fn servidor_fora_do_ar_e_erro_claro_nao_salvamento() {
    // Porta fechada: offline tem que falhar com causa, nunca fingir salvo.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let storage = MocamboStorage::new(&format!("http://{addr}"), "", TOKEN).unwrap();
    let erro = storage.write(Path::new("nota.md"), b"x").unwrap_err();
    assert_ne!(erro.kind(), io::ErrorKind::NotFound);
    assert!(
        erro.to_string().contains("Mocambo"),
        "erro offline nomeia o destino: {erro}"
    );
    assert!(!storage.exists(Path::new("nota.md")));
}

#[test]
fn mudanca_externa_entre_reler_e_gravar_vira_copia_de_conflito() {
    // TOCTOU da spec #55: a casca relê (hash confere), outro cliente grava,
    // e só então a casca grava. O If-Match tem que recusar e a casca grava a
    // cópia de conflito em vez de sobrescrever ou propagar erro.
    let dav = TestDav::start();
    let storage = dav.storage("Notas");
    storage.write(Path::new("nota.md"), b"base\n").unwrap();

    let shell = EditorShell::new(storage);
    let mut shell = shell;
    shell.register_editor(mandu_core::shell::EditorDescriptor {
        id: "markdown",
        extensions: &["md"],
        mime_types: &["text/markdown"],
    });
    let (_doc, mut session) = shell.open(Path::new("nota.md")).unwrap();

    // Outro cliente muda o destino depois da abertura: a casca detecta pelo
    // hash base ao reler, como no storage local.
    dav.external_write("/dav/Notas/nota.md", b"externo\n");
    let outcome = shell
        .save_at(&mut session, b"meu texto\n", "20261212-1600")
        .expect("conflito não é erro");
    assert!(outcome.is_conflict());
    assert_eq!(dav.stored("/dav/Notas/nota.md").unwrap(), b"externo\n");
    assert_eq!(
        dav.stored("/dav/Notas/nota.conflito-20261212-1600.md")
            .unwrap(),
        b"meu texto\n"
    );
}

/// Storage que simula outro cliente gravando exatamente entre a releitura de
/// conferência da casca e a escrita dela — a janela TOCTOU da spec #55.
struct SabotageStorage<'a> {
    inner: MocamboStorage,
    dav: &'a TestDav,
    armed: std::cell::Cell<bool>,
}

impl Storage for SabotageStorage<'_> {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.inner.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if self.armed.replace(false) {
            self.dav
                .external_write("/dav/Notas/nota.md", b"externo na janela\n");
        }
        self.inner.write(path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        self.inner.exists(path)
    }
}

#[test]
fn janela_toctou_na_casca_vira_copia_de_conflito_sem_sobrescrever() {
    let dav = TestDav::start();
    let storage = dav.storage("Notas");
    storage.write(Path::new("nota.md"), b"base\n").unwrap();

    let sabotage = SabotageStorage {
        inner: storage,
        dav: &dav,
        armed: std::cell::Cell::new(false),
    };
    let mut shell = EditorShell::new(sabotage);
    shell.register_editor(mandu_core::shell::EditorDescriptor {
        id: "markdown",
        extensions: &["md"],
        mime_types: &["text/markdown"],
    });
    let (_doc, mut session) = shell.open(Path::new("nota.md")).unwrap();
    shell.storage().armed.set(true);

    let outcome = shell
        .save_at(&mut session, b"meu texto\n", "20261212-1600")
        .expect("412 na janela vira conflito, não erro");
    assert!(outcome.is_conflict(), "{outcome:?}");
    assert_eq!(
        dav.stored("/dav/Notas/nota.md").unwrap(),
        b"externo na janela\n",
        "versão externa não é sobrescrita"
    );
    assert_eq!(
        dav.stored("/dav/Notas/nota.conflito-20261212-1600.md")
            .unwrap(),
        b"meu texto\n"
    );
}

#[test]
fn escrita_condicional_recusa_quando_etag_mudou_apos_leitura() {
    // A janela TOCTOU em si, no nível do storage: leu (ETag guardado),
    // externo gravou, write com If-Match velho -> AlreadyExists, sem gravar.
    let dav = TestDav::start();
    let storage = dav.storage("");
    storage.write(Path::new("nota.md"), b"base\n").unwrap();
    assert_eq!(storage.read(Path::new("nota.md")).unwrap(), b"base\n");

    dav.external_write("/dav/nota.md", b"externo\n");
    let erro = storage.write(Path::new("nota.md"), b"meu\n").unwrap_err();
    assert_eq!(erro.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(dav.stored("/dav/nota.md").unwrap(), b"externo\n");

    // Depois de reler, o ETag novo permite gravar.
    assert_eq!(storage.read(Path::new("nota.md")).unwrap(), b"externo\n");
    storage.write(Path::new("nota.md"), b"meu\n").unwrap();
    assert_eq!(dav.stored("/dav/nota.md").unwrap(), b"meu\n");
}

#[test]
fn criacao_condicional_recusa_se_arquivo_apareceu() {
    let dav = TestDav::start();
    let storage = dav.storage("");
    assert!(!storage.exists(Path::new("nova.md")));
    dav.external_write("/dav/nova.md", b"apareceu\n");
    let erro = storage.write(Path::new("nova.md"), b"minha\n").unwrap_err();
    assert_eq!(erro.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(dav.stored("/dav/nova.md").unwrap(), b"apareceu\n");
}

#[test]
fn casca_salva_normal_no_mocambo_sem_falso_conflito() {
    let dav = TestDav::start();
    let storage = dav.storage("Notas");
    let mut shell = EditorShell::new(storage);
    shell.register_editor(mandu_core::shell::EditorDescriptor {
        id: "markdown",
        extensions: &["md"],
        mime_types: &["text/markdown"],
    });
    let mut session = shell.open_new(Path::new("nova.md"));
    let outcome = shell
        .save_at(&mut session, b"primeiro\n", "20261212-1600")
        .unwrap();
    assert!(matches!(outcome, SaveOutcome::Saved { .. }));
    let outcome = shell
        .save_at(&mut session, b"segundo\n", "20261212-1601")
        .unwrap();
    assert!(matches!(outcome, SaveOutcome::Saved { .. }));
    assert_eq!(dav.stored("/dav/Notas/nova.md").unwrap(), b"segundo\n");
}

#[test]
fn config_sem_token_na_variavel_falha_nomeando_a_variavel() {
    let mut config = ManduConfig::default();
    config.mocambo.url = Some("https://mocambo.exemplo.in".to_string());
    config.mocambo.token_env = Some("MANDU_MOCAMBO_TOKEN_QUE_NAO_EXISTE_57".to_string());
    let erro = MocamboStorage::from_config(&config).unwrap_err();
    assert!(
        erro.to_string()
            .contains("MANDU_MOCAMBO_TOKEN_QUE_NAO_EXISTE_57"),
        "erro nomeia a variável que falta: {erro}"
    );
}

#[test]
fn config_sem_url_falha_claro() {
    let config = ManduConfig::default();
    let erro = MocamboStorage::from_config(&config).unwrap_err();
    assert!(erro.to_string().contains("mocambo"), "{erro}");
}

#[test]
fn secao_mocambo_do_toml_carrega_sem_token() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "[mocambo]\nurl = \"https://mocambo.exemplo.in\"\nroot = \"Drive/Notas\"\n",
    )
    .unwrap();
    let config = ManduConfig::load_from_file(&path).expect("TOML com seção mocambo");
    assert_eq!(
        config.mocambo.url.as_deref(),
        Some("https://mocambo.exemplo.in")
    );
    assert_eq!(config.mocambo.root.as_deref(), Some("Drive/Notas"));
}
