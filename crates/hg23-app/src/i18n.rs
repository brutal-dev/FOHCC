//! Idiomas do app: pt-BR (padrão) + English.
//!
//! A tradução é chave→texto: as chaves são as próprias strings pt-BR usadas
//! na UI; `tr()` devolve a tradução EN quando existir, caindo na própria
//! chave (pt) quando não — assim uma string nova nunca "quebra" e a cobertura
//! EN pode crescer incrementalmente.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Pt,
    En,
}

impl Lang {
    /// Código curto para o seletor da UI.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "PT",
            Lang::En => "EN",
        }
    }
}

/// Traduz `key` (pt-BR) para o idioma ativo.
pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    match lang {
        Lang::Pt => key,
        Lang::En => match key {
            // Navegação / chrome.
            "Perfis" => "Profiles",
            "Equalizador" => "Equalizer",
            "Espacial" => "Spatial",
            "Microfone" => "Microphone",
            "Configurações" => "Settings",
            "Salvar" => "Save",
            "Carregar" => "Load",
            "Sobre" => "About",
            // Perfis.
            "Perfil selecionado" => "Selected profile",
            "Nome:" => "Name:",
            "+ Novo" => "+ New",
            "Duplicar" => "Duplicate",
            "Importar JSON" => "Import JSON",
            "Exportar JSON" => "Export JSON",
            "Aplicar no dispositivo" => "Apply to device",
            "Desfazer" => "Undo",
            "Excluir" => "Delete",
            "Restaurar padrão" => "Restore defaults",
            "ligado" => "on",
            "desligado" => "off",
            "Efeito:" => "Effect:",
            // Equalizador.
            "Equalizador de 5 bandas" => "5-band equalizer",
            "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
                "Gains in dB (±12 range). The curve is written to the headset firmware via HID."
            }
            "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
                "\"3D\" = the brand's spatial processing (bit 4 of 0x129 + bit 7 of 0x18a in firmware), like the original app."
            }
            "Ler do dispositivo" => "Read from device",
            // Espacial.
            "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
                "Virtual 7.1 surround processed by the driver's audio filter (UAExt)."
            }
            "Efeito ambiental" => "Ambient effect",
            "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
                "Spatial reverb processed by the audio filter. Choose the environment."
            }
            "Nenhum" => "None",
            "Teatro" => "Theater",
            "Banheiro" => "Bathroom",
            "Sala de Estar" => "Living Room",
            "Galeria de Pedra" => "Stone Gallery",
            "Sem reverb — áudio direto do headset." => "No reverb — direct audio from the headset.",
            "Teatro: sala grande de projeção, reverberação ampla." => "Theater: large projection room, wide reverberation.",
            "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "Bathroom: quick, bright reflections (short reverb).",
            "Sala de estar: ambiente doméstico acolhedor." => "Living room: cozy home environment.",
            "Galeria de pedra: eco longo e espaçoso." => "Stone gallery: long, spacious echo.",
            "Filtro de áudio (UAExt) disponível" => "Audio filter (UAExt) available",
            "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
                "Audio filter unavailable — 7.1/effect will not be written"
            }
            // Microfone.
            "Dispositivo de captura" => "Capture device",
            "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
                "The headset mic is identified by the USB interface VID/PID (same match as the official SDK)."
            }
            "— nenhum dispositivo —" => "— no device —",
            "(padrão)" => "(default)",
            "Controle do microfone" => "Microphone control",
            "Volume:" => "Volume:",
            "Microfone mudo" => "Muted",
            "Ler do sistema" => "Read from system",
            "Aplicar agora no sistema" => "Apply to system now",
            "Atualizar" => "Refresh",
            "ativo" => "active",
            "Conectado" => "Connected",
            "Desconectado" => "Disconnected",
            "MUDO" => "MUTED",
            "No sistema agora: {}% · {}" => "On the system now: {}% · {}",
            "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
                "Controlled via the Windows capture endpoint (MMDevice family — the same COM path the official app uses): capture volume/mute, 100% reversible and without headset registers."
            }
            "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
                "The original also exposes device-USB-mixer Gain/Mute/Boost (winmm path); the rebuild keeps the endpoint because it is fully reversible — roadmap item."
            }
            "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
                "The original also exposes device-USB-mixer Gain/Mute/Boost (winmm path); verified: on this driver the mixer only has the standard controls (mute/volume), no vendor Gain/Boost — the endpoint remains the app's path; the mixer stays as a CLI complement (`micmix`)."
            }
            // Configurações.
            "Dispositivo" => "Device",
            "Headset HG23 conectado (HID + filtro UAExt)" => "HG23 headset connected (HID + UAExt filter)",
            "Headset não encontrado" => "Headset not found",
            "Reconectar" => "Reconnect",
            "Detalhe: {}" => "Detail: {}",
            "Filtro: {}" => "Filter: {}",
            "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
                "FOHCC — Fantech Octane HG23 Control Center — audio control without modified firmware; an independent rebuild."
            }
            "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
                "RGB: the LEDs of this firmware are not software-controllable (empty MCU register space, including for the official DLL). Hence no lighting page."
            }
            "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
                "RGB: the LEDs of this firmware are not software-controllable (empty MCU register space, including for the official DLL); the LED on/off is a physical button on the headset. Hence no lighting page."
            }
            "Processo alvo:" => "Target process:",
            "ex.: cs2.exe ou caminho…" => "e.g.: cs2.exe or full path…",
            "Procurar…" => "Browse…",
            "Perfil \"{}\" associado a {} em primeiro plano." => {
                "Profile \"{}\" associated with {} in the foreground."
            }
            "Trocar de página em segundo plano" => "Switch page in the background",
            "Versão do app: {}." => "App version: {}.",
            "Atalhos de teclado" => "Keyboard shortcuts",
            "Alternar entre páginas" => "Switch pages",
            "Salvar perfil" => "Save profile",
            "Abrir FOHCC" => "Open FOHCC",
            "Sair" => "Exit",
            "Perfil:" => "Profile:",
            "(ativo)" => "(active)",
            "Desfazer última aplicação" => "Undo last apply",
            "Idioma" => "Language",
            "Perfil {}" => "Profile {}",
            "{} (cópia)" => "{} (copy)",
            "rebuild independente · sem RGB" => "independent rebuild · no RGB",
            "Idioma alterado." => "Language changed.",
            "mudo" => "muted",
            "Excluir perfil" => "Delete profile",
            "Reaplicar perfil" => "Reapply profile",
            // Diálogos.
            "Gravar o perfil \"{}\" no headset?" => "Write profile \"{}\" to the headset?",
            "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
                "This writes EQ to the firmware (HID) and 7.1/effect to the audio filter. It is reversible: the previous EQ is kept for Undo."
            }
            "Aviso: o CAPTAIN Audio 7.1 oficial está em execução e pode disputar/sobrescrever comandos HID." => {
                "Warning: the official CAPTAIN Audio 7.1 is running and may contend/override HID commands."
            }
            "Confirmar" => "Confirm",
            "Cancelar" => "Cancel",
            "Excluir o perfil \"{}\"?" => "Delete profile \"{}\"?",
            "Restaurar os perfis para o padrão de fábrica?" => "Restore profiles to factory defaults?",
            "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
                "This replaces the current profile list with the presets (FPS, Cinema, Music, Voice, Streaming)."
            }
            "Restaurar" => "Restore",
            "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
                "Device reconnected. Reapply profile \"{}\" to the headset?"
            }
            "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
                "EQ is volatile: a power cycle resets it to flat. Reapply writes the active profile (EQ/3D/7.1/effect/mic) with confirmation."
            }
            "Reaplicar" => "Reapply",
            "Agora não" => "Not now",
            "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
                "Unofficial audio control (independent rebuild) for the Fantech HG23 Octane headset."
            }
            "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
                "Does not modify firmware; red/black theme modernized with an own mark."
            }
            "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
                "Empirical verification: docs/EMPIRICAL_VERIFICATION.md."
            }
            "Fechar" => "Close",
            // Status.
            "Pronto. Selecione um perfil e clique em Aplicar." => {
                "Ready. Select a profile and click Apply."
            }
            "Perfil salvo." => "Profile saved.",
            "Perfil criado." => "Profile created.",
            "Perfil excluído." => "Profile deleted.",
            "É preciso manter ao menos um perfil." => "At least one profile must be kept.",
            "Perfis restaurados para o padrão de fábrica." => "Profiles restored to factory defaults.",
            "Dispositivo conectado." => "Device connected.",
            "Dispositivo reconectado." => "Device reconnected.",
            "Headset desconectado." => "Headset disconnected.",
            "Dispositivo não conectado." => "Device not connected.",
            "Dispositivo indisponível: {}" => "Device unavailable: {}",
            "desconhecido" => "unknown",
            "Perfil \"{}\" aplicado no dispositivo." => "Profile \"{}\" applied to device.",
            "Aplicação de \"{}\" com avisos:" => "Apply of \"{}\" with warnings:",
            "verifique a conexão do dispositivo" => "check the device connection",
            "JSON inválido: {}" => "Invalid JSON: {}",
            "{} perfil(is) importado(s)." => "{} profile(s) imported.",
            "Exportado para {}" => "Exported to {}",
            "Ainda não encontrado: {}" => "Still not found: {}",
            "Erro ao enumerar: {}" => "Enumeration error: {}",
            "EQ lido do dispositivo e aplicado ao perfil em edição." => {
                "EQ read from the device and applied to the editing profile."
            }
            "Falha ao ler EQ do dispositivo." => "Failed to read EQ from the device.",
            "Nada para desfazer." => "Nothing to undo.",
            "Falha ao reverter EQ no dispositivo." => "Failed to revert EQ on the device.",
            "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
                "Undone: EQ reverted and previous profile re-applied."
            }
            "EQ revertido (perfil anterior não estava na lista)." => {
                "EQ reverted (previous profile was not in the list)."
            }
            "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
                "EQ reverted on the device. 7.1/effect cannot be read back — reapply a profile if needed."
            }
            "Nenhum perfil no arquivo." => "No profiles in the file.",
            "Falha ao ler arquivo: {}" => "Failed to read file: {}",
            "Falha ao gravar: {}" => "Failed to write: {}",
            "Falha ao serializar: {}" => "Failed to serialize: {}",
            "Falha ao salvar config: {}" => "Failed to save config: {}",
            "Falha ao serializar config: {}" => "Failed to serialize config: {}",
            "Controle de mic indisponível." => "Mic control unavailable.",
            "Selecione um dispositivo de captura." => "Select a capture device.",
            "Microfone ajustado." => "Microphone adjusted.",
            "Falha ao ajustar mic — {}" => "Failed to adjust mic — {}",
            "CAPTAIN Audio 7.1 oficial em execução — disputa de comandos HID possível." => {
                "Official CAPTAIN Audio 7.1 is running — possible HID command contention."
            },
            _ => key,
        },
    }
}