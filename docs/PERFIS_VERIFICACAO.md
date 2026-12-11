# Verificação online dos perfis (2026-12-10)

Os presets embutidos (`hg23-profile::presets()`) e as escolhas de
**3D / Virtual 7.1 / efeito ambiental** foram verificados contra o consenso
online publicado (guias de EQ competitivo, discussões de surround virtual vs
estéreo e guias de headset), dentro das especificações do próprio headset.

## 1. Restrições do hardware (o que a verificação respeita)

Fonte: specs oficiais/retenção do Fantech HG23 Octane (fantech.ph,
e-catalog, fantech.id, chamacomputers.lk):

| Item | Spec | Implicação para os perfis |
| --- | --- | --- |
| Drivers | 50 mm dinâmicos, over-ear fechado | grave "de corpo"; corte moderado (não cirúrgico) |
| Resposta | 20 Hz – 20 kHz | bandas de 60 Hz a 12 kHz cobrem a zona útil |
| EQ | 5 bandas fixas 60/300/1200/3600/12000 Hz, ±12 dB | curvas parametrizadas só nestas 5 freq. |
| Surround | virtual 7.1 (software via filtro UAExt) | alternativa ao estéreo; não empilhar |
| 3D | processamento espacial da marca (firmware) | outra espacialização; não empilhar |
| Mic | omni, -42 dB | volume de captura com headroom (85%) |

