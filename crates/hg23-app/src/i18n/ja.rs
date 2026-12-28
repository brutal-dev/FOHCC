//! Tradução japonesa (JA). Chaves = strings pt-BR da UI.

pub fn tr(key: &'static str) -> &'static str {
    match key {
        // Navegação / chrome.
        "Perfis" => "プロファイル",
        "Equalizador" => "イコライザー",
        "Espacial" => "空間",
        "Microfone" => "マイク",
        "Configurações" => "設定",
        "Salvar" => "保存",
        "Carregar" => "読み込み",
        "Sobre" => "このアプリについて",
        // Perfis.
        "Perfil selecionado" => "選択中のプロファイル",
        // Uso prático do perfil (descrição abaixo da seleção).
        "Competitive shooters: footsteps and directional cues in focus." => "対戦型FPS：足音と方向感覚を重視。",
        "Movies and series: impact, present dialogue, and immersion." => "映画とドラマ：迫力ある低域、明瞭なセリフ、没入感。",
        "Music: natural balance with soft lows and air." => "音楽：自然なバランス、柔らかい低域と空気感。",
        "Calls and chat: clear voice and reduced background." => "通話とチャット：クリアな声、抑えられた背景ノイズ。",
        "Lives and recordings: warm gameplay, controlled highs." => "配信と録画：温かみのあるゲーム音、抑制された高域。",
        "Perfil customizado: criado ou importado por você." => "カスタムプロファイル：作成またはインポートしたもの。",
        "Nome:" => "名前：",
        "+ Novo" => "+ 新規",
        "Duplicar" => "複製",
        "Importar JSON" => "JSONをインポート",
        "Exportar JSON" => "JSONをエクスポート",
        "Aplicar no dispositivo" => "デバイスに適用",
        "Desfazer" => "元に戻す",
        "Excluir" => "削除",
        "Restaurar padrão" => "デフォルトに戻す",
        "ligado" => "オン",
        "desligado" => "オフ",
        "Efeito:" => "エフェクト：",
        // Equalizador.
        "Equalizador de 5 bandas" => "5バンド・イコライザー",
        "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID." => {
            "dBゲイン（±12の範囲）。カーブはHID経由でヘッドセットのファームウェアに書き込まれます。"
        }
        "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original." => {
            "\"3D\" = メーカーの空間処理（ファームウェアの0x129ビット4 + 0x18aビット7）。元のアプリと同じです。"
        }
        "Ler do dispositivo" => "デバイスから読み込む",
        // Espacial.
        "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver." => {
            "ドライバーのオーディオフィルター（UAExt）で処理される仮想7.1サラウンド。"
        }
        "Efeito ambiental" => "環境エフェクト",
        "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente." => {
            "オーディオフィルターで処理される空間リバーブ。環境を選択してください。"
        }
        "Nenhum" => "なし",
        "Teatro" => "シアター",
        "Banheiro" => "バスルーム",
        "Sala de Estar" => "リビング",
        "Galeria de Pedra" => "石のギャラリー",
        "Sem reverb — áudio direto do headset." => "リバーブなし — ヘッドセットからのダイレクトオーディオ。",
        "Teatro: sala grande de projeção, reverberação ampla." => "シアター：大きな上映ホール、広々とした残響。",
        "Banheiro: reflexos rápidos e brilhantes (reverb curto)." => "バスルーム：速く明るい反射（短いリバーブ）。",
        "Sala de estar: ambiente doméstico acolhedor." => "リビング：居心地のよい家庭環境。",
        "Galeria de pedra: eco longo e espaçoso." => "石のギャラリー：長く広々としたエコー。",
        "Filtro de áudio (UAExt) disponível" => "オーディオフィルター（UAExt）利用可能",
        "Filtro de áudio indisponível — {}" => "オーディオフィルター利用不可 — {}",
        "Filtro de áudio indisponível — 7.1/efeito não serão gravados" => {
            "オーディオフィルター利用不可 — 7.1/エフェクトは書き込まれません"
        }
        // Microfone.
        "Dispositivo de captura" => "キャプチャデバイス",
        "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)." => {
            "ヘッドセットのマイクはUSBインターフェースのVID/PIDで識別されます（公式SDKと同じ一致方式）。"
        }
        "— nenhum dispositivo —" => "— デバイスなし —",
        "(padrão)" => "（デフォルト）",
        "Controle do microfone" => "マイク制御",
        "Volume:" => "音量：",
        "Microfone mudo" => "ミュート中",
        "Mic mudo" => "マイクミュート",
        "Ler do sistema" => "システムから読み込む",
        "Aplicar agora no sistema" => "今すぐシステムに適用",
        "Atualizar" => "更新",
        "ativo" => "アクティブ",
        "Conectado" => "接続済み",
        "Desconectado" => "切断済み",
        "MUDO" => "ミュート",
        "No sistema agora: {}% · {}" => "現在のシステム：{}% · {}",
        "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset." => {
            "Windowsのキャプチャエンドポイント（MMDeviceファミリー — 公式アプリと同じCOMパス）経由で制御：キャプチャの音量/ミュート、100%元に戻せ、ヘッドセットのレジスタには書き込みません。"
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); o rebuild mantém o endpoint por ser totalmente reversível — pendência no roadmap." => {
            "元のアプリはデバイスのUSBミキサーのGain/Mute/Boostも公開します（winmmパス）。このリビルドはエンドポイントを維持しています — 完全に戻せるためです。ロードマップの対応事項です。"
        }
        "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)." => {
            "元のアプリはデバイスのUSBミキサーのGain/Mute/Boostも公開します（winmmパス）。検証済み：このドライバーのミキサーには標準コントロール（ミュート/音量）のみがあり、メーカーのGain/Boostはありません — エンドポイントがアプリのメインパスのままです。ミキサーはCLIの補完機能として残します（`micmix`）。"
        }
        // Configurações.
        "Dispositivo" => "デバイス",
        "Headset HG23 conectado (HID + filtro UAExt)" => "HG23ヘッドセット接続済み（HID + UAExtフィルター）",
        "Headset não encontrado" => "ヘッドセットが見つかりません",
        "Reconectar" => "再接続",
        "Detalhe: {}" => "詳細：{}",
        "Filtro: {}" => "フィルター：{}",
        "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente." => {
            "FOHCC — Fantech Octane HG23 Control Center — ファームウェアを改造しないオーディオ制御。独立したリビルドです。"
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial). Por isso não há página de iluminação." => {
            "RGB：このファームウェアのLEDはソフトウェアで制御できません（MCUレジスタ空間が空、公式DLLも同様）。そのため照明ページはありません。"
        }
        "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação." => {
            "RGB：このファームウェアのLEDはソフトウェアで制御できません（MCUレジスタ空間が空、公式DLLも同様）。LEDのオン/オフはヘッドセットの物理ボタンです。そのため照明ページはありません。"
        }
        "Processo alvo:" => "ターゲットプロセス：",
        "ex.: cs2.exe ou caminho…" => "例：cs2.exe またはパス…",
        "Procurar…" => "参照…",
        "Perfil \"{}\" associado a {} em primeiro plano." => {
            "プロファイル \"{}\" をフォアグラウンドの {} に関連付けました。"
        }
        "Trocar de página em segundo plano" => "バックグラウンドでページ切り替え",
        "Versão do app: {}." => "アプリのバージョン：{}。",
        "Desenvolvido por @brutal-dev." => "@brutal-dev 開発。",
        "Atalhos de teclado" => "キーボードショートカット",
        "Alternar entre páginas" => "ページ切り替え",
        "Salvar perfil" => "プロファイルを保存",
        "Abrir FOHCC" => "FOHCCを開く",
        "Sair" => "終了",
        "Perfil:" => "プロファイル：",
        "(ativo)" => "（アクティブ）",
        "Desfazer última aplicação" => "最後の適用を取り消す",
        "Idioma" => "言語",
        "Perfil {}" => "プロファイル {}",
        "{} (cópia)" => "{}（コピー）",
        "Idioma alterado." => "言語を変更しました。",
        "mudo" => "ミュート",
        "Excluir perfil" => "プロファイルを削除",
        "Reaplicar perfil" => "プロファイルを再適用",
        // Diálogos.
        "Gravar o perfil \"{}\" no headset?" => "プロファイル \"{}\" をヘッドセットに書き込みますか？",
        "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer." => {
            "EQをファームウェア（HID）に、7.1/エフェクトをオーディオフィルターに書き込みます。元に戻せます：前のEQは「元に戻す」用に保持されます。"
        }
        "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC." => {
            "公式のCAPTAIN Audio 7.1が実行中です。書き込みは有効になりますが、FOHCCの状態を上書きすることもあります。"
        }
        "Confirmar" => "確認",
        "Cancelar" => "キャンセル",
        "Excluir o perfil \"{}\"?" => "プロファイル \"{}\" を削除しますか？",
        "Restaurar os perfis para o padrão de fábrica?" => "プロファイルを工場出荷時のデフォルトに戻しますか？",
        "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)." => {
            "現在のプロファイル一覧をプリセット（FPS、Cinema、Música、Voz、Streaming）で置き換えます。"
        }
        "Restaurar" => "復元",
        "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?" => {
            "デバイスが再接続されました。プロファイル \"{}\" をヘッドセットに再適用しますか？"
        }
        "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação." => {
            "EQは揮発性で、電源の入れ直しによりフラットな状態に戻ります。再適用では確認の後にアクティブなプロファイル（EQ/3D/7.1/エフェクト/マイク）を書き込みます。"
        }
        "Reaplicar" => "再適用",
        "Agora não" => "後で",
        "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane." => {
            "Fantech HG23 Octaneヘッドセット用の非公式オーディオ制御（独立リビルド）です。"
        }
        "Não modifica firmware; tema vermelho/preto modernizado com marca própria." => {
            "ファームウェアを改造しません。独自マーク付きの赤/黒モダンテーマです。"
        }
        "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md." => {
            "実証検証：docs/EMPIRICAL_VERIFICATION.md。"
        }
        "Fechar" => "閉じる",
        // Status.
        "Pronto. Selecione um perfil e clique em Aplicar." => {
            "準備完了。プロファイルを選択して「適用」をクリックしてください。"
        }
        "Perfil salvo." => "プロファイルを保存しました。",
        "Perfil criado." => "プロファイルを作成しました。",
        "Perfil excluído." => "プロファイルを削除しました。",
        "É preciso manter ao menos um perfil." => "最低1つのプロファイルを保持する必要があります。",
        "Perfis restaurados para o padrão de fábrica." => "プロファイルを工場出荷時のデフォルトに戻しました。",
        "Dispositivo conectado." => "デバイスが接続されました。",
        "Dispositivo reconectado." => "デバイスが再接続されました。",
        "Headset desconectado." => "ヘッドセットが切断されました。",
        "Dispositivo não conectado." => "デバイスが接続されていません。",
        "Dispositivo indisponível: {}" => "デバイス利用不可：{}",
        "desconhecido" => "不明",
        "Perfil \"{}\" aplicado no dispositivo." => "プロファイル \"{}\" をデバイスに適用しました。",
        "Aplicação de \"{}\" com avisos:" => "\"{}\" の適用に警告があります：",
        "Perfil \"{}\" aplicado com avisos:" => "プロファイル \"{}\" を適用しました（警告あり）：",
        "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:" => {
            "プロファイル \"{}\" を適用しました — Virtual 7.1/効果は書き込みませんでした："
        }
        "instale o pacote de driver oficial do headset (o app oficial não precisa ficar aberto)" => {
            "ヘッドセット公式ドライバパッケージをインストール（公式アプリは開いたままで不要）"
        }
        "driver do filtro instalado mas parado — reinicie o PC ou reinstale o pacote oficial" => {
            "フィルタドライバは導入済みだが停止中 — PCを再起動するか公式パッケージを再インストール"
        }
        "filtro não anexado ao dispositivo — reconecte o headset ou reinicie o PC" => {
            "フィルタがデバイスに紐づいていません — ヘッドセットを再接続するか PC を再起動"
        }
        "verifique a conexão do dispositivo" => "デバイス接続を確認してください",
        "JSON inválido: {}" => "無効なJSON：{}",
        "{} perfil(is) importado(s)." => "{}個のプロファイルをインポートしました。",
        "Exportado para {}" => "{}にエクスポートしました",
        "Ainda não encontrado: {}" => "まだ見つかりません：{}",
        "Erro ao enumerar: {}" => "列挙エラー：{}",
        "EQ lido do dispositivo e aplicado ao perfil em edição." => {
            "デバイスからEQを読み込み、編集中のプロファイルに適用しました。"
        }
        "Falha ao ler EQ do dispositivo." => "デバイスからのEQ読み取りに失敗しました。",
        "Nada para desfazer." => "元に戻す項目はありません。",
        "Falha ao reverter EQ no dispositivo." => "デバイスでのEQ戻しに失敗しました。",
        "Desfeito: EQ revertido e perfil anterior re-aplicado." => {
            "元に戻しました：EQを戻し、前のプロファイルを再適用しました。"
        }
        "EQ revertido (perfil anterior não estava na lista)." => {
            "EQを戻しました（前のプロファイルが一覧にありませんでした）。"
        }
        "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário." => {
            "デバイスでEQを戻しました。7.1/エフェクトは読み戻せません — 必要に応じてプロファイルを再適用してください。"
        }
        "Nenhum perfil no arquivo." => "ファイルにプロファイルがありません。",
        "Falha ao ler arquivo: {}" => "ファイルの読み取りに失敗しました：{}",
        "Falha ao gravar: {}" => "書き込みに失敗しました：{}",
        "Falha ao serializar: {}" => "シリアライズに失敗しました：{}",
        "Falha ao salvar config: {}" => "設定の保存に失敗しました：{}",
        "Falha ao serializar config: {}" => "設定のシリアライズに失敗しました：{}",
        "Controle de mic indisponível." => "マイク制御は利用できません。",
        "Selecione um dispositivo de captura." => "キャプチャデバイスを選択してください。",
        "Microfone ajustado." => "マイクを調整しました。",
        "Falha ao ajustar mic — {}" => "マイク調整に失敗しました — {}",
        "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC." => {
            "公式のCAPTAIN Audio 7.1が実行中です。書き込みの有効化に必要です。FOHCCの状態を上書きすることがあります。"
        },
        "Selecione um perfil, revise o resumo e aplique no headset." => {
            "プロファイルを選択し、要約を確認してヘッドセットに適用してください。"
        }
        "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID." => {
            "5バンドEQ · dBゲイン（±12） · カーブはHID経由でヘッドセットのファームウェアに書き込み"
        }
        "Bandas" => "バンド",
        "Presets" => "プリセット",
        // Descrição de cada preset de forma (embaixo dos sliders).
        "Todas as bandas em 0 dB — a resposta original do headset, sem coloração." => {
            "すべてのバンドを 0 dBに — ヘッドセット本来の応答をそのまま、色づけなし。"
        }
        "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes." => {
            "低音と高音を持ち上げ、中域を沈める — 音楽と映画により厚みのある音。"
        }
        "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas)." => {
            "1.2k/3.6k Hz に存在感 — 声とセリフを前に（通話向け）。"
        }
        "Graves e médios-graves elevados — mais corpo sem mascarar os médios." => {
            "低音と低中域を持ち上げ — 中域を隠さずに厚みを加える。"
        }
        "3D espacial" => "3D空間",
        "EQ ativo" => "EQアクティブ",
        "Surround virtual e reverb ambiental processados localmente pelo driver." => {
            "ドライバーでローカルに処理される仮想サラウンドと環境リバーブ。"
        }
        "Ambiente" => "環境",
        "Dispositivo de captura e controle do mic do sistema para o headset." => {
            "ヘッドセット用システムマイクのキャプチャおよび制御デバイス。"
        }
        "Mudo" => "ミュート",
        "Detalhes técnicos" => "技術詳細",
        "Dispositivo, idioma e informações do aplicativo." => "デバイス、言語、アプリ情報。",
        "Perfil ativo" => "アクティブプロファイル",
        "Ativo" => "アクティブ",
        "Tema" => "テーマ",
        "Escuro" => "ダーク",
        "Claro" => "ライト",
        "Headset HG23 conectado" => "HG23ヘッドセット接続済み",
        "HID + filtro UAExt" => "HID + UAExtフィルター",
        "Resposta flat = nenhuma banda reforçada ou cortada." => {
            "フラットな応答 = いずれのバンドも強調・カットなし。"
        }
        "Curva personalizada — aplique para gravar no headset." => {
            "カスタムカーブ — 適用するとヘッドセットに書き込まれます。"
        }
        "Alterações valem para a sessão ativa do dispositivo." => {
            "変更はデバイスのアクティブセッションに適用されます。"
        }
        "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware." => {
            "Windowsのキャプチャエンドポイント（MMDevice）経由 — 元に戻せ、ファームウェア変更なし。"
        }
        "Pronto. Ajuste as bandas e clique em Aplicar." => {
            "準備完了。バンドを調整して「適用」をクリックしてください。"
        }
        "Pronto. Ajuste e clique em Aplicar." => {
            "準備完了。調整して「適用」をクリックしてください。"
        }
        "Pronto." => "準備完了。",
        "Minimizar na bandeja ao fechar" => "閉じる際にトレイへ最小化",
        "Iniciar com o sistema" => "システムと連動して起動",
        // Confirmação de aplicação — página Equalizador (escopo EQ).
        "Gravar o EQ do perfil \"{}\" no headset?" => "プロファイル「{}」のEQをヘッドセットに書き込みますか？",
        "Curva atual: {}" => "現在のカーブ：{}",
        "personalizada" => "カスタム",
        "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer." => {
            "現在のプロファイルのEQ（5バンド＋オン/オフ）と3D空間のみをヘッドセットのファームウェア（HID）に適用します。Virtual 7.1、環境効果、マイクは変更されません。元に戻せます：直前のEQは「元に戻す」用に保持されます。"
        }
        "EQ do perfil \"{}\" aplicado no dispositivo." => "プロファイル「{}」のEQをデバイスに適用しました。",
        _ => key,
    }
}
