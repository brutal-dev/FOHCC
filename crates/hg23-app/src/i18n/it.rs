//! Tradução italiano (IT). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
        // Navegação / chrome.
        "Perfis" => "Profili",
        "Equalizador" => "Equalizzatore",
        "Espacial" => "Spaziale",
        "Microfone" => "Microfono",
        "Configurações" => "Impostazioni",
        "Salvar" => "Salva",
        "Carregar" => "Carica",
        "Sobre" => "Informazioni",
        // Perfis.
        "Perfil selecionado" => "Profilo selezionato",
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "Shooters competitivi: passi e indizi direzionali in primo piano.",
        "Movies and series: impact, present dialogue, and immersion." => "Film e serie: impatto, dialogo presente e immersione.",
        "Music: natural balance with soft lows and air." => "Musica: equilibrio naturale con bassi e aria delicati.",
        "Calls and chat: clear voice and reduced background." => "Chiamate e chat: voce chiara e rumore di fondo ridotto.",
        "Lives and recordings: warm gameplay, controlled highs." => "Dirette e registrazioni: gameplay caldo, alti controllati.",
        "Perfil customizado: criado ou importado por você." => "Profilo personalizzato: creato o importato da te.",
        "Nome:" => "Nome:",
        "+ Novo" => "+ Nuovo",
        "Duplicar" => "Duplica",
        "Importar JSON" => "Importa JSON",
        "Exportar JSON" => "Esporta JSON",
        "Aplicar no dispositivo" => "Applica al dispositivo",
        "Desfazer" => "Annulla",
        "Excluir" => "Elimina",
        "Restaurar padrão" => "Ripristina predefiniti",
        "ligado" => "attivo",
        "desligado" => "disattivo",
        "Efeito:" => "Effetto:",
        // Equalizador.
        "Equalizador de 5 bandas" => "Equalizzatore a 5 bande",
        "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
            "Guadagni in dB (intervallo ±12). La curva viene scritta nel firmware del headset tramite HID."
        }
        "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
            "\"3D\" = l'elaborazione spaziale del marchio (bit 4 di 0x129 + bit 7 di 0x18a nel firmware), come nel programma originale."
        }
        "Ler do dispositivo" => "Leggi dal dispositivo",
        // Espacial.
        "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
            "Surround virtuale 7.1 elaborato dal filtro audio (UAExt) del driver."
        }
        "Efeito ambiental" => "Effetto ambientale",
        "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
            "Riverbero spaziale elaborato dal filtro audio. Scegli l'ambiente."
        }
        "Nenhum" => "Nessuno",
        "Teatro" => "Teatro",
        "Banheiro" => "Bagno",
        "Sala de Estar" => "Soggiorno",
        "Galeria de Pedra" => "Galleria di pietra",
        "Sem reverb — áudio direto do headset." => "Nessun riverbero — audio diretto dal headset.",
        "Teatro: sala grande de projeção, reverberação ampla." => "Teatro: grande sala di proiezione, riverbero ampio.",
        "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "Bagno: riflessi rapidi e luminosi (riverbero breve).",
        "Sala de estar: ambiente doméstico acolhedor." => "Soggiorno: ambiente domestico accogliente.",
        "Galeria de pedra: eco longo e espaçoso." => "Galleria di pietra: eco lungo e spazioso.",
        "Filtro de áudio (UAExt) disponível" => "Filtro audio (UAExt) disponibile",
        "Filtro de áudio indisponível — {}" => "Filtro audio non disponibile — {}",
        "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
            "Filtro audio non disponibile — 7.1/effetto non verranno scritti"
        }
        // Microfone.
        "Dispositivo de captura" => "Dispositivo di acquisizione",
        "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
            "Il microfono del headset viene identificato dal VID/PID dell'interfaccia USB (stesso rilevamento dell'SDK ufficiale)."
        }
        "— nenhum dispositivo —" => "— nessun dispositivo —",
        "(padrão)" => "(predefinito)",
        "Controle do microfone" => "Controllo del microfono",
        "Volume:" => "Volume:",
        "Microfone mudo" => "Microfono silenziato",
        "Mic mudo" => "Mic silenzioso",
        "Ler do sistema" => "Leggi dal sistema",
        "Aplicar agora no sistema" => "Applica subito al sistema",
        "Atualizar" => "Aggiorna",
        "ativo" => "attivo",
        "Conectado" => "Connesso",
        "Desconectado" => "Disconnesso",
        "MUDO" => "SILENZIATO",
        "No sistema agora: {}% · {}" => "Ora sul sistema: {}% · {}",
        "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
            "Controllo tramite endpoint di acquisizione di Windows (famiglia MMDevice — lo stesso percorso COM usato dal programma ufficiale): volume/silenziamento di acquisizione, 100% reversibile e senza registri nel headset."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
            "Il programma originale espone anche Gain/Mute/Boost del mixer USB del dispositivo (percorso winmm); la ricostruzione mantiene l'endpoint perché è completamente reversibile — voce in sospeso nel roadmap."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
            "Il programma originale espone anche Gain/Mute/Boost del mixer USB del dispositivo (percorso winmm); verificato: con questo driver il mixer ha solo i controlli standard (silenziamento/volume), senza Gain/Boost del produttore — l'endpoint resta il percorso dell'app; il mixer rimane un complemento nella CLI (`micmix`)."
        }
        // Configurações.
        "Dispositivo" => "Dispositivo",
        "Headset HG23 conectado (HID + filtro UAExt)" => "Headset HG23 connesso (HID + filtro UAExt)",
        "Headset não encontrado" => "Headset non trovato",
        "Reconectar" => "Riconnetti",
        "Detalhe: {}" => "Dettagli: {}",
        "Filtro: {}" => "Filtro: {}",
        "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
            "FOHCC — Fantech Octane HG23 Control Center — controllo audio senza firmware modificato; una ricostruzione indipendente."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
            "RGB: i LED di questo firmware non sono controllabili via software (spazio dei registri MCU vuoto, anche per la DLL ufficiale). Perciò non c'è una pagina di illuminazione."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
            "RGB: i LED di questo firmware non sono controllabili via software (spazio dei registri MCU vuoto, anche per la DLL ufficiale); l'accensione/spegnimento del LED avviene tramite un pulsante fisico del headset. Perciò non c'è una pagina di illuminazione."
        }
        "Processo alvo:" => "Processo di destinazione:",
        "ex.: cs2.exe ou caminho…" => "es.: cs2.exe o percorso completo…",
        "Procurar…" => "Sfoglia…",
        "Perfil \"{}\" associado a {} em primeiro plano." => {
            "Profilo \"{}\" associato a {} in primo piano."
        }
        "Trocar de página em segundo plano" => "Cambia pagina in background",
        "Versão do app: {}." => "Versione dell'app: {}.",
        "Desenvolvido por @brutal-dev." => "Sviluppato da @brutal-dev.",
        "Atalhos de teclado" => "Scorciatoie da tastiera",
        "Alternar entre páginas" => "Scambia pagina",
        "Salvar perfil" => "Salva profilo",
        "Abrir FOHCC" => "Apri FOHCC",
        "Sair" => "Esci",
        "Perfil:" => "Profilo:",
        "(ativo)" => "(attivo)",
        "Desfazer última aplicação" => "Annulla l'ultima applicazione",
        "Idioma" => "Lingua",
        "Perfil {}" => "Profilo {}",
        "{} (cópia)" => "{} (copia)",
        "Idioma alterado." => "Lingua modificata.",
        "mudo" => "silenziato",
        "Excluir perfil" => "Elimina profilo",
        "Reaplicar perfil" => "Riapplica profilo",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "Scrivere il profilo \"{}\" nel headset?",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "Questo scrive l'EQ nel firmware (HID) e 7.1/effetto nel filtro audio. È reversibile: l'EQ precedente viene conservato per Annulla."
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "CAPTAIN Audio 7.1 ufficiale in esecuzione — le scritture avranno effetto; può anche sovrascrivere lo stato di FOHCC."
        }
        "Confirmar" => "Conferma",
        "Cancelar" => "Annulla",
        "Excluir o perfil \"{}\"?" => "Eliminare il profilo \"{}\"?",
        "Restaurar os perfis para o padrão de fábrica?" => "Ripristinare i profili ai valori di fabbrica?",
        "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
            "Questo sostituisce l'elenco attuale dei profili con i preset (FPS, Cinema, Musica, Voce, Streaming)."
        }
        "Restaurar" => "Ripristina",
        "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
            "Dispositivo riconnesso. Riapplicare il profilo \"{}\" nel headset?"
        }
        "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
            "L'EQ è volatile: un ciclo di spegnimento/accensione lo riporta a flat. Riapplicare scrive il profilo attivo (EQ/3D/7.1/effetto/microfono) con conferma."
        }
        "Reaplicar" => "Riapplica",
        "Agora não" => "Non ora",
        "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
            "Controllo audio non ufficiale (ricostruzione indipendente) per l'headset Fantech HG23 Octane."
        }
        "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
            "Non modifica il firmware; tema rosso/nero modernizzato con marchio proprio."
        }
        "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
            "Verifica empirica: docs/EMPIRICAL_VERIFICATION.md."
        }
        "Fechar" => "Chiudi",
        // Status.
        "Pronto. Selecione um perfil e clique em Aplicar." => {
            "Pronto. Seleziona un profilo e fai clic su Applica."
        }
        "Perfil salvo." => "Profilo salvato.",
        "Perfil criado." => "Profilo creato.",
        "Perfil excluído." => "Profilo eliminato.",
        "É preciso manter ao menos um perfil." => "È necessario mantenere almeno un profilo.",
        "Perfis restaurados para o padrão de fábrica." => "Profili ripristinati ai valori di fabbrica.",
        "Dispositivo conectado." => "Dispositivo connesso.",
        "Dispositivo reconectado." => "Dispositivo riconnesso.",
        "Headset desconectado." => "Headset disconnesso.",
        "Dispositivo não conectado." => "Dispositivo non connesso.",
        "Dispositivo indisponível: {}" => "Dispositivo non disponibile: {}",
        "desconhecido" => "sconosciuto",
        "Perfil \"{}\" aplicado no dispositivo." => "Profilo \"{}\" applicato al dispositivo.",
        "Aplicação de \"{}\" com avisos:" => "Applicazione di \"{}\" con avvisi:",
        "Perfil \"{}\" aplicado com avisos:" => "Profilo \"{}\" applicato con avvisi:",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "Profilo \"{}\" applicato — Virtual 7.1/effetto non scritti:"
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "installa il pacchetto driver ufficiale del headset (l'app ufficiale non deve restare aperta)"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "driver del filtro installato ma fermo — riavvia il PC o reinstalla il pacchetto ufficiale"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "filtro non agganciato al dispositivo — ricollega il headset o riavvia il PC"
        }
        "verifique a conexão do dispositivo" => "controlla la connessione del dispositivo",
        "JSON inválido: {}" => "JSON non valido: {}",
        "{} perfil(is) importado(s)." => "{} profilo/i importato/i.",
        "Exportado para {}" => "Esportato in {}",
        "Ainda não encontrado: {}" => "Ancora non trovato: {}",
        "Erro ao enumerar: {}" => "Errore durante l'enumerazione: {}",
        "EQ lido do dispositivo e aplicado ao perfil em edição." => {
            "EQ letto dal dispositivo e applicato al profilo in modifica."
        }
        "Falha ao ler EQ do dispositivo." => "Lettura dell'EQ dal dispositivo non riuscita.",
        "Nada para desfazer." => "Niente da annullare.",
        "Falha ao reverter EQ no dispositivo." => "Ripristino dell'EQ sul dispositivo non riuscito.",
        "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
            "Annullato: EQ ripristinato e profilo precedente riapplicato."
        }
        "EQ revertido (perfil anterior não estava na lista)." => {
            "EQ ripristinato (il profilo precedente non era nell'elenco)."
        }
        "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
            "EQ ripristinato sul dispositivo. 7.1/effetto non possono essere riletti — riapplica un profilo se necessario."
        }
        "Nenhum perfil no arquivo." => "Nessun profilo nel file.",
        "Falha ao ler arquivo: {}" => "Lettura del file non riuscita: {}",
        "Falha ao gravar: {}" => "Scrittura non riuscita: {}",
        "Falha ao serializar: {}" => "Serializzazione non riuscita: {}",
        "Falha ao salvar config: {}" => "Salvataggio della config non riuscito: {}",
        "Falha ao serializar config: {}" => "Serializzazione della config non riuscita: {}",
        "Controle de mic indisponível." => "Controllo del microfono non disponibile.",
        "Selecione um dispositivo de captura." => "Seleziona un dispositivo di acquisizione.",
        "Microfone ajustado." => "Microfono regolato.",
        "Falha ao ajustar mic — {}" => "Regolazione del microfono non riuscita — {}",
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "CAPTAIN Audio 7.1 ufficiale in esecuzione — necessario perché le scritture abbiano effetto; può sovrascrivere stati di FOHCC."
        },
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "Seleziona un profilo, rivedi il riepilogo e applicalo all'headset."
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "EQ a 5 bande · guadagni in dB (±12) · curva scritta nel firmware del headset tramite HID."
        }
        "Bandas" => "Bande",
        "Presets" => "Preset",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "Tutte le bande a 0 dB — la risposta originale del headset, senza colorazioni."
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "Gravi e acuti alzati, medi arretrati — un suono più corposo per musica e film."
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "Presenza a 1,2k/3,6k Hz — voci e dialoghi in primo piano (chiamate)."
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "Gravi e medio-gravi alzati — più corpo senza coprire i medi."
        }
        "3D espacial" => "3D spaziale",
        "EQ ativo" => "EQ attivo",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "Surround virtuale e riverbero ambientale elaborati localmente dal driver."
        }
        "Ambiente" => "Ambiente",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "Dispositivo di acquisizione e controllo del microfono di sistema per l'headset."
        }
        "Mudo" => "Silenziato",
        "Detalhes técnicos" => "Dettagli tecnici",
        "Dispositivo, idioma e informações do aplicativo." => {
            "Dispositivo, lingua e informazioni dell'app."
        }
        "Perfil ativo" => "Profilo attivo",
        "Ativo" => "Attivo",
        "Tema" => "Tema",
        "Escuro" => "Scuro",
        "Claro" => "Chiaro",
        "Headset HG23 conectado" => "Headset HG23 connesso",
        "HID + filtro UAExt" => "HID + filtro UAExt",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "Risposta flat = nessuna banda rinforzata o tagliata."
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "Curva personalizzata — applica per scrivere nel headset."
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "Le modifiche valgono per la sessione attiva del dispositivo."
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Tramite endpoint di acquisizione di Windows (MMDevice) — reversibile, senza modifiche al firmware."
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "Pronto. Regola le bande e fai clic su Applica."
        }
        "Pronto. Ajuste e clique em Aplicar." => "Pronto. Regola e fai clic su Applica.",
        "Pronto." => "Pronto.",
        "Minimizar na bandeja ao fechar" => "Riduci a icona nel tray alla chiusura",
        "Iniciar com o sistema" => "Avvia con il sistema",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "Registrare l'EQ del profilo \"{}\" nell'headset?",
        "Curva atual: {}" => "Curva attuale: {}",
        "personalizada" => "personalizzata",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "Ciò applica solo l'EQ del profilo attuale (5 bande + acceso/spento) e il 3D spaziale al firmware dell'headset (HID) — il Virtual 7.1, l'effetto ambientale e il microfono non vengono modificati. Reversibile: l'EQ precedente è preservato per Annulla."
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "EQ del profilo \"{}\" applicato al dispositivo.",
        _ => key,
    }
}