Regra de ouro do consenso encontrada em todas as fontes: **uma só
espacialização por uso** — não empilhar surround virtual + processamento
especial + reverb (ex.: EPZ Audio: "check for double spatial processing";
FIFINE: "spatial sound off… stacking a generic layer tends to get in the
way").

## 2. Consenso por uso

- **FPS competitivo**: cortar graves (<250 Hz: rumble/explosão que mascaram
  passos), levantar presença 1–4 kHz (+4 a +6 dB em 2–4 kHz nas referências),
  acima de 8 kHz flat ou levemente positivo (fadiga). Fontes: goopfinder
  (CS2/Valorant/Siege), switchbladegaming, soundmavericks, evezone/evetech,
  windowsreport, epzaudio.
- **Espacialização em FPS competitivo**: **estéreo puro**. Reddit r/headphones
  e r/gamingsuggestions (consenso: virtual 7.1 "gimmick"/smearing de cues),
  evetech ("competitive FPS: stereo with virtual surround disabled"),
  turtlebeach ("pros prefer stereo"), gamingreviewguide ("competitive
  shooters tilt toward stereo"). 7.1/espacial ganham espaço em campanha
  single-player/narrativo.
- **Cinema/narrativo**: espacialização imersiva favorecida (gamingreviewguide:
  "cinematic ones preferred spatial"; evetech: "movie watching: Atmos").
  Curva em V + presença de diálogo.
- **Música**: estéreo puro; sorriso suave (V leve) — surround virtual
  "compresses and degrades sound quality" (reddit r/headphones).
- **Voz/chamadas**: presença 1–4 kHz em passos pequenos; cortes de rumble;
  evitar harsh (passos de ~1 dB).
- **Streaming**: neutro/aquecido com agudos controlados (playback variado).

## 3. Resultado: presets antes → depois

Bandas: 60 / 300 / 1200 / 3600 / 12000 Hz (dB).

| Perfil | EQ antes | EQ depois | 7.1 antes→depois | 3D | Efeito | Mic |
| --- | --- | --- | --- | --- | --- | --- |
| FPS Competitivo | -5 -2 +3 +6 +3 | **-5 -1 +3 +5 +1** | on → **off** | off | Nenhum | — |
| Cinema | +5 +2 0 +2 +4 | **+4 +1 +2 +2 +4** | on → on | off | Teatro | — |
| Música | +3 +1 0 +1 +3 | **+4 0 0 +1 +3** | off → off | off | Nenhum | — |
| Voz / Chamadas | -4 -2 +4 +4 0 | **-4 -1 +3 +4 0** | off → off | off | Nenhum | 90 → **85** |
| Streaming | +2 0 +1 +2 +2 | **+3 0 0 +1 +1** | off → off | off | Nenhum | — |

Mudanças e racional:

- **FPS**: 3600 Hz +6→+5 e 12000 Hz +3→+1 (acima de 8 kHz o consenso pede
  flat/leve para fadiga); 300 Hz -2→-1 (corpo do passo 150–450 Hz não pode
  morrer; cortes agressivos ficam no 60 Hz); **7.1 on→off** (consenso
  competitivo = estéreo; evita empilhar com HRTF do jogo).
- **Cinema**: 1200 Hz 0→+2 (presença de diálogo); 60/300 levemente reduzidos;
  7.1 mantido on (imersão narrativa); Teatro mantido (camada de sala — se o
  diálogo parecer distante, usar "Nenhum").
- **Música**: V leve (graves +4, ar +3, médios retos).
- **Voz**: 1200 Hz +4→+3 e 300 Hz -2→-1 (passos de 1 dB anti-harsh, consenso
  EPZ/goopfinder); mic 90→85% (headroom contra clipping em chat).
- **Streaming**: warmth leve (+3 em 60 Hz), presença controlada, agudos -1.

## 4. Política 3D / 7.1 / efeitos (verificada)

- **3D**: OFF em todos os presets. É uma segunda espacialização (como 7.1);
  o consenso de não-empilhamento manda deixar como knob de preferência do
  usuário (títulos atmosféricos single-player), não como default.
- **7.1**: ON apenas em Cinema (conteúdo narrativo/imersivo). OFF em FPS
  competitivo, música, voz e streaming.
- **Efeitos ambientais**: apenas Cinema (Teatro). Reverb em jogo competitivo
  ou voz "smearing" cues temporais; em música, reverb de sala destroi a
  mixagem original.

## 5. Fontes consultadas

- https://goopfinder.com/blog/competitive-fps-eq-guide (CS2/Valorant/Siege)
- https://www.switchbladegaming.com/game-settings/best-audio-fps-games
- https://www.switchbladegaming.com/game-settings/best-gaming-headset
- https://soundmavericks.com/best-headphone-eq-settings-for-gaming
- https://evezone.evetech.co.za/quick-bytes/eq-for-footsteps-the-frequencies-that-actually-matter
- https://epzaudio.com/blogs/guides/gaming-iem-eq-settings-fps-footsteps
- https://blog.fifinedesign.com/learn/how-to-hear-footsteps-audio-better
- https://dovesonic.com/guides/best-audio-settings-for-footsteps-gaming
- https://windowsreport.com/equalizer-settings-gaming
- https://www.reddit.com/r/headphones/comments/8dfcom/ (estéreo vs virtual 7.1)
- https://www.reddit.com/r/gamingsuggestions/comments/165tf86/ (FPS surround)
- https://www.evetech.co.za/surround-7-1-vs-stereo-gaming/e/3743
- https://www.turtlebeach.com/blog/7-1-surround-sound-vs-stereo-gaming
- https://gamingreviewguide.com/surround-sound-vs-stereo-vs-gaming-audio-2026
- https://gearedgaming.com/audio/guides/virtual-surround-vs-stereo
- Specs HG23 Octane: fantech.ph/product/fantech-hg23-octane-7-1,
  e-catalog.com/FANTECH-HG23-OCTANE-7-1.htm, fantech.id, chamacomputers.lk

## 6. Observações de aplicação

- Os presets valem para **novos perfis** e para "Restaurar padrão"; perfis já
  salvos do usuário (`config.json`) não são sobrescritos.
- Aplicar no dispositivo continua passando pelo diálogo de confirmação
  (regra do projeto). EQ é volátil no power-cycle (reaplicação oferecida ao
  reconectar).
- Ajustes finos por ouvido (consenso unânime: "adjust based on what you
  hear") continuam disponíveis na UI — os valores são ponto de partida
  verificado, não verdade absoluta.