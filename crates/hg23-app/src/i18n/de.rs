//! Tradução alemã (DE). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
        // Navegação / chrome.
        "Perfis" => "Profile",
        "Equalizador" => "Equalizer",
        "Espacial" => "Spatial",
        "Microfone" => "Mikrofon",
        "Configurações" => "Einstellungen",
        "Salvar" => "Speichern",
        "Carregar" => "Laden",
        "Sobre" => "Über",
        // Perfis.
        "Perfil selecionado" => "Ausgewähltes Profil",
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "Kompetitive Shooter: Schritte und Richtungshinweise im Fokus.",
        "Movies and series: impact, present dialogue, and immersion." => "Filme und Serien: Impact, präsenter Dialog und Immersion.",
        "Music: natural balance with soft lows and air." => "Musik: natürliche Balance mit sanften Bässen und Luft.",
        "Calls and chat: clear voice and reduced background." => "Anrufe und Chat: klare Stimme, reduzierter Hintergrund.",
        "Lives and recordings: warm gameplay, controlled highs." => "Streams und Aufnahmen: warmes Gameplay, kontrollierte Höhen.",
        "Perfil customizado: criado ou importado por você." => "Eigenes Profil: von dir erstellt oder importiert.",
        "Nome:" => "Name:",
        "+ Novo" => "+ Neu",
        "Duplicar" => "Duplizieren",
        "Importar JSON" => "JSON importieren",
        "Exportar JSON" => "JSON exportieren",
        "Aplicar no dispositivo" => "Auf Gerät anwenden",
        "Desfazer" => "Rückgängig",
        "Excluir" => "Löschen",
        "Restaurar padrão" => "Standard wiederherstellen",
        "ligado" => "ein",
        "desligado" => "aus",
        "Efeito:" => "Effekt:",
        // Equalizador.
        "Equalizador de 5 bandas" => "5-Band-Equalizer",
        "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
            "Verstärkung in dB (±12-Bereich). Die Kurve wird per HID in den Firmware-Speicher des Headsets geschrieben."
        }
        "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
            "\"3D\" = räumliches Processing der Marke (Bit 4 von 0x129 + Bit 7 von 0x18a in der Firmware), wie in der Original-App."
        }
        "Ler do dispositivo" => "Vom Gerät lesen",
        // Espacial.
        "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
            "Virtueller 7.1-Surround, verarbeitet durch den Audiofilter (UAExt) des Drivers."
        }
        "Efeito ambiental" => "Umgebungseffekt",
        "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
            "Räumlicher Reverb, verarbeitet durch den Audiofilter. Wählen Sie die Umgebung."
        }
        "Nenhum" => "Keine",
        "Teatro" => "Theater",
        "Banheiro" => "Badezimmer",
        "Sala de Estar" => "Wohnzimmer",
        "Galeria de Pedra" => "Steingalerie",
        "Sem reverb — áudio direto do headset." => "Ohne Reverb — direktes Audio vom Headset.",
        "Teatro: sala grande de projeção, reverberação ampla." => "Theater: großer Vorführungsraum, weite Nachhallzeit.",
        "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "Badezimmer: schnelle, helle Reflektionen (kurzer Reverb).",
        "Sala de estar: ambiente doméstico acolhedor." => "Wohnzimmer: gemütliche Wohnatmosphäre.",
        "Galeria de pedra: eco longo e espaçoso." => "Steingalerie: langer, geräumiger Hall.",
        "Filtro de áudio (UAExt) disponível" => "Audiofilter (UAExt) verfügbar",
        "Filtro de áudio indisponível — {}" => "Audiofilter nicht verfügbar — {}",
        "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
            "Audiofilter nicht verfügbar — 7.1/Effekt werden nicht geschrieben"
        }
        // Microfone.
        "Dispositivo de captura" => "Aufnahmegerät",
        "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
            "Das Headset-Mikrofon wird über die VID/PID der USB-Schnittstelle erkannt (wie im offiziellen SDK)."
        }
        "— nenhum dispositivo —" => "— kein Gerät —",
        "(padrão)" => "(Standard)",
        "Controle do microfone" => "Mikrofonsteuerung",
        "Volume:" => "Lautstärke:",
        "Microfone mudo" => "Mikrofon stummgeschaltet",
        "Mic mudo" => "Mic stumm",
        "Ler do sistema" => "Aus dem System lesen",
        "Aplicar agora no sistema" => "Jetzt auf System anwenden",
        "Atualizar" => "Aktualisieren",
        "ativo" => "aktiv",
        "Conectado" => "Verbunden",
        "Desconectado" => "Getrennt",
        "MUDO" => "STUMM",
        "No sistema agora: {}% · {}" => "Auf dem System jetzt: {}% · {}",
        "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
            "Steuerung über den Windows-Capture-Endpoint (MMDevice-Familie — derselbe COM-Pfad wie in der offiziellen App): Capture-Lautstärke/Stummschaltung, 100 % rückgängig machbar und ohne Headset-Register."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
            "Das Original stellt auch Gain/Mute/Boost des USB-Mixers des Geräts bereit (winmm-Pfad); der Rebuild behält den Endpoint bei, da er vollständig reversibel ist — Punkt auf der Roadmap."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
            "Das Original stellt auch Gain/Mute/Boost des USB-Mixers des Geräts bereit (winmm-Pfad); überprüft: In diesem Driver hat der Mixer nur die Standardregler (Mute/Lautstärke), kein Hersteller-Gain/-Boost — der Endpoint bleibt der Pfad der App; der Mixer dient als CLI-Ergänzung (`micmix`)."
        }
        // Configurações.
        "Dispositivo" => "Gerät",
        "Headset HG23 conectado (HID + filtro UAExt)" => "HG23-Headset verbunden (HID + UAExt-Filter)",
        "Headset não encontrado" => "Headset nicht gefunden",
        "Reconectar" => "Neu verbinden",
        "Detalhe: {}" => "Detail: {}",
        "Filtro: {}" => "Filter: {}",
        "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
            "FOHCC — Fantech Octane HG23 Control Center — Audio-Steuerung ohne modifizierte Firmware; unabhängiger Nachbau."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
            "RGB: Die LEDs dieser Firmware sind nicht softwareseitig steuerbar (leerer MCU-Registerbereich, auch nicht für die offizielle DLL). Daher gibt es keine Beleuchtungsseite."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
            "RGB: Die LEDs dieser Firmware sind nicht softwareseitig steuerbar (leerer MCU-Registerbereich, auch nicht für die offizielle DLL); das LED Ein/Aus erfolgt über eine physische Taste am Headset. Daher gibt es keine Beleuchtungsseite."
        }
        "Processo alvo:" => "Zielprozess:",
        "ex.: cs2.exe ou caminho…" => "z. B.: cs2.exe oder vollständiger Pfad…",
        "Procurar…" => "Durchsuchen…",
        "Perfil \"{}\" associado a {} em primeiro plano." => {
            "Profil \"{}\" mit {} im Vordergrund verknüpft."
        }
        "Trocar de página em segundo plano" => "Seite im Hintergrund wechseln",
        "Versão do app: {}." => "App-Version: {}.",
        "Desenvolvido por @brutal-dev." => "Entwickelt von @brutal-dev.",
        "Atalhos de teclado" => "Tastenkürzel",
        "Alternar entre páginas" => "Seiten wechseln",
        "Salvar perfil" => "Profil speichern",
        "Abrir FOHCC" => "FOHCC öffnen",
        "Sair" => "Beenden",
        "Perfil:" => "Profil:",
        "(ativo)" => "(aktiv)",
        "Desfazer última aplicação" => "Letzte Anwendung rückgängig machen",
        "Idioma" => "Sprache",
        "Perfil {}" => "Profil {}",
        "{} (cópia)" => "{} (Kopie)",
        "Idioma alterado." => "Sprache geändert.",
        "mudo" => "stumm",
        "Excluir perfil" => "Profil löschen",
        "Reaplicar perfil" => "Profil erneut anwenden",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "Profil \"{}\" auf dem Headset schreiben?",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "Dies schreibt EQ in die Firmware (HID) und 7.1/Effekt in den Audiofilter. Es ist rückgängig machbar: Das vorherige EQ bleibt für Rückgängig erhalten."
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "Offizielles CAPTAIN Audio 7.1 läuft — die Schreibungen werden wirksam; er kann auch FOHCC-States überschreiben."
        }
        "Confirmar" => "Bestätigen",
        "Cancelar" => "Abbrechen",
        "Excluir o perfil \"{}\"?" => "Profil \"{}\" löschen?",
        "Restaurar os perfis para o padrão de fábrica?" => "Profile auf Werkseinstellungen zurücksetzen?",
        "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
            "Dies ersetzt die aktuelle Profiliste durch die Presets (FPS, Cinema, Musik, Stimme, Streaming)."
        }
        "Restaurar" => "Wiederherstellen",
        "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
            "Gerät neu verbunden. Profil \"{}\" erneut auf dem Headset anwenden?"
        }
        "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
            "EQ ist flüchtig: Ein Power-Cycle setzt es auf flat zurück. Erneutes Anwenden schreibt das aktive Profil (EQ/3D/7.1/Effekt/Mikrofon) mit Bestätigung."
        }
        "Reaplicar" => "Erneut anwenden",
        "Agora não" => "Nicht jetzt",
        "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
            "Inoffizielle Audio-Steuerung (unabhängiger Nachbau) für das Headset Fantech HG23 Octane."
        }
        "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
            "Ändert keine Firmware; modernisiertes Rot/Schwarz-Design mit eigener Marke."
        }
        "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
            "Empirische Überprüfung: docs/EMPIRICAL_VERIFICATION.md."
        }
        "Fechar" => "Schließen",
        // Status.
        "Pronto. Selecione um perfil e clique em Aplicar." => {
            "Bereit. Wählen Sie ein Profil und klicken Sie auf Anwenden."
        }
        "Perfil salvo." => "Profil gespeichert.",
        "Perfil criado." => "Profil erstellt.",
        "Perfil excluído." => "Profil gelöscht.",
        "É preciso manter ao menos um perfil." => "Mindestens ein Profil muss erhalten bleiben.",
        "Perfis restaurados para o padrão de fábrica." => "Profile auf Werkseinstellungen zurückgesetzt.",
        "Dispositivo conectado." => "Gerät verbunden.",
        "Dispositivo reconectado." => "Gerät neu verbunden.",
        "Headset desconectado." => "Headset getrennt.",
        "Dispositivo não conectado." => "Gerät nicht verbunden.",
        "Dispositivo indisponível: {}" => "Gerät nicht verfügbar: {}",
        "desconhecido" => "unbekannt",
        "Perfil \"{}\" aplicado no dispositivo." => "Profil \"{}\" auf dem Gerät angewendet.",
        "Aplicação de \"{}\" com avisos:" => "Anwenden von \"{}\" mit Warnungen:",
        "Perfil \"{}\" aplicado com avisos:" => "Profil \"{}\" angewendet mit Hinweisen:",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "Profil \"{}\" angewendet — Virtual 7.1/Effekt nicht geschrieben:"
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "installieren Sie das offizielle Headset-Treiberpaket (die offizielle App muss nicht offen bleiben)"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "Filtertreiber installiert, aber gestoppt — PC neu starten oder das offizielle Paket neu installieren"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "Filter nicht am Gerät angehängt — Headset neu verbinden oder PC neu starten"
        }
        "verifique a conexão do dispositivo" => "Überprüfen Sie die Geräteverbindung",
        "JSON inválido: {}" => "Ungültiges JSON: {}",
        "{} perfil(is) importado(s)." => "{} Profil(e) importiert.",
        "Exportado para {}" => "Exportiert nach {}",
        "Ainda não encontrado: {}" => "Immer noch nicht gefunden: {}",
        "Erro ao enumerar: {}" => "Fehler beim Aufzählen: {}",
        "EQ lido do dispositivo e aplicado ao perfil em edição." => {
            "EQ vom Gerät gelesen und auf das bearbeitete Profil angewendet."
        }
        "Falha ao ler EQ do dispositivo." => "EQ konnte nicht vom Gerät gelesen werden.",
        "Nada para desfazer." => "Nichts rückgängig zu machen.",
        "Falha ao reverter EQ no dispositivo." => "EQ konnte auf dem Gerät nicht rückgängig gemacht werden.",
        "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
            "Rückgängig gemacht: EQ wiederhergestellt und vorheriges Profil erneut angewendet."
        }
        "EQ revertido (perfil anterior não estava na lista)." => {
            "EQ wiederhergestellt (vorheriges Profil war nicht in der Liste)."
        }
        "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
            "EQ auf dem Gerät wiederhergestellt. 7.1/Effekt können nicht zurückgelesen werden — wenden Sie bei Bedarf ein Profil erneut an."
        }
        "Nenhum perfil no arquivo." => "Keine Profile in der Datei.",
        "Falha ao ler arquivo: {}" => "Fehler beim Lesen der Datei: {}",
        "Falha ao gravar: {}" => "Fehler beim Schreiben: {}",
        "Falha ao serializar: {}" => "Fehler beim Serialisieren: {}",
        "Falha ao salvar config: {}" => "Fehler beim Speichern der Konfiguration: {}",
        "Falha ao serializar config: {}" => "Fehler beim Serialisieren der Konfiguration: {}",
        "Controle de mic indisponível." => "Mikrofonsteuerung nicht verfügbar.",
        "Selecione um dispositivo de captura." => "Wählen Sie ein Aufnahmegerät.",
        "Microfone ajustado." => "Mikrofon eingestellt.",
        "Falha ao ajustar mic — {}" => "Mikrofon konnte nicht eingestellt werden — {}",
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "Offizielles CAPTAIN Audio 7.1 läuft — erforderlich, damit Schreibungen wirksam werden; kann FOHCC-States überschreiben."
        },
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "Wählen Sie ein Profil, prüfen Sie die Zusammenfassung und wenden Sie es auf dem Headset an."
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "5-Band-EQ · Verstärkung in dB (±12) · Kurve per HID in die Firmware des Headsets geschrieben."
        }
        "Bandas" => "Bänder",
        "Presets" => "Presets",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "Alle Bänder bei 0 dB — die Originalabstimmung des Headsets, ohne Färbung."
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "Bässe und Höhen angehoben, Mitten gesenkt — ein voluminöserer Klang für Musik und Filme."
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "Präsenz bei 1,2k/3,6k Hz — Stimmen und Dialoge im Vordergrund (Anrufe)."
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "Bässe und tiefe Mitten angehoben — mehr Druck, ohne die Mitten zu verdecken."
        }
        "3D espacial" => "Räumliches 3D",
        "EQ ativo" => "EQ aktiv",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "Virtueller Surround und Umgebungs-Reverb werden lokal vom Driver verarbeitet."
        }
        "Ambiente" => "Umgebung",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "System-Aufnahmegerät und -Mikrofonsteuerung für das Headset."
        }
        "Mudo" => "Stumm",
        "Detalhes técnicos" => "Technische Details",
        "Dispositivo, idioma e informações do aplicativo." => "Gerät, Sprache und App-Informationen.",
        "Perfil ativo" => "Aktives Profil",
        "Ativo" => "Aktiv",
        "Tema" => "Design",
        "Escuro" => "Dunkel",
        "Claro" => "Hell",
        "Headset HG23 conectado" => "HG23-Headset verbunden",
        "HID + filtro UAExt" => "HID + UAExt-Filter",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "Flat-Response = kein Band angehoben oder abgesenkt."
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "Benutzerdefinierte Kurve — anwenden, um sie auf dem Headset zu schreiben."
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "Änderungen gelten für die aktive Session des Geräts."
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Über den Windows-Capture-Endpoint (MMDevice) — reversibel, ohne Firmware-Änderung."
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "Bereit. Passen Sie die Bänder an und klicken Sie auf Anwenden."
        }
        "Pronto. Ajuste e clique em Aplicar." => {
            "Bereit. Nehmen Sie Anpassungen vor und klicken Sie auf Anwenden."
        }
        "Pronto." => "Bereit.",
        "Minimizar na bandeja ao fechar" => "Beim Schließen in den Tray minimieren",
        "Iniciar com o sistema" => "Mit dem System starten",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "EQ des Profils \"{}\" auf dem Headset speichern?",
        "Curva atual: {}" => "Aktuelle Kurve: {}",
        "personalizada" => "benutzerdefiniert",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "Dies wendet nur den EQ des aktuellen Profils (5 Bänder + ein/aus) und den 3D-Raumklang auf die Headset-Firmware an (HID) — Virtual 7.1, Raumklangeffekt und Mikrofon bleiben unverändert. Reversibel: der vorherige EQ bleibt für Rückgängig erhalten."
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "EQ des Profils \"{}\" auf dem Gerät angewendet.",
        _ => key,
    }
}
