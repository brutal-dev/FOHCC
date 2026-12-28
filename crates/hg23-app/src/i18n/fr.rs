//! Tradução francesa (FR). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
        // Navegação / chrome.
        "Perfis" => "Profils",
        "Equalizador" => "Égaliseur",
        "Espacial" => "Spatial",
        "Microfone" => "Microphone",
        "Configurações" => "Paramètres",
        "Salvar" => "Enregistrer",
        "Carregar" => "Charger",
        "Sobre" => "À propos",
        // Perfis.
        "Perfil selecionado" => "Profil sélectionné",
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "Shooters compétitifs : pas et indices directionnels au premier plan.",
        "Movies and series: impact, present dialogue, and immersion." => "Films et séries : impact, dialogue présent et immersion.",
        "Music: natural balance with soft lows and air." => "Musique : équilibre naturel, graves et aigus doux.",
        "Calls and chat: clear voice and reduced background." => "Appels et chat : voix claire et bruit de fond réduit.",
        "Lives and recordings: warm gameplay, controlled highs." => "Streams et enregistrements : gameplay chaleureux, aigus contrôlés.",
        "Perfil customizado: criado ou importado por você." => "Profil personnalisé : créé ou importé par vous.",
        "Nome:" => "Nom :",
        "+ Novo" => "+ Nouveau",
        "Duplicar" => "Dupliquer",
        "Importar JSON" => "Importer JSON",
        "Exportar JSON" => "Exporter JSON",
        "Aplicar no dispositivo" => "Appliquer sur l'appareil",
        "Desfazer" => "Annuler",
        "Excluir" => "Supprimer",
        "Restaurar padrão" => "Restaurer les paramètres par défaut",
        "ligado" => "activé",
        "desligado" => "désactivé",
        "Efeito:" => "Effet :",
        // Equalizador.
        "Equalizador de 5 bandas" => "Égaliseur 5 bandes",
        "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
            "Gains en dB (plage ±12). La courbe est gravée dans le firmware du casque via HID."
        }
        "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
            "\"3D\" = le traitement spatial de la marque (bit 4 de 0x129 + bit 7 de 0x18a dans le firmware), comme dans le logiciel d'origine."
        }
        "Ler do dispositivo" => "Lire depuis l'appareil",
        // Espacial.
        "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
            "Surround virtuel 7.1 traité par le filtre audio (UAExt) du pilote."
        }
        "Efeito ambiental" => "Effet ambiant",
        "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
            "Réverbération spatiale traitée par le filtre audio. Choisissez l'environnement."
        }
        "Nenhum" => "Aucun",
        "Teatro" => "Théâtre",
        "Banheiro" => "Salle de bain",
        "Sala de Estar" => "Salon",
        "Galeria de Pedra" => "Galerie de pierre",
        "Sem reverb — áudio direto do headset." => "Pas de réverbération — audio direct du casque.",
        "Teatro: sala grande de projeção, reverberação ampla." => "Théâtre : grande salle de projection, réverbération ample.",
        "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "Salle de bain : réflexions rapides et brillantes (réverbération courte).",
        "Sala de estar: ambiente doméstico acolhedor." => "Salon : ambiance domestique chaleureuse.",
        "Galeria de pedra: eco longo e espaçoso." => "Galerie de pierre : écho long et spacieux.",
        "Filtro de áudio (UAExt) disponível" => "Filtre audio (UAExt) disponible",
        "Filtro de áudio indisponível — {}" => "Filtre audio indisponible — {}",
        "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
            "Filtre audio indisponible — 7.1/effet ne seront pas gravés"
        }
        // Microfone.
        "Dispositivo de captura" => "Appareil de capture",
        "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
            "Le micro du casque est identifié par le VID/PID de l'interface USB (même correspondance que le SDK officiel)."
        }
        "— nenhum dispositivo —" => "— aucun appareil —",
        "(padrão)" => "(par défaut)",
        "Controle do microfone" => "Contrôle du micro",
        "Volume:" => "Volume :",
        "Microfone mudo" => "Micro coupé",
        "Mic mudo" => "Mic muet",
        "Ler do sistema" => "Lire depuis le système",
        "Aplicar agora no sistema" => "Appliquer maintenant au système",
        "Atualizar" => "Actualiser",
        "ativo" => "actif",
        "Conectado" => "Connecté",
        "Desconectado" => "Déconnecté",
        "MUDO" => "MUET",
        "No sistema agora: {}% · {}" => "Sur le système maintenant : {}% · {}",
        "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
            "Contrôle via le point de terminaison de capture Windows (famille MMDevice — le même chemin COM qu'utilise le logiciel officiel) : volume/sourdine de capture, 100 % réversible et sans registres dans le casque."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
            "Le logiciel d'origine expose aussi Gain/Mute/Boost du mixer USB de l'appareil (chemin winmm) ; la reconstruction conserve le point de terminaison car il est entièrement réversible — point en attente dans la roadmap."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
            "Le logiciel d'origine expose aussi Gain/Mute/Boost du mixer USB de l'appareil (chemin winmm) ; vérifié : avec ce pilote, le mixer n'a que les contrôles standard (sourdine/volume), sans Gain/Boost du fabricant — le point de terminaison reste le chemin de l'application ; le mixer reste un complément dans la CLI (`micmix`)."
        }
        // Configurações.
        "Dispositivo" => "Appareil",
        "Headset HG23 conectado (HID + filtro UAExt)" => "Casque HG23 connecté (HID + filtre UAExt)",
        "Headset não encontrado" => "Casque introuvable",
        "Reconectar" => "Reconnecter",
        "Detalhe: {}" => "Détail : {}",
        "Filtro: {}" => "Filtre : {}",
        "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
            "FOHCC — Fantech Octane HG23 Control Center — contrôle audio sans firmware modifié ; une reconstruction indépendante."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
            "RGB : les LED de ce firmware ne sont pas contrôlables par logiciel (espace de registres MCU vide, y compris pour la DLL officielle). Il n'y a donc pas de page d'éclairage."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
            "RGB : les LED de ce firmware ne sont pas contrôlables par logiciel (espace de registres MCU vide, y compris pour la DLL officielle) ; l'allumage/extinction du LED se fait par un bouton physique du casque. Il n'y a donc pas de page d'éclairage."
        }
        "Processo alvo:" => "Processus cible :",
        "ex.: cs2.exe ou caminho…" => "ex. : cs2.exe ou chemin complet…",
        "Procurar…" => "Parcourir…",
        "Perfil \"{}\" associado a {} em primeiro plano." => {
            "Profil \"{}\" associé à {} au premier plan."
        }
        "Trocar de página em segundo plano" => "Changer de page en arrière-plan",
        "Versão do app: {}." => "Version de l'application : {}.",
        "Desenvolvido por @brutal-dev." => "Développé par @brutal-dev.",
        "Atalhos de teclado" => "Raccourcis clavier",
        "Alternar entre páginas" => "Basculer entre les pages",
        "Salvar perfil" => "Enregistrer le profil",
        "Abrir FOHCC" => "Ouvrir FOHCC",
        "Sair" => "Quitter",
        "Perfil:" => "Profil :",
        "(ativo)" => "(actif)",
        "Desfazer última aplicação" => "Annuler la dernière application",
        "Idioma" => "Langue",
        "Perfil {}" => "Profil {}",
        "{} (cópia)" => "{} (copie)",
        "Idioma alterado." => "Langue modifiée.",
        "mudo" => "muet",
        "Excluir perfil" => "Supprimer le profil",
        "Reaplicar perfil" => "Réappliquer le profil",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "Graver le profil \"{}\" dans le casque ?",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "Cela écrit l'EQ dans le firmware (HID) et le 7.1/effet dans le filtre audio. C'est réversible : l'EQ précédent est conservé pour Annuler."
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "CAPTAIN Audio 7.1 officiel est en cours d'exécution — les écritures passeront ; il peut aussi écraser l'état de FOHCC."
        }
        "Confirmar" => "Confirmer",
        "Cancelar" => "Annuler",
        "Excluir o perfil \"{}\"?" => "Supprimer le profil \"{}\" ?",
        "Restaurar os perfis para o padrão de fábrica?" => "Restaurer les profils aux paramètres d'usine ?",
        "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
            "Cela remplace la liste actuelle de profils par les préréglages (FPS, Cinéma, Musique, Voix, Streaming)."
        }
        "Restaurar" => "Restaurer",
        "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
            "Appareil reconnecté. Réappliquer le profil \"{}\" au casque ?"
        }
        "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
            "L'EQ est volatile : une coupure/alimentation le réinitialise en mode plat. Réappliquer grave le profil actif (EQ/3D/7.1/effet/micro) avec confirmation."
        }
        "Reaplicar" => "Réappliquer",
        "Agora não" => "Pas maintenant",
        "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
            "Contrôle audio non officiel (reconstruction indépendante) pour le casque Fantech HG23 Octane."
        }
        "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
            "Ne modifie pas le firmware ; thème rouge/noir modernisé avec une marque propre."
        }
        "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
            "Vérification empirique : docs/EMPIRICAL_VERIFICATION.md."
        }
        "Fechar" => "Fermer",
        // Status.
        "Pronto. Selecione um perfil e clique em Aplicar." => {
            "Prêt. Sélectionnez un profil et cliquez sur Appliquer."
        }
        "Perfil salvo." => "Profil enregistré.",
        "Perfil criado." => "Profil créé.",
        "Perfil excluído." => "Profil supprimé.",
        "É preciso manter ao menos um perfil." => "Au moins un profil doit être conservé.",
        "Perfis restaurados para o padrão de fábrica." => "Profils restaurés aux paramètres d'usine.",
        "Dispositivo conectado." => "Appareil connecté.",
        "Dispositivo reconectado." => "Appareil reconnecté.",
        "Headset desconectado." => "Casque déconnecté.",
        "Dispositivo não conectado." => "Appareil non connecté.",
        "Dispositivo indisponível: {}" => "Appareil indisponible : {}",
        "desconhecido" => "inconnu",
        "Perfil \"{}\" aplicado no dispositivo." => "Profil \"{}\" appliqué sur l'appareil.",
        "Aplicação de \"{}\" com avisos:" => "Application de \"{}\" avec avertissements :",
        "Perfil \"{}\" aplicado com avisos:" => "Profil \"{}\" appliqué avec avertissements :",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "Profil \"{}\" appliqué — Virtual 7.1/effet non gravés :"
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "installez le paquet de pilote officiel du casque (l'app officielle n'a pas besoin de rester ouverte)"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "pilote du filtre installé mais arrêté — redémarrez le PC ou réinstallez le paquet officiel"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "filtre non attaché à l'appareil — rebranchez le casque ou redémarrez le PC"
        }
        "verifique a conexão do dispositivo" => "vérifiez la connexion de l'appareil",
        "JSON inválido: {}" => "JSON invalide : {}",
        "{} perfil(is) importado(s)." => "{} profil(s) importé(s).",
        "Exportado para {}" => "Exporté vers {}",
        "Ainda não encontrado: {}" => "Toujours introuvable : {}",
        "Erro ao enumerar: {}" => "Erreur d'énumération : {}",
        "EQ lido do dispositivo e aplicado ao perfil em edição." => {
            "EQ lu depuis l'appareil et appliqué au profil en cours d'édition."
        }
        "Falha ao ler EQ do dispositivo." => "Échec de la lecture de l'EQ depuis l'appareil.",
        "Nada para desfazer." => "Rien à annuler.",
        "Falha ao reverter EQ no dispositivo." => "Échec de la restauration de l'EQ sur l'appareil.",
        "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
            "Annulé : EQ restauré et profil précédent réappliqué."
        }
        "EQ revertido (perfil anterior não estava na lista)." => {
            "EQ restauré (le profil précédent ne figurait pas dans la liste)."
        }
        "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
            "EQ restauré sur l'appareil. 7.1/effet ne peuvent pas être relus — réappliquez un profil si nécessaire."
        }
        "Nenhum perfil no arquivo." => "Aucun profil dans le fichier.",
        "Falha ao ler arquivo: {}" => "Échec de la lecture du fichier : {}",
        "Falha ao gravar: {}" => "Échec de l'écriture : {}",
        "Falha ao serializar: {}" => "Échec de la sérialisation : {}",
        "Falha ao salvar config: {}" => "Échec de l'enregistrement de la config : {}",
        "Falha ao serializar config: {}" => "Échec de la sérialisation de la config : {}",
        "Controle de mic indisponível." => "Contrôle du micro indisponible.",
        "Selecione um dispositivo de captura." => "Sélectionnez un appareil de capture.",
        "Microfone ajustado." => "Microphone réglé.",
        "Falha ao ajustar mic — {}" => "Échec du réglage du micro — {}",
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "CAPTAIN Audio 7.1 officiel en cours d'exécution — nécessaire aux écritures ; peut écraser les états de FOHCC."
        },
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "Sélectionnez un profil, relisez le résumé et appliquez-le sur le casque."
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "EQ 5 bandes · gains en dB (±12) · courbe gravée dans le firmware du casque via HID."
        }
        "Bandas" => "Bandes",
        "Presets" => "Préréglages",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "Toutes les bandes à 0 dB — la réponse d'origine du casque, sans coloration."
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "Graves et aigus relevés, médiums reculés — un son plus riche pour la musique et les films."
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "Présence à 1,2k/3,6k Hz — voix et dialogues en avant (appels)."
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "Graves et bas-médiums relevés — plus de corps sans masquer les médiums."
        }
        "3D espacial" => "3D spatial",
        "EQ ativo" => "EQ actif",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "Surround virtuel et réverbération ambiante traités localement par le pilote."
        }
        "Ambiente" => "Ambiance",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "Appareil de capture et de contrôle du micro du système pour le casque."
        }
        "Mudo" => "Muet",
        "Detalhes técnicos" => "Détails techniques",
        "Dispositivo, idioma e informações do aplicativo." => {
            "Appareil, langue et informations de l'application."
        }
        "Perfil ativo" => "Profil actif",
        "Ativo" => "Actif",
        "Tema" => "Thème",
        "Escuro" => "Sombre",
        "Claro" => "Clair",
        "Headset HG23 conectado" => "Casque HG23 connecté",
        "HID + filtro UAExt" => "HID + filtre UAExt",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "Réponse flat = aucune bande renforcée ou atténuée."
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "Courbe personnalisée — appliquez pour graver dans le casque."
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "Les modifications s'appliquent à la session active de l'appareil."
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Via point de terminaison de capture Windows (MMDevice) — réversible, sans modification du firmware."
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "Prêt. Réglez les bandes et cliquez sur Appliquer."
        }
        "Pronto. Ajuste e clique em Aplicar." => "Prêt. Réglez et cliquez sur Appliquer.",
        "Pronto." => "Prêt.",
        "Minimizar na bandeja ao fechar" => {
            "Réduire dans la zone de notification à la fermeture"
        }
        "Iniciar com o sistema" => "Démarrer avec le système",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "Écrire l'EQ du profil \"{}\" dans le headset ?",
        "Curva atual: {}" => "Courbe actuelle : {}",
        "personalizada" => "personnalisée",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "Cela n'applique que l'EQ du profil actuel (5 bandes + marche/arrêt) et le 3D spatial au firmware du headset (HID) — le Virtual 7.1, l'effet d'ambiance et le micro ne sont pas modifiés. Réversible : l'EQ précédent est conservé pour Annuler."
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "EQ du profil \"{}\" appliqué à l'appareil.",
        _ => key,
    }
}
