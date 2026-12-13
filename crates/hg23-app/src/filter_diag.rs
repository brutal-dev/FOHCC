//! Diagnóstico do filtro UAExt: **por que** ele não está acessível?
//!
//! O filtro é um driver de kernel de terceiro (SSS Audio Extension Filter,
//! empacotado no driver oficial do headset); o FOHCC não o redistribui
//! (licença + assinatura de kernel). Quando `FilterDev::open()` falha, o
//! usuário merece saber o que fazer — então diferenciamos:
//!
//! - [`FilterHint::NotInstalled`] — serviço de driver ausente: o pacote
//!   oficial nunca foi instalado (ou foi desinstalado);
//! - [`FilterHint::Stopped`] — serviço presente mas parado: lifecycle
//!   (restart/reinstalação do pacote traz o filtro de volta);
//! - [`FilterHint::NotAttached`] — serviço rodando mas sem dispositivo de
//!   classe: binding/anexação perdida (reconectar o headset/restart).
//!
//! A consulta de serviço não exige admin (`SC_MANAGER_CONNECT` +
//! `SERVICE_QUERY_STATUS`). Fora do Windows o app não roda; os enums
//! existem para o classificador puro ser testável em qualquer plataforma.

use crate::i18n::{tr, Lang};

/// Estado do serviço de driver do filtro (`UAExt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    /// Serviço não existe: pacote oficial ausente.
    Absent,
    /// Serviço existe mas não está carregado.
    Stopped,
    /// Serviço carregado.
    Running,
}

/// Como o app comunica a indisponibilidade do filtro na UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterHint {
    /// Filtro acessível (não há nada a comunicar).
    Available,
    NotInstalled,
    Stopped,
    NotAttached,
}

/// Classifica o estado do filtro a partir do serviço e do resultado do
/// `open()`. `open_failed = false` ⇒ filtro acessível, independente do
/// serviço (o dispositivo de classe é a fonte da verdade).
pub fn categorize(state: ServiceState, open_failed: bool) -> FilterHint {
    if !open_failed {
        return FilterHint::Available;
    }
    match state {
        ServiceState::Absent => FilterHint::NotInstalled,
        ServiceState::Stopped => FilterHint::Stopped,
        ServiceState::Running => FilterHint::NotAttached,
    }
}

/// Texto executável do hint (fragmento que completa a mensagem da UI).
pub fn text(lang: Lang, hint: FilterHint) -> &'static str {
    match hint {
        FilterHint::Available => "",
        FilterHint::NotInstalled => tr(
            lang,
            "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)",
        ),
        FilterHint::Stopped => tr(
            lang,
            "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial",
        ),
        FilterHint::NotAttached => tr(
            lang,
            "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC",
        ),
    }
}

#[cfg(windows)]
mod win {
    use super::ServiceState;
    use std::ffi::c_void;
    use std::iter;

    #[link(name = "Advapi32")]
    unsafe extern "system" {
        fn OpenSCManagerW(machine: *const u16, db: *const u16, access: u32) -> *mut c_void;
        fn OpenServiceW(mgr: *mut c_void, name: *const u16, access: u32) -> *mut c_void;
        fn QueryServiceStatus(svc: *mut c_void, st: *mut ServiceStatus) -> i32;
        fn CloseServiceHandle(h: *mut c_void) -> i32;
    }

    #[repr(C)]
    struct ServiceStatus {
        service_type: u32,
        current_state: u32,
        controls_accepted: u32,
        win32_exit_code: u32,
        specific_exit_code: u32,
        check_point: u32,
        wait_hint: u32,
    }

    const SC_MANAGER_CONNECT: u32 = 0x0001;
    const SERVICE_QUERY_STATUS: u32 = 0x0004;
    const SERVICE_RUNNING: u32 = 4;
    /// Serviço do driver de classe do filtro (mesmo nome do registro).
    const SERVICE_NAME: &str = "UAExt";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(iter::once(0)).collect()
    }

    /// Estado do serviço de driver do filtro (sem admin: connect + query).
    pub fn service_state() -> ServiceState {
        let name = wide(SERVICE_NAME);
        // SAFETY: handles fechados em todos os caminhos; o buffer de status
        // é local e só lido após a query.
        unsafe {
            let mgr = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
            if mgr.is_null() {
                return ServiceState::Absent;
            }
            let svc = OpenServiceW(mgr, name.as_ptr(), SERVICE_QUERY_STATUS);
            if svc.is_null() {
                CloseServiceHandle(mgr);
                return ServiceState::Absent;
            }
            let mut st = ServiceStatus {
                service_type: 0,
                current_state: 0,
                controls_accepted: 0,
                win32_exit_code: 0,
                specific_exit_code: 0,
                check_point: 0,
                wait_hint: 0,
            };
            // Query falhou mas o serviço existe: assume parado (o hint de
            // restart é o melhor palpite honesto).
            let state = if QueryServiceStatus(svc, &mut st) != 0
                && st.current_state == SERVICE_RUNNING
            {
                ServiceState::Running
            } else {
                ServiceState::Stopped
            };
            CloseServiceHandle(svc);
            CloseServiceHandle(mgr);
            state
        }
    }
}

#[cfg(windows)]
pub fn service_state() -> ServiceState {
    win::service_state()
}

#[cfg(not(windows))]
pub fn service_state() -> ServiceState {
    // Fora do Windows o headset/filtro não existem; o classificador puro
    // é o que os testes exercitam.
    ServiceState::Running
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_ok_is_available_regardless_of_service() {
        assert_eq!(categorize(ServiceState::Absent, false), FilterHint::Available);
        assert_eq!(categorize(ServiceState::Stopped, false), FilterHint::Available);
        assert_eq!(categorize(ServiceState::Running, false), FilterHint::Available);
    }

    #[test]
    fn open_fail_maps_service_to_hint() {
        assert_eq!(categorize(ServiceState::Absent, true), FilterHint::NotInstalled);
        assert_eq!(categorize(ServiceState::Stopped, true), FilterHint::Stopped);
        assert_eq!(categorize(ServiceState::Running, true), FilterHint::NotAttached);
    }

    #[test]
    fn hint_texts_are_translated_keys() {
        // Pt devolve a própria chave; qualquer idioma cai no fallback sem
        // quebrar (contrato do i18n).
        for lang in Lang::ALL {
            assert!(!text(lang, FilterHint::NotInstalled).is_empty());
            assert!(!text(lang, FilterHint::Stopped).is_empty());
            assert!(!text(lang, FilterHint::NotAttached).is_empty());
            assert_eq!(text(lang, FilterHint::Available), "");
        }
    }
}
