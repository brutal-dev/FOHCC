//! Tradução inglês (EN). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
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
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "Competitive shooters: footsteps and directional cues in focus.",
        "Movies and series: impact, present dialogue, and immersion." => "Movies and series: impact, present dialogue, and immersion.",
        "Music: natural balance with soft lows and air." => "Music: natural balance with soft lows and air.",
        "Calls and chat: clear voice and reduced background." => "Calls and chat: clear voice and reduced background.",
        "Lives and recordings: warm gameplay, controlled highs." => "Lives and recordings: warm gameplay, controlled highs.",
        "Perfil customizado: criado ou importado por você." => "Custom profile: created or imported by you.",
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
        "Filtro de áudio indisponível — {}" => "Audio filter unavailable — {}",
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
        "Mic mudo" => "Mic muted",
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
        "Desenvolvido por @brutal-dev." => "Developed by @brutal-dev.",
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
        "Idioma alterado." => "Language changed.",
        "mudo" => "muted",
        "Excluir perfil" => "Delete profile",
        "Reaplicar perfil" => "Reapply profile",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "Write profile \"{}\" to the headset?",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "This writes EQ to the firmware (HID) and 7.1/effect to the audio filter. It is reversible: the previous EQ is kept for Undo."
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "Official CAPTAIN Audio 7.1 is running — writes will take effect; it can also overwrite FOHCC state."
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
        // Redesign v1 (chaves novas; EN conforme o design).
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "Select a profile, review its summary, then apply to the headset."
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "5-band EQ · gains in dB (±12) · curve written to headset firmware via HID."
        }
        "Bandas" => "Bands",
        "Presets" => "Presets",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "All bands at 0 dB — the headset's original response, no coloring."
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "Bass and treble lifted, mids recessed — a fuller sound for music and movies."
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "Presence at 1.2k/3.6k Hz — voices and dialogue up front (calls)."
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "Bass and low-mids lifted — more body without masking the mids."
        }
        "3D espacial" => "3D spatial",
        "EQ ativo" => "EQ enabled",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "Virtual surround and ambient reverb, processed locally by the driver."
        }
        "Ambiente" => "Environment",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "Capture device and system mic control for the headset."
        }
        "Mudo" => "Muted",
        "Detalhes técnicos" => "Technical details",
        "Dispositivo, idioma e informações do aplicativo." => {
            "Device, language and application information."
        }
        "Perfil ativo" => "Active profile",
        "Ativo" => "Active",
        "Tema" => "Theme",
        "Escuro" => "Dark",
        "Claro" => "Light",
        "Headset HG23 conectado" => "HG23 headset connected",
        "HID + filtro UAExt" => "HID + UAExt filter",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "Flat response = no band boosted or cut."
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "Custom curve — apply to write it to the headset."
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "Changes apply to the live device session."
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Via Windows capture endpoint (MMDevice) — reversible, no firmware change."
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "Ready — adjust bands and click Apply."
        }
        "Pronto. Ajuste e clique em Aplicar." => "Ready — adjust and click Apply.",
        "Pronto." => "Ready.",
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
        "Perfil \"{}\" aplicado com avisos:" => "Profile \"{}\" applied with warnings:",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "Profile \"{}\" applied — Virtual 7.1/effect not written:"
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "install the official headset driver package (the official app does not need to stay open)"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "filter driver installed but stopped — restart the PC or reinstall the official package"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "filter not attached to the device — reconnect the headset or restart the PC"
        }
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
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "Official CAPTAIN Audio 7.1 is running — required for writes to take effect; it can overwrite FOHCC state."
        },
        "Minimizar na bandeja ao fechar" => "Minimize to tray on close",
        "Iniciar com o sistema" => "Start with system",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "Write the EQ of profile \"{}\" to the headset?",
        "Curva atual: {}" => "Current curve: {}",
        "personalizada" => "custom",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "This applies only the current profile's EQ (5 bands + on/off) and 3D spatial to the headset firmware (HID) — Virtual 7.1, ambient effect and mic are not changed. Reversible: the previous EQ is kept for Undo."
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "EQ of profile \"{}\" applied to the device.",
        _ => key,
    }
}