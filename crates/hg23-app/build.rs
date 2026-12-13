//! Embeda o ícone do executável Windows, quando disponível.
//!
//! Ainda não há um `.ico` no repositório; neste caso o build segue limpo
//! (sem recurso de ícone). Quando `assets/hg23.ico` existir, ele é embutido
//! automaticamente. O ícone de runtime da janela pode ser adicionado via
//! `ViewportBuilder::with_icon` quando o asset estiver pronto.

fn main() {
    #[cfg(windows)]
    {
        // Re-embed determinístico: mudar o .ico re-executa o script mesmo
        // sem alteração de código (winres compila o recurso a cada run).
        println!("cargo:rerun-if-changed=../../assets/hg23.ico");
        let icon = "../../assets/hg23.ico";
        if !std::path::Path::new(icon).exists() {
            // Sem ícone: nada a fazer (build limpo).
            return;
        }
        let mut res = winres::WindowsResource::new();
        res.set_icon(icon);
        if let Err(e) = res.compile() {
            println!("cargo:warning=winres falhou: {e}");
        }
    }
}
