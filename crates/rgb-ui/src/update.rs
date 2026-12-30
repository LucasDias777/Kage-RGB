//! Atualização pelo GitHub: compara a versão instalada com a última publicada, baixa os programas novos, confere o tamanho e o
//! SHA-256 e troca os da pasta. Não precisa de login: o repositório é público.
//!
//! A troca usa o fato de o Windows deixar renomear um programa aberto: o atual vira `.old`, o novo entra no lugar e é aberto uma
//! vez, para conferir que funciona neste PC. Se não abrir, o antigo volta. O ajudante que o Windows guarda na pasta de programas
//! dele não muda aqui: se precisar, a janela oferece "Ativar" de novo.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde::Deserialize;
use windows::Foundation::Uri;
use windows::Security::Cryptography::Core::{HashAlgorithmNames, HashAlgorithmProvider};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::IBuffer;
use windows::Web::Http::{HttpClient, HttpCompletionOption};
use windows_core::{Array, HSTRING};
use windows_future::{AsyncOperationProgressHandler, IAsyncOperationWithProgress};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetThreadErrorMode};

pub const REPO: &str = "LucasDias777/Kage-RGB";
/// Os arquivos que toda versão publicada precisa ter soltos, além do pacote.
pub const FILES: [&str; 3] = ["kage-rgb.exe", "kage-rgb-engine.exe", "kage-rgb-memory.exe"];
/// Dentro da pasta do programa: no mesmo disco, a troca é só mudar de nome.
const STAGING: &str = ".atualizacao";
/// A janela aberta com isto sai na hora: é a conferência da versão recém-chegada.
pub const CHECK_ARG: &str = "--conferir";
/// O antivírus pode ler o arquivo inteiro na primeira vez.
const CHECK_LIMIT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug)]
pub struct Release {
    /// Sem o "v" da marca: "0.9.0".
    pub version: String,
    pub notes: String,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(rename = "browser_download_url")]
    pub url: String,
    pub size: u64,
    /// "sha256:..."
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

/// A versão desta cópia. Numa compilação de teste, `KAGE_RGB_PRETEND` finge uma mais velha.
pub fn current() -> String {
    #[cfg(debug_assertions)]
    if let Ok(version) = std::env::var("KAGE_RGB_PRETEND") {
        return version;
    }
    env!("CARGO_PKG_VERSION").into()
}

fn client() -> windows_core::Result<HttpClient> {
    let client = HttpClient::new()?;
    let headers = client.DefaultRequestHeaders()?;
    for (name, value) in [("User-Agent", concat!("Kage-RGB/", env!("CARGO_PKG_VERSION"))), ("Accept", "application/vnd.github+json")] {
        headers.TryAppendWithoutValidation(&HSTRING::from(name), &HSTRING::from(value))?;
    }
    Ok(client)
}

/// A última versão publicada; `None` se ainda não houver nenhuma.
pub fn latest() -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    // Numa compilação de teste, a resposta pode vir de outro endereço.
    #[cfg(debug_assertions)]
    let url = std::env::var("KAGE_RGB_RELEASE_URL").unwrap_or(url);
    let response = client()
        .and_then(|c| c.GetAsync(&Uri::CreateUri(&HSTRING::from(url))?)?.join())
        .map_err(|e| format!("sem conexão com o GitHub ({})", e.message()))?;
    match response.StatusCode().map_or(0, |s| s.0) {
        404 => return Ok(None),
        403 | 429 => return Err("o GitHub pediu para esperar um pouco antes de procurar de novo".into()),
        status if !(200..300).contains(&status) => return Err(format!("o GitHub respondeu {status}")),
        _ => {}
    }
    let text = response.Content().and_then(|c| c.ReadAsStringAsync()?.join()).map_err(|e| format!("a resposta do GitHub veio incompleta ({})", e.message()))?;
    let answer: Answer = serde_json::from_str(&text.to_string()).map_err(|e| format!("a resposta do GitHub veio estranha ({e})"))?;
    Ok(Some(Release { version: answer.tag_name.trim_start_matches(['v', 'V']).into(), notes: answer.body.unwrap_or_default(), assets: answer.assets }))
}

/// A pasta deste programa.
pub fn home() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// Compilado pelo `cargo`: esta cópia se atualiza pelo código.
pub fn from_source(folder: &Path) -> bool {
    folder.components().any(|c| c.as_os_str().eq_ignore_ascii_case("target"))
}

/// Baixa cada programa. `progress` recebe os bytes que já chegaram e o total. Se um falhar, não sobra nenhum.
pub fn download(release: &Release, folder: &Path, progress: impl Fn(u64, u64) + Clone + Send + 'static) -> Result<Vec<PathBuf>, String> {
    fetch_all(release, folder, progress).inspect_err(|_| drop(std::fs::remove_dir_all(folder.join(STAGING))))
}

fn fetch_all(release: &Release, folder: &Path, progress: impl Fn(u64, u64) + Clone + Send + 'static) -> Result<Vec<PathBuf>, String> {
    let wanted: Vec<&Asset> = FILES
        .iter()
        .map(|name| release.assets.iter().find(|a| a.name.eq_ignore_ascii_case(name)))
        .collect::<Option<_>>()
        .ok_or_else(|| format!("a versão {} não tem todos os arquivos", release.version))?;
    let total = wanted.iter().map(|a| a.size).sum();
    let staging = folder.join(STAGING);
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| format!("a pasta do Kage RGB não aceita gravação ({e})"))?;
    let client = client().map_err(|e| e.message())?;
    let mut done = 0;
    let mut files = Vec::new();
    for asset in wanted {
        let bytes = fetch(&client, asset, done, total, progress.clone())?;
        let path = staging.join(&asset.name);
        std::fs::write(&path, &bytes).map_err(|e| format!("não gravou {} ({e})", asset.name))?;
        done += asset.size;
        progress(done, total);
        files.push(path);
    }
    Ok(files)
}

fn fetch(client: &HttpClient, asset: &Asset, before: u64, total: u64, progress: impl Fn(u64, u64) + Send + 'static) -> Result<Vec<u8>, String> {
    let failed = |e: windows_core::Error| format!("o download de {} parou ({})", asset.name, e.message());
    let uri = Uri::CreateUri(&HSTRING::from(asset.url.as_str())).map_err(failed)?;
    let response = client.GetWithOptionAsync(&uri, HttpCompletionOption::ResponseHeadersRead).and_then(|op| op.join()).map_err(failed)?;
    let status = response.StatusCode().map_or(0, |s| s.0);
    if !(200..300).contains(&status) {
        return Err(format!("o GitHub respondeu {status} ao baixar {}", asset.name));
    }
    let reading: IAsyncOperationWithProgress<IBuffer, u64> = response.Content().and_then(|c| c.ReadAsBufferAsync()).map_err(failed)?;
    let _ = reading.SetProgress(&AsyncOperationProgressHandler::new(move |_, read| {
        progress(before + *read, total);
        Ok(())
    }));
    let mut bytes = Array::<u8>::new();
    reading.join().and_then(|buffer| CryptographicBuffer::CopyToByteArray(&buffer, &mut bytes)).map_err(failed)?;
    Ok(bytes.to_vec())
}

/// Quanto há para baixar.
pub fn weight(release: &Release) -> u64 {
    release.assets.iter().filter(|a| FILES.iter().any(|f| a.name.eq_ignore_ascii_case(f))).map(|a| a.size).sum()
}

/// Confere cada arquivo com o que foi publicado. Se um não for o mesmo, não sobra nenhum.
pub fn verify_all(release: &Release, files: &[PathBuf]) -> Result<(), String> {
    for file in files {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let asset = release.assets.iter().find(|a| a.name.eq_ignore_ascii_case(&name)).ok_or_else(|| format!("o arquivo {name} não é desta versão"))?;
        let checked = std::fs::read(file).map_err(|e| format!("não leu {name} ({e})")).and_then(|bytes| verify(asset, &bytes));
        if checked.is_err() {
            let _ = std::fs::remove_dir_all(file.with_file_name(""));
            return checked;
        }
    }
    Ok(())
}

/// Sem o SHA-256 publicado não há como saber se o arquivo é o mesmo, e nada se instala.
fn verify(asset: &Asset, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() as u64 != asset.size {
        return Err(format!("o arquivo {} chegou incompleto ({} de {} bytes)", asset.name, bytes.len(), asset.size));
    }
    let wanted = asset.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")).ok_or_else(|| format!("o arquivo {} veio sem o SHA-256", asset.name))?;
    if !sha256(bytes)?.eq_ignore_ascii_case(wanted) {
        return Err(format!("o arquivo {} não é igual ao publicado", asset.name));
    }
    Ok(())
}

fn sha256(bytes: &[u8]) -> Result<String, String> {
    let hash = || {
        let provider = HashAlgorithmProvider::OpenAlgorithm(&HashAlgorithmNames::Sha256()?)?;
        CryptographicBuffer::EncodeToHexString(&provider.HashData(&CryptographicBuffer::CreateFromByteArray(bytes)?)?)
    };
    hash().map(|h| h.to_string()).map_err(|e: windows_core::Error| format!("não calculou o SHA-256 ({})", e.message()))
}

/// O programa da pasta abre e responde?
pub fn check(folder: &Path) -> Result<(), String> {
    let refused = || "a versão nova não abriu neste PC".to_string();
    // Sem isto, o Windows mostra uma caixa de erro dele e a atualização fica parada até alguém fechá-la.
    unsafe { SetThreadErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX, std::ptr::null_mut()) };
    let mut process = Command::new(folder.join(FILES[0])).arg(CHECK_ARG).spawn().map_err(|_| refused())?;
    let began = Instant::now();
    loop {
        match process.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(None) if began.elapsed() < CHECK_LIMIT => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = process.kill();
                let _ = process.wait();
                return Err(refused());
            }
        }
    }
}

/// Troca os programas da pasta pelos baixados e confere com `check`. Se algo falhar, os antigos voltam.
pub fn install(folder: &Path, downloaded: &[PathBuf], check: impl Fn(&Path) -> Result<(), String>) -> Result<(), String> {
    let mut swapped: Vec<(PathBuf, PathBuf)> = Vec::new();
    let undo = |swapped: &[(PathBuf, PathBuf)]| {
        for (target, old) in swapped.iter().rev() {
            let _ = std::fs::remove_file(target);
            let _ = std::fs::rename(old, target);
        }
    };
    for new in downloaded {
        let Some(name) = new.file_name() else { continue };
        let target = folder.join(name);
        let old = aside(&target);
        let failed = |e: std::io::Error| format!("não conseguiu trocar {} ({e})", name.to_string_lossy());
        if target.exists()
            && let Err(e) = std::fs::rename(&target, &old)
        {
            undo(&swapped);
            return Err(failed(e));
        }
        swapped.push((target.clone(), old));
        if let Err(e) = std::fs::rename(new, &target) {
            undo(&swapped);
            return Err(failed(e));
        }
    }
    let _ = std::fs::remove_dir_all(folder.join(STAGING));
    check(folder).inspect_err(|_| undo(&swapped))
}

/// `kage-rgb.exe.old`, ou `kage-rgb.exe.1.old` se o de antes ainda estiver aberto e não sair.
fn aside(target: &Path) -> PathBuf {
    let name = target.file_name().unwrap_or_default().to_string_lossy().to_string();
    let mut candidate = target.with_file_name(format!("{name}.old"));
    let mut n = 1;
    while candidate.exists() && std::fs::remove_file(&candidate).is_err() {
        candidate = target.with_file_name(format!("{name}.{n}.old"));
        n += 1;
    }
    candidate
}

