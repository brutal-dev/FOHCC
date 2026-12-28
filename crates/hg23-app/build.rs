//! Embeda o ícone do executável Windows (quando disponível) e a identidade
//! do produto nas version info.
//!
//! Ainda não há um `.ico` no repositório; neste caso o build segue limpo
//! (sem recurso de ícone). Quando `assets/hg23.ico` existir, ele é embutido
//! automaticamente. O ícone de runtime da janela pode ser adicionado via
//! `ViewportBuilder::with_icon` quando o asset estiver pronto.
//!
//! Version info: "HG23 Control" é o nome do software OFICIAL (Fantech);
//! este projeto é uma versão melhorada e se apresenta como **FOHCC** —
//! é o que o Gerenciador de tarefas / propriedades do arquivo exibem.

fn main() {
    #[cfg(windows)]
    {
        // Re-embed determinístico: mudar o .ico re-executa o script mesmo
        // sem alteração de código (winres compila o recurso a cada run).
        println!("cargo:rerun-if-changed=../../assets/hg23.ico");
        let icon = "../../assets/hg23.ico";
        let mut res = winres::WindowsResource::new();
        if std::path::Path::new(icon).exists() {
            res.set_icon(icon);
        }
        res.set("FileDescription", "FOHCC");
        res.set("ProductName", "FOHCC");
        res.set("CompanyName", "brutal-dev");
        // Versão em quatro words de 16 bits: MAJOR << 48 | MINOR << 32 |
        // PATCH << 16 | RELEASE (convenção do winres/VS).
        let mut parts = env!("CARGO_PKG_VERSION").split('.');
        let major: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let minor: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let patch: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let packed = (major << 48) | (minor << 32) | (patch << 16);
        res.set_version_info(winres::VersionInfo::FILEVERSION, packed);
        res.set_version_info(winres::VersionInfo::PRODUCTVERSION, packed);
        if let Err(e) = res.compile() {
            println!("cargo:warning=winres falhou: {e}");
        }
    }
}
