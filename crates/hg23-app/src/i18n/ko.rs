//! Tradução coreana (KO). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
        // Navegação / chrome.
        "Perfis" => "프로필",
        "Equalizador" => "이퀄라이저",
        "Espacial" => "공간",
        "Microfone" => "마이크",
        "Configurações" => "설정",
        "Salvar" => "저장",
        "Carregar" => "불러오기",
        "Sobre" => "앱 정보",
        // Perfis.
        "Perfil selecionado" => "선택된 프로필",
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "경쟁적 슈터: 발소리와 방향 단서에 집중.",
        "Movies and series: impact, present dialogue, and immersion." => "영화와 시리즈: 임팩트, 명백한 대사, 몰입감.",
        "Music: natural balance with soft lows and air." => "음악: 자연스러운 균형, 부드러운 저음과 공기감.",
        "Calls and chat: clear voice and reduced background." => "통화와 채팅: 또렷한 목소리, 줄어든 배경 소음.",
        "Lives and recordings: warm gameplay, controlled highs." => "라이브와 녹화: 따뜻한 게임 사운드, 제어된 고음.",
        "Perfil customizado: criado ou importado por você." => "사용자 정의 프로필: 직접 만들거나 가져온 프로필.",
        "Nome:" => "이름:",
        "+ Novo" => "+ 새로 만들기",
        "Duplicar" => "복제",
        "Importar JSON" => "JSON 가져오기",
        "Exportar JSON" => "JSON 내보내기",
        "Aplicar no dispositivo" => "장치에 적용",
        "Desfazer" => "실행 취소",
        "Excluir" => "삭제",
        "Restaurar padrão" => "기본값 복원",
        "ligado" => "켜짐",
        "desligado" => "꺼짐",
        "Efeito:" => "이펙트:",
        // Equalizador.
        "Equalizador de 5 bandas" => "5밴드 이퀄라이저",
        "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
            "dB 게인(±12 범위). 곡선은 HID를 통해 헤드셋 펌웨어에 기록됩니다."
        }
        "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
            "\"3D\" = 브랜드의 공간 처리(펌웨어의 0x129 비트 4 + 0x18a 비트 7). 원본 앱과 동일합니다."
        }
        "Ler do dispositivo" => "장치에서 읽기",
        // Espacial.
        "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
            "드라이버의 오디오 필터(UAExt)로 처리되는 가상 7.1 서라운드."
        }
        "Efeito ambiental" => "환경 이펙트",
        "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
            "오디오 필터로 처리되는 공간 리버브. 환경을 선택하세요."
        }
        "Nenhum" => "없음",
        "Teatro" => "극장",
        "Banheiro" => "욕실",
        "Sala de Estar" => "거실",
        "Galeria de Pedra" => "석조 갤러리",
        "Sem reverb — áudio direto do headset." => "리버브 없음 — 헤드셋의 다이렉트 오디오.",
        "Teatro: sala grande de projeção, reverberação ampla." => "극장: 대형 상영관, 넓은 잔향.",
        "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "욕실: 빠르고 밝은 반사(짧은 리버브).",
        "Sala de estar: ambiente doméstico acolhedor." => "거실: 아늑한 가정 환경.",
        "Galeria de pedra: eco longo e espaçoso." => "석조 갤러리: 길고 넓은 에코.",
        "Filtro de áudio (UAExt) disponível" => "오디오 필터(UAExt) 사용 가능",
        "Filtro de áudio indisponível — {}" => "오디오 필터를 사용할 수 없음 — {}",
        "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
            "오디오 필터를 사용할 수 없음 — 7.1/이펙트가 기록되지 않습니다"
        }
        // Microfone.
        "Dispositivo de captura" => "캡처 장치",
        "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
            "헤드셋 마이크는 USB 인터페이스의 VID/PID로 식별됩니다(공식 SDK와 동일한 매칭 방식)."
        }
        "— nenhum dispositivo —" => "— 장치 없음 —",
        "(padrão)" => "(기본값)",
        "Controle do microfone" => "마이크 제어",
        "Volume:" => "볼륨:",
        "Microfone mudo" => "음소거됨",
        "Mic mudo" => "마이크 음소거",
        "Ler do sistema" => "시스템에서 읽기",
        "Aplicar agora no sistema" => "지금 시스템에 적용",
        "Atualizar" => "새로고침",
        "ativo" => "활성",
        "Conectado" => "연결됨",
        "Desconectado" => "연결 해제됨",
        "MUDO" => "음소거",
        "No sistema agora: {}% · {}" => "현재 시스템: {}% · {}",
        "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
            "Windows 캡처 엔드포인트(MMDevice 패밀리 — 공식 앱과 동일한 COM 경로)로 제어: 캡처 볼륨/음소거, 100% 되돌릴 수 있고 헤드셋 레지스터를 건드리지 않습니다."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
            "원본 앱은 장치의 USB 믹서 Gain/Mute/Boost도 노출합니다(winmm 경로). 이 리빌드는 완전히 되돌릴 수 있어 엔드포인트를 유지합니다 — 로드맵 항목입니다."
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
            "원본 앱은 장치의 USB 믹서 Gain/Mute/Boost도 노출합니다(winmm 경로). 확인 결과: 이 드라이버의 믹서에는 표준 컨트롤(음소거/볼륨)만 있고 제조사 Gain/Boost는 없습니다 — 엔드포인트가 앱의 경로로 유지됩니다. 믹서는 CLI 보완 기능으로 남습니다(`micmix`)."
        }
        // Configurações.
        "Dispositivo" => "장치",
        "Headset HG23 conectado (HID + filtro UAExt)" => "HG23 헤드셋 연결됨(HID + UAExt 필터)",
        "Headset não encontrado" => "헤드셋을 찾을 수 없음",
        "Reconectar" => "다시 연결",
        "Detalhe: {}" => "세부 정보: {}",
        "Filtro: {}" => "필터: {}",
        "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
            "FOHCC — Fantech Octane HG23 Control Center — 펌웨어 수정 없는 오디오 제어. 독립적인 리빌드입니다."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
            "RGB: 이 펌웨어의 LED는 소프트웨어로 제어할 수 없습니다(MCU 레지스터 공간이 비어 있음, 공식 DLL도 동일). 따라서 조명 페이지가 없습니다."
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
            "RGB: 이 펌웨어의 LED는 소프트웨어로 제어할 수 없습니다(MCU 레지스터 공간이 비어 있음, 공식 DLL도 동일). LED 켜기/끄기는 헤드셋의 물리 버튼입니다. 따라서 조명 페이지가 없습니다."
        }
        "Processo alvo:" => "대상 프로세스:",
        "ex.: cs2.exe ou caminho…" => "예: cs2.exe 또는 경로…",
        "Procurar…" => "찾아보기…",
        "Perfil \"{}\" associado a {} em primeiro plano." => {
            "프로필 \"{}\"이(가) 포그라운드의 {}에 연결되었습니다."
        }
        "Trocar de página em segundo plano" => "백그라운드에서 페이지 전환",
        "Versão do app: {}." => "앱 버전: {}.",
        "Desenvolvido por @brutal-dev." => "@brutal-dev 개발.",
        "Atalhos de teclado" => "키보드 단축키",
        "Alternar entre páginas" => "페이지 전환",
        "Salvar perfil" => "프로필 저장",
        "Abrir FOHCC" => "FOHCC 열기",
        "Sair" => "종료",
        "Perfil:" => "프로필:",
        "(ativo)" => "(활성)",
        "Desfazer última aplicação" => "마지막 적용 실행 취소",
        "Idioma" => "언어",
        "Perfil {}" => "프로필 {}",
        "{} (cópia)" => "{} (사본)",
        "Idioma alterado." => "언어가 변경되었습니다.",
        "mudo" => "음소거",
        "Excluir perfil" => "프로필 삭제",
        "Reaplicar perfil" => "프로필 다시 적용",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "프로필 \"{}\"을(를) 헤드셋에 기록할까요?",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "EQ는 펌웨어(HID)에, 7.1/이펙트는 오디오 필터에 기록됩니다. 되돌릴 수 있습니다: 이전 EQ는 실행 취소용으로 보존됩니다."
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "공식 CAPTAIN Audio 7.1이 실행 중입니다 — 쓰기가 적용되지만 FOHCC 상태를 덮어쓸 수도 있습니다."
        }
        "Confirmar" => "확인",
        "Cancelar" => "취소",
        "Excluir o perfil \"{}\"?" => "프로필 \"{}\"을(를) 삭제할까요?",
        "Restaurar os perfis para o padrão de fábrica?" => "프로필을 공장 기본값으로 복원할까요?",
        "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
            "현재 프로필 목록을 프리셋(FPS, Cinema, Música, Voz, Streaming)으로 대체합니다."
        }
        "Restaurar" => "복원",
        "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
            "장치가 다시 연결되었습니다. 프로필 \"{}\"을(를) 헤드셋에 다시 적용할까요?"
        }
        "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
            "EQ는 휘발성이어서 전원을 껐다 켜면 평탄 상태로 초기화됩니다. 다시 적용하면 확인 후 활성 프로필(EQ/3D/7.1/이펙트/마이크)을 기록합니다."
        }
        "Reaplicar" => "다시 적용",
        "Agora não" => "나중에",
        "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
            "Fantech HG23 Octane 헤드셋용 비공식 오디오 제어(독립 리빌드)입니다."
        }
        "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
            "펌웨어를 수정하지 않으며, 전용 마크가 있는 붉은색/검은색 모던 테마입니다."
        }
        "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
            "실증 검증: docs/EMPIRICAL_VERIFICATION.md."
        }
        "Fechar" => "닫기",
        // Status.
        "Pronto. Selecione um perfil e clique em Aplicar." => {
            "준비 완료. 프로필을 선택하고 적용을 클릭하세요."
        }
        "Perfil salvo." => "프로필을 저장했습니다.",
        "Perfil criado." => "프로필을 만들었습니다.",
        "Perfil excluído." => "프로필을 삭제했습니다.",
        "É preciso manter ao menos um perfil." => "최소 하나의 프로필은 유지해야 합니다.",
        "Perfis restaurados para o padrão de fábrica." => "프로필을 공장 기본값으로 복원했습니다.",
        "Dispositivo conectado." => "장치가 연결되었습니다.",
        "Dispositivo reconectado." => "장치가 다시 연결되었습니다.",
        "Headset desconectado." => "헤드셋이 연결 해제되었습니다.",
        "Dispositivo não conectado." => "장치가 연결되지 않았습니다.",
        "Dispositivo indisponível: {}" => "장치를 사용할 수 없음: {}",
        "desconhecido" => "알 수 없음",
        "Perfil \"{}\" aplicado no dispositivo." => "프로필 \"{}\"을(를) 장치에 적용했습니다.",
        "Aplicação de \"{}\" com avisos:" => "\"{}\" 적용 경고:",
        "Perfil \"{}\" aplicado com avisos:" => "\"{}\" 프로필 적용됨 (경고):",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "\"{}\" 프로필 적용됨 — Virtual 7.1/효과 기록 안 함:"
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "헤드셋 공식 드라이버 패키지를 설치하세요 (공식 앱을 열어 둘 필요 없음)"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "필터 드라이버는 설치돼 있었으나 중지됨 — PC를 재부팅하거나 공식 패키지를 재설치하세요"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "필터가 장치에 연결되지 않음 — 헤드셋을 다시 연결하거나 PC를 재부팅하세요"
        }
        "verifique a conexão do dispositivo" => "장치 연결을 확인하세요",
        "JSON inválido: {}" => "잘못된 JSON: {}",
        "{} perfil(is) importado(s)." => "프로필 {}개를 가져왔습니다.",
        "Exportado para {}" => "{}(으)로 내보냄",
        "Ainda não encontrado: {}" => "아직 찾지 못함: {}",
        "Erro ao enumerar: {}" => "열거 오류: {}",
        "EQ lido do dispositivo e aplicado ao perfil em edição." => {
            "장치에서 EQ를 읽어 편집 중인 프로필에 적용했습니다."
        }
        "Falha ao ler EQ do dispositivo." => "장치에서 EQ를 읽지 못했습니다.",
        "Nada para desfazer." => "실행 취소할 항목이 없습니다.",
        "Falha ao reverter EQ no dispositivo." => "장치에서 EQ를 되돌리지 못했습니다.",
        "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
            "실행 취소됨: EQ를 되돌리고 이전 프로필을 다시 적용했습니다."
        }
        "EQ revertido (perfil anterior não estava na lista)." => {
            "EQ를 되돌렸습니다(이전 프로필이 목록에 없었습니다)."
        }
        "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
            "장치에서 EQ를 되돌렸습니다. 7.1/이펙트는 다시 읽을 수 없습니다 — 필요하면 프로필을 다시 적용하세요."
        }
        "Nenhum perfil no arquivo." => "파일에 프로필이 없습니다.",
        "Falha ao ler arquivo: {}" => "파일 읽기 실패: {}",
        "Falha ao gravar: {}" => "쓰기 실패: {}",
        "Falha ao serializar: {}" => "직렬화 실패: {}",
        "Falha ao salvar config: {}" => "설정 저장 실패: {}",
        "Falha ao serializar config: {}" => "설정 직렬화 실패: {}",
        "Controle de mic indisponível." => "마이크 제어를 사용할 수 없습니다.",
        "Selecione um dispositivo de captura." => "캡처 장치를 선택하세요.",
        "Microfone ajustado." => "마이크를 조정했습니다.",
        "Falha ao ajustar mic — {}" => "마이크 조정 실패 — {}",
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "공식 CAPTAIN Audio 7.1 실행 중 — 쓰기 적용에 필요; FOHCC 상태를 덮어쓸 수 있습니다."
        },
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "프로필을 선택하고 요약을 검토한 후 헤드셋에 적용하세요."
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "5밴드 EQ · dB 게인(±12) · 곡선은 HID를 통해 헤드셋 펌웨어에 기록"
        }
        "Bandas" => "밴드",
        "Presets" => "프리셋",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "모든 밴드 0 dB — 헤드셋 본래의 응답을 그대로, 착색 없이."
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "저음과 고음을 올리고 중음부를 내림 — 음악과 영화에 더 풍성한 소리."
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "1.2k/3.6k Hz 강조 — 목소리와 대사를 앞에 (통화용)."
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "저음과 저중음부를 올림 — 중음부를 가리지 않고 볼륨감을 더함."
        }
        "3D espacial" => "3D 공간",
        "EQ ativo" => "EQ 활성",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "드라이버에서 로컬로 처리되는 가상 서라운드와 환경 리버브."
        }
        "Ambiente" => "환경",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "헤드셋용 시스템 마이크 캡처 및 제어 장치."
        }
        "Mudo" => "음소거",
        "Detalhes técnicos" => "기술 세부 정보",
        "Dispositivo, idioma e informações do aplicativo." => "장치, 언어, 앱 정보.",
        "Perfil ativo" => "활성 프로필",
        "Ativo" => "활성",
        "Tema" => "테마",
        "Escuro" => "다크",
        "Claro" => "라이트",
        "Headset HG23 conectado" => "HG23 헤드셋 연결됨",
        "HID + filtro UAExt" => "HID + UAExt 필터",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "평탄한 응답 = 어느 밴드도 강조/컷 없음."
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "커스텀 곡선 — 적용하면 헤드셋에 기록됩니다."
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "변경 내용은 장치의 활성 세션에 적용됩니다."
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Windows 캡처 엔드포인트(MMDevice) 경유 — 되돌릴 수 있으며, 펌웨어 변경 없음."
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "준비 완료. 밴드를 조정하고 적용을 클릭하세요."
        }
        "Pronto. Ajuste e clique em Aplicar." => {
            "준비 완료. 조정하고 적용을 클릭하세요."
        }
        "Pronto." => "준비 완료.",
        "Minimizar na bandeja ao fechar" => "닫을 때 트레이로 최소화",
        "Iniciar com o sistema" => "시스템과 함께 시작",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "프로필 \"{}\"의 EQ를 헤드셋에 기록할까요?",
        "Curva atual: {}" => "현재 커브: {}",
        "personalizada" => "사용자 지정",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "현재 프로필의 EQ(5밴드 + 켜기/끄기)와 3D 공간 사운드만 헤드셋 펌웨어(HID)에 적용합니다 — Virtual 7.1, 환경 효과, 마이크는 변경되지 않습니다. 되돌리기 가능: 이전 EQ는「실행 취소」에 보존됩니다."
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "프로필 \"{}\"의 EQ를 기기에 적용했습니다.",
        _ => key,
    }
}