/// Apaga o que sobrou da última atualização. O programa antigo ainda pode estar fechando: insiste por alguns segundos.
pub fn clean() {
    let Some(folder) = home() else { return };
    let _ = std::fs::remove_dir_all(folder.join(STAGING));
    std::thread::spawn(move || {
        for _ in 0..20 {
            if !remove_old(&folder) {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

/// `true` se sobrou algum. Só mexe nos arquivos que são do Kage RGB.
fn remove_old(folder: &Path) -> bool {
    let mut left = false;
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if name.ends_with(".old") && FILES.iter().any(|f| name.starts_with(f)) {
            left |= std::fs::remove_file(entry.path()).is_err();
        }
    }
    left
}

/// Quantas mudanças cabem no cartão, e a partir de que tamanho um "Assunto:" já diz tudo sozinho.
const HIGHLIGHTS: usize = 3;
const CLEAR_ALONE: usize = 20;

/// O começo das primeiras mudanças, para o cartão.
pub fn highlights<'a>(items: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let start = |item: &str| {
        let sentence = item.split(". ").next().unwrap_or(item);
        let subject = sentence.split(": ").next().unwrap_or(sentence);
        let short = if subject.chars().count() >= CLEAR_ALONE { subject } else { sentence };
        short.trim().trim_end_matches('.').to_string()
    };
    items.into_iter().map(start).filter(|t| !t.is_empty()).take(HIGHLIGHTS).collect()
}

/// As linhas de lista das notas já limpas por [`plain`].
pub fn items(notes: &str) -> impl Iterator<Item = &str> {
    notes.lines().filter_map(|l| l.strip_prefix("•  "))
}

/// O texto da versão sem as marcas do Markdown. O que vem depois de um `<!--` fica só na página (como instalar).
pub fn plain(markdown: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in markdown.lines().take_while(|l| !l.trim_start().starts_with("<!--")) {
        let line = raw.replace("**", "").replace('`', "");
        let line = line.trim();
        let text = match line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            Some(rest) => format!("•  {rest}"),
            None => line.trim_start_matches('#').trim_start().into(),
        };
        if !text.is_empty() || lines.last().is_some_and(|l| !l.is_empty()) {
            lines.push(text);
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma pasta com os três programas velhos e os três novos já baixados.
    fn folder(name: &str) -> (PathBuf, Vec<PathBuf>) {
        let folder = std::env::temp_dir().join(format!("kage-rgb-{name}-{}", std::process::id()));
        let staging = folder.join(STAGING);
        std::fs::create_dir_all(&staging).unwrap();
        for name in FILES {
            std::fs::write(folder.join(name), b"velho").unwrap();
            std::fs::write(staging.join(name), b"novo").unwrap();
        }
        (folder, FILES.map(|n| staging.join(n)).to_vec())
    }

    fn all(folder: &Path, text: &[u8]) -> bool {
        FILES.iter().all(|n| std::fs::read(folder.join(n)).unwrap() == text)
    }

    #[test]
    fn troca_os_tres_e_guarda_os_antigos_ate_poder_apagar() {
        let (folder, new) = folder("troca");
        install(&folder, &new, |_| Ok(())).unwrap();
        assert!(all(&folder, b"novo") && folder.join("kage-rgb.exe.old").exists() && !folder.join(STAGING).exists());
        std::fs::write(folder.join("anotacoes.old"), b"da pessoa").unwrap();
        assert!(!remove_old(&folder));
        assert!(!folder.join("kage-rgb.exe.old").exists() && all(&folder, b"novo"));
        assert!(folder.join("anotacoes.old").exists(), "o que não é do Kage RGB fica");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn versao_que_nao_abre_ou_troca_pela_metade_devolve_a_antiga() {
        let (first, new) = folder("nao-abre");
        assert!(install(&first, &new, check).is_err_and(|e| e.contains("não abriu")), "um texto não é um programa");
        assert!(all(&first, b"velho") && !remove_old(&first));
        std::fs::remove_dir_all(first).unwrap();

        let (second, new) = folder("metade");
        std::fs::remove_file(&new[2]).unwrap();
        assert!(install(&second, &new, |_| Ok(())).is_err());
        assert!(all(&second, b"velho"));
        std::fs::remove_dir_all(second).unwrap();
    }

    #[test]
    fn arquivo_incompleto_trocado_ou_sem_conferencia_nao_entra() {
        let digest = |d: &str| Asset { name: "kage-rgb.exe".into(), url: String::new(), size: 3, digest: Some(d.into()) };
        let right = digest("sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD");
        assert!(verify(&right, b"abc").is_ok());
        assert!(verify(&right, b"ab").is_err_and(|e| e.contains("incompleto")));
        assert!(verify(&right, b"abd").is_err_and(|e| e.contains("não é igual")));
        assert!(verify(&Asset { digest: None, ..right }, b"abc").is_err());
    }

    #[test]
    fn um_arquivo_trocado_no_caminho_derruba_os_tres() {
        let (folder, new) = folder("trocado");
        let asset = |name: &str, text: &[u8]| Asset { name: name.into(), url: String::new(), size: 4, digest: Some(format!("sha256:{}", sha256(text).unwrap())) };
        let mut release = Release { version: "1".into(), notes: String::new(), assets: FILES.map(|n| asset(n, b"novo")).to_vec() };
        assert_eq!((verify_all(&release, &new), weight(&release)), (Ok(()), 12));
        release.assets[1] = asset(FILES[1], b"ovon");
        assert!(verify_all(&release, &new).is_err_and(|e| e.contains(FILES[1])));
        assert!(!folder.join(STAGING).exists() && all(&folder, b"velho"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn as_notas_perdem_as_marcas_e_o_cartao_fica_com_o_comeco() {
        let notes = plain("## Título\n\n- **Atualização pelo app**: procura sozinho. Depois instala.\n* `Novidades` numa tela só: por versão.\n\n\nFim\n\n<!-- só na página -->\n## Como instalar");
        assert_eq!(notes, "Título\n\n•  Atualização pelo app: procura sozinho. Depois instala.\n•  Novidades numa tela só: por versão.\n\nFim");
        assert_eq!(highlights(items(&notes)), ["Atualização pelo app", "Novidades numa tela só"]);
        assert!(highlights(items("sem lista")).is_empty());
    }

    #[test]
    fn copia_do_codigo_se_reconhece_pela_pasta() {
        assert!(from_source(Path::new(r"C:\Kage-RGB\target\release")) && !from_source(Path::new(r"C:\Programs\Kage RGB")));
    }
}
