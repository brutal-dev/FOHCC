//! Ponto de entrada do binário `hg23-app`.
//! Toda a UI vive na crate `hg23-app` (lib) — isto só a inicia.
//!
//! Subsystem GUI: sem janela de console ao iniciar (app de desktop; os
//! logs de diagnóstico seguem para o stderr quando há console pai).
#![windows_subsystem = "windows"]

fn main() {
    hg23_app::run();
}
