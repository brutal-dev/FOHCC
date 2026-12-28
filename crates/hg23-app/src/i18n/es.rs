//! Tradução espanhola (ES). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
        // Navegação / chrome.
        "Perfis" => "Perfiles",
        "Equalizador" => "Ecualizador",
        "Espacial" => "Espacial",
        "Microfone" => "Micrófono",
        "Configurações" => "Configuración",
        "Salvar" => "Guardar",
        "Carregar" => "Cargar",
        "Sobre" => "Acerca de",
        // Perfis.
        "Perfil selecionado" => "Perfil seleccionado",
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "Shooters competitivos: pasos y pistas direccionales en foco.",
        "Movies and series: impact, present dialogue, and immersion." => "Películas y series: impacto, diálogo presente e inmersión.",
        "Music: natural balance with soft lows and air." => "Música: equilibrio natural con graves y aire suaves.",
        "Calls and chat: clear voice and reduced background." => "Llamadas y chat: voz clara y fondo reducido.",
        "Lives and recordings: warm gameplay, controlled highs." => "Directos y grabación: gameplay cálido, agudos controlados.",
        "Perfil customizado: criado ou importado por você." => "Perfil personalizado: creado o importado por ti.",
        "Nome:" => "Nombre:",
        "+ Novo" => "+ Nuevo",
        "Duplicar" => "Duplicar",
        "Importar JSON" => "Importar JSON",
        "Exportar JSON" => "Exportar JSON",
        "Aplicar no dispositivo" => "Aplicar en el dispositivo",
        "Desfazer" => "Deshacer",
        "Excluir" => "Eliminar",
        "Restaurar padrão" => "Restaurar valores predeterminados",
        "ligado" => "activado",
        "desligado" => "desactivado",
        "Efeito:" => "Efecto:",
        // Equalizador.
        "Equalizador de 5 bandas" => "Ecualizador de 5 bandas",
        "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
            "Ganancias en dB (rango ±12). La curva se graba en el firmware del auricular vía HID."
        }
        "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
            "\"3D\" = procesamiento espacial de la marca (bit 4 de 0x129 + bit 7 de 0x18a en el firmware), como en la aplicación original."
        }
        "Ler do dispositivo" => "Leer del dispositivo",
        // Espacial.
        "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
            "Surround virtual 7.1 procesado por el filtro de audio (UAExt) del controlador."
        }
        "Efeito ambiental" => "Efecto ambiental",
        "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
            "Reverb espacial procesado por el filtro de audio. Elija el entorno."
        }
        "Nenhum" => "Ninguno",
        "Teatro" => "Teatro",
        "Banheiro" => "Baño",
        "Sala de Estar" => "Sala de Estar",
        "Galeria de Pedra" => "Galería de Piedra",
        "Sem reverb — áudio direto do headset." => "Sin reverb — audio directo del auricular.",
        "Teatro: sala grande de projeção, reverberação ampla." => "Teatro: sala grande de proyección, reverberación amplia.",
        "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "Baño: reflexiones rápidas y brillantes (reverb corto).",
        "Sala de estar: ambiente doméstico acolhedor." => "Sala de estar: entorno doméstico acogedor.",
        "Galeria de pedra: eco longo e espaçoso." => "Galería de piedra: eco largo y espacioso.",
        "Filtro de áudio (UAExt) disponível" => "Filtro de audio (UAExt) disponible",
        "Filtro de áudio indisponível — {}" => "Filtro de audio no disponible — {}",
        "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
            "Filtro de audio no disponible — no se grabarán 7.1/efecto"
        }
        // Microfone.
        "Dispositivo de captura" => "Dispositivo de captura",
        "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
            "El micrófono del auricular se identifica por el VID/PID de la interfaz USB (la misma detección que el SDK oficial)."
        }
        "— nenhum dispositivo —" => "— ningún dispositivo —",
        "(padrão)" => "(predeterminado)",
        "Controle do microfone" => "Control del micrófono",
        "Volume:" => "Volumen:",
        "Microfone mudo" => "Micrófono silenciado",
        "Mic mudo" => "Mic silenciado",
        "Ler do sistema" => "Leer del sistema",
        "Aplicar agora no sistema" => "Aplicar ahora en el sistema",
        "Atualizar" => "Actualizar",
        "ativo" => "activo",
        "Conectado" => "Conectado",
        "Desconectado" => "Desconectado",
        "MUDO" => "SILENCIADO",
        "No sistema agora: {}% · {}" => "En el sistema ahora: {}% · {}",
        "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
            "Control vía endpoint de captura de Windows (familia MMDevice — la misma ruta COM que usa la aplicación oficial): volumen/silencio de captura, 100 % reversible y sin registros en el auricular."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
            "La original también expone Gain/Mute/Boost del mezclador USB del dispositivo (ruta winmm); el rebuild mantiene el endpoint por ser totalmente reversible — pendiente en la hoja de ruta."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
            "La original también expone Gain/Mute/Boost del mezclador USB del dispositivo (ruta winmm); verificado: en este controlador el mezclador solo tiene los controles estándar (silencio/volumen), sin Gain/Boost del fabricante — el endpoint sigue siendo la ruta de la aplicación; el mezclador queda como complemento en la CLI (`micmix`)."
        }
        // Configurações.
        "Dispositivo" => "Dispositivo",
        "Headset HG23 conectado (HID + filtro UAExt)" => "Auricular HG23 conectado (HID + filtro UAExt)",
        "Headset não encontrado" => "Auricular no encontrado",
        "Reconectar" => "Reconectar",
        "Detalhe: {}" => "Detalle: {}",
        "Filtro: {}" => "Filtro: {}",
        "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
            "FOHCC — Fantech Octane HG23 Control Center — control de audio sin firmware modificado; reconstrucción independiente."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
            "RGB: los LEDs de este firmware no son controlables por software (espacio de registros MCU vacío, incluso para la DLL oficial). Por eso no hay página de iluminación."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
            "RGB: los LEDs de este firmware no son controlables por software (espacio de registros MCU vacío, incluso para la DLL oficial); el encendido/apagado del LED es mediante un botón físico del auricular. Por eso no hay página de iluminación."
        }
        "Processo alvo:" => "Proceso destino:",
        "ex.: cs2.exe ou caminho…" => "p. ej.: cs2.exe o ruta completa…",
        "Procurar…" => "Examinar…",
        "Perfil \"{}\" associado a {} em primeiro plano." => {
            "Perfil \"{}\" asociado a {} en primer plano."
        }
        "Trocar de página em segundo plano" => "Cambiar de página en segundo plano",
        "Versão do app: {}." => "Versión de la app: {}.",
        "Desenvolvido por @brutal-dev." => "Desarrollado por @brutal-dev.",
        "Atalhos de teclado" => "Atajos de teclado",
        "Alternar entre páginas" => "Alternar entre páginas",
        "Salvar perfil" => "Guardar perfil",
        "Abrir FOHCC" => "Abrir FOHCC",
        "Sair" => "Salir",
        "Perfil:" => "Perfil:",
        "(ativo)" => "(activo)",
        "Desfazer última aplicação" => "Deshacer la última aplicación",
        "Idioma" => "Idioma",
        "Perfil {}" => "Perfil {}",
        "{} (cópia)" => "{} (copia)",
        "Idioma alterado." => "Idioma cambiado.",
        "mudo" => "silenciado",
        "Excluir perfil" => "Eliminar perfil",
        "Reaplicar perfil" => "Reaplicar perfil",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "¿Grabar el perfil \"{}\" en el auricular?",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "Esto escribe EQ en el firmware (HID) y 7.1/efecto en el filtro de audio. Es reversible: el EQ anterior se conserva para Deshacer."
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "El CAPTAIN Audio 7.1 oficial está en ejecución — las escritas valdrán; también puede sobrescribir el estado de FOHCC."
        }
        "Confirmar" => "Confirmar",
        "Cancelar" => "Cancelar",
        "Excluir o perfil \"{}\"?" => "¿Eliminar el perfil \"{}\"?",
        "Restaurar os perfis para o padrão de fábrica?" => "¿Restaurar los perfiles a los valores de fábrica?",
        "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
            "Esto reemplaza la lista actual de perfiles por los presets (FPS, Cinema, Música, Voz, Streaming)."
        }
        "Restaurar" => "Restaurar",
        "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
            "Dispositivo reconectado. ¿Reaplicar el perfil \"{}\" en el auricular?"
        }
        "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
            "El EQ es volátil: un reinicio de energía lo restablece a flat. Reaplicar graba el perfil activo (EQ/3D/7.1/efecto/micrófono) con confirmación."
        }
        "Reaplicar" => "Reaplicar",
        "Agora não" => "Ahora no",
        "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
            "Control de audio no oficial (rebuild independiente) para el auricular Fantech HG23 Octane."
        }
        "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
            "No modifica el firmware; tema rojo/negro modernizado con marca propia."
        }
        "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
            "Verificación empírica: docs/EMPIRICAL_VERIFICATION.md."
        }
        "Fechar" => "Cerrar",
        // Status.
        "Pronto. Selecione um perfil e clique em Aplicar." => {
            "Listo. Seleccione un perfil y pulse Aplicar."
        }
        "Perfil salvo." => "Perfil guardado.",
        "Perfil criado." => "Perfil creado.",
        "Perfil excluído." => "Perfil eliminado.",
        "É preciso manter ao menos um perfil." => "Se debe mantener al menos un perfil.",
        "Perfis restaurados para o padrão de fábrica." => "Perfiles restaurados a los valores de fábrica.",
        "Dispositivo conectado." => "Dispositivo conectado.",
        "Dispositivo reconectado." => "Dispositivo reconectado.",
        "Headset desconectado." => "Auricular desconectado.",
        "Dispositivo não conectado." => "Dispositivo no conectado.",
        "Dispositivo indisponível: {}" => "Dispositivo no disponible: {}",
        "desconhecido" => "desconocido",
        "Perfil \"{}\" aplicado no dispositivo." => "Perfil \"{}\" aplicado en el dispositivo.",
        "Aplicação de \"{}\" com avisos:" => "Aplicación de \"{}\" con advertencias:",
        "Perfil \"{}\" aplicado com avisos:" => "Perfil \"{}\" aplicado con advertencias:",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "Perfil \"{}\" aplicado — Virtual 7.1/efecto no grabados:"
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "instale el paquete de driver oficial del headset (la app oficial no necesita permanecer abierta)"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "driver del filtro instalado pero detenido — reinicie el PC o reinstale el paquete oficial"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "filtro no adjuntado al dispositivo — reconecte el headset o reinicie el PC"
        }
        "verifique a conexão do dispositivo" => "verifique la conexión del dispositivo",
        "JSON inválido: {}" => "JSON no válido: {}",
        "{} perfil(is) importado(s)." => "{} perfiles importados.",
        "Exportado para {}" => "Exportado a {}",
        "Ainda não encontrado: {}" => "Todavía no encontrado: {}",
        "Erro ao enumerar: {}" => "Error al enumerar: {}",
        "EQ lido do dispositivo e aplicado ao perfil em edição." => {
            "EQ leído del dispositivo y aplicado al perfil en edición."
        }
        "Falha ao ler EQ do dispositivo." => "Error al leer el EQ del dispositivo.",
        "Nada para desfazer." => "Nada que deshacer.",
        "Falha ao reverter EQ no dispositivo." => "Error al revertir el EQ en el dispositivo.",
        "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
            "Deshecho: EQ revertido y perfil anterior reaplicado."
        }
        "EQ revertido (perfil anterior não estava na lista)." => {
            "EQ revertido (el perfil anterior no estaba en la lista)."
        }
        "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
            "EQ revertido en el dispositivo. 7.1/efecto no se pueden volver a leer — reaplique un perfil si es necesario."
        }
        "Nenhum perfil no arquivo." => "Ningún perfil en el archivo.",
        "Falha ao ler arquivo: {}" => "Error al leer el archivo: {}",
        "Falha ao gravar: {}" => "Error al grabar: {}",
        "Falha ao serializar: {}" => "Error al serializar: {}",
        "Falha ao salvar config: {}" => "Error al guardar la configuración: {}",
        "Falha ao serializar config: {}" => "Error al serializar la configuración: {}",
        "Controle de mic indisponível." => "Control de micrófono no disponible.",
        "Selecione um dispositivo de captura." => "Seleccione un dispositivo de captura.",
        "Microfone ajustado." => "Micrófono ajustado.",
        "Falha ao ajustar mic — {}" => "Error al ajustar el micrófono — {}",
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "CAPTAIN Audio 7.1 oficial en ejecución — necesario para que las escritas valgan; puede sobrescribir estados de FOHCC."
        },
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "Seleccione un perfil, revise el resumen y aplíquelo en el auricular."
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "EQ de 5 bandas · ganancias en dB (±12) · curva grabada en el firmware del auricular vía HID."
        }
        "Bandas" => "Bandas",
        "Presets" => "Presets",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "Todas las bandas en 0 dB — la respuesta original del headset, sin coloración."
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "Graves y agudos elevados, medios retirados — un sonido más corpulento para música y películas."
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "Presencia en 1,2k/3,6k Hz — voces y diálogos al frente (llamadas)."
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "Graves y medios-graves elevados — más cuerpo sin tapar los medios."
        }
        "3D espacial" => "3D espacial",
        "EQ ativo" => "EQ activo",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "Surround virtual y reverb ambiental procesados localmente por el controlador."
        }
        "Ambiente" => "Entorno",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "Dispositivo de captura y control del micrófono del sistema para el auricular."
        }
        "Mudo" => "Silenciado",
        "Detalhes técnicos" => "Detalles técnicos",
        "Dispositivo, idioma e informações do aplicativo." => {
            "Dispositivo, idioma e información de la aplicación."
        }
        "Perfil ativo" => "Perfil activo",
        "Ativo" => "Activo",
        "Tema" => "Tema",
        "Escuro" => "Oscuro",
        "Claro" => "Claro",
        "Headset HG23 conectado" => "Auricular HG23 conectado",
        "HID + filtro UAExt" => "HID + filtro UAExt",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "Respuesta flat = ninguna banda reforzada o atenuada."
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "Curva personalizada — aplique para grabar en el auricular."
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "Los cambios valen para la sesión activa del dispositivo."
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Vía endpoint de captura de Windows (MMDevice) — reversible, sin cambios de firmware."
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "Listo. Ajuste las bandas y pulse Aplicar."
        }
        "Pronto. Ajuste e clique em Aplicar." => {
            "Listo. Ajuste y pulse Aplicar."
        }
        "Pronto." => "Listo.",
        "Minimizar na bandeja ao fechar" => "Minimizar en la bandeja al cerrar",
        "Iniciar com o sistema" => "Iniciar con el sistema",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "¿Grabar el EQ del perfil \"{}\" en el headset?",
        "Curva atual: {}" => "Curva actual: {}",
        "personalizada" => "personalizada",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "Esto aplica solo el EQ del perfil actual (5 bandas + encendido/apagado) y el 3D espacial al firmware del headset (HID) — el Virtual 7.1, el efecto ambiental y el micrófono no se modifican. Reversible: el EQ anterior se conserva para Deshacer."
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "EQ del perfil \"{}\" aplicado al dispositivo.",
        _ => key,
    }
}
