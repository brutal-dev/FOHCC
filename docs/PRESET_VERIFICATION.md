# Online verification of the profiles (2026-12-10)

The built-in presets (`hg23-profile::presets()`) and the **3D / Virtual 7.1 /
ambient effect** choices were verified against published online consensus
(competitive EQ guides, virtual-surround-vs-stereo discussions and headset
guides), within the headset's own specifications.

## 1. Hardware constraints (what the verification respects)

Source: official/retained Fantech HG23 Octane specs (fantech.ph,
e-catalog, fantech.id, chamacomputers.lk):

| Item | Spec | Implication for the profiles |
| --- | --- | --- |
| Drivers | 50 mm dynamic, closed over-ear | "body" bass; moderate cut (not surgical) |
| Response | 20 Hz – 20 kHz | 60 Hz to 12 kHz bands cover the useful zone |
| EQ | 5 fixed bands 60/300/1200/3600/12000 Hz, ±12 dB | curves parameterized only on these 5 frequencies |
| Surround | virtual 7.1 (software via UAExt filter) | alternative to stereo; do not stack |
| 3D | brand spatial processing (firmware) | another spatialization; do not stack |
| Mic | omni, -42 dB | capture volume with headroom (85%) |

Golden rule of the consensus found in every source: **a single
spatialization per use** — do not stack virtual surround + special processing
+ reverb (e.g. EPZ Audio: "check for double spatial processing";
FIFINE: "spatial sound off… stacking a generic layer tends to get in the
way").

## 2. Consensus per use case

- **Competitive FPS**: cut bass (<250 Hz: rumble/explosions that mask
  footsteps), lift presence 1–4 kHz (+4 to +6 dB at 2–4 kHz in the references),
  flat or slightly positive above 8 kHz (fatigue). Sources: goopfinder
  (CS2/Valorant/Siege), switchbladegaming, soundmavericks, evezone/evetech,
  windowsreport, epzaudio.
- **Spatialization in competitive FPS**: **pure stereo**. Reddit r/headphones
  and r/gamingsuggestions (consensus: virtual 7.1 "gimmick"/cue smearing),
  evetech ("competitive FPS: stereo with virtual surround disabled"),
  turtlebeach ("pros prefer stereo"), gamingreviewguide ("competitive
  shooters tilt toward stereo"). 7.1/spatial gain room in single-player/
  narrative campaigns.
- **Cinema/narrative**: immersive spatialization favored (gamingreviewguide:
  "cinematic ones preferred spatial"; evetech: "movie watching: Atmos").
  V-shaped curve + dialogue presence.
- **Music**: pure stereo; gentle smile (light V) — virtual surround
  "compresses and degrades sound quality" (reddit r/headphones).
- **Voice/calls**: presence 1–4 kHz in small steps; rumble cuts;
  avoid harshness (~1 dB steps).
- **Streaming**: neutral/warm with controlled highs (varied playback).

## 3. Result: presets before → after

Bands: 60 / 300 / 1200 / 3600 / 12000 Hz (dB).

| Profile | EQ before | EQ after | 7.1 before→after | 3D | Effect | Mic |
| --- | --- | --- | --- | --- | --- | --- |
| FPS Competitivo | -5 -2 +3 +6 +3 | **-5 -1 +3 +5 +1** | on → **off** | off | None | — |
| Cinema | +5 +2 0 +2 +4 | **+4 +1 +2 +2 +4** | on → on | off | Theater | — |
| Música | +3 +1 0 +1 +3 | **+4 0 0 +1 +3** | off → off | off | None | — |
| Voz / Chamadas | -4 -2 +4 +4 0 | **-4 -1 +3 +4 0** | off → off | off | None | 90 → **85** |
| Streaming | +2 0 +1 +2 +2 | **+3 0 0 +1 +1** | off → off | off | None | — |

Changes and rationale:

- **FPS**: 3600 Hz +6→+5 and 12000 Hz +3→+1 (above 8 kHz the consensus asks
  for flat/slight for fatigue); 300 Hz -2→-1 (footstep body at 150–450 Hz
  cannot die; aggressive cuts stay at 60 Hz); **7.1 on→off** (competitive
  consensus = stereo; avoids stacking with the game's HRTF).
- **Cinema**: 1200 Hz 0→+2 (dialogue presence); 60/300 slightly reduced;
  7.1 kept on (narrative immersion); Theater kept (room layer — if the
  dialogue feels distant, use "None").
- **Music**: light V (bass +4, air +3, mids flat).
- **Voice**: 1200 Hz +4→+3 and 300 Hz -2→-1 (anti-harsh 1 dB steps, EPZ/
  goopfinder consensus); mic 90→85% (headroom against clipping in chat).
- **Streaming**: light warmth (+3 at 60 Hz), controlled presence, highs -1.

## 4. 3D / 7.1 / effects policy (verified)

- **3D**: OFF in all presets. It is a second spatialization (like 7.1);
  the non-stacking consensus says to leave it as a user-preference knob
  (atmospheric single-player titles), not as a default.
- **7.1**: ON only in Cinema (narrative/immersive content). OFF in competitive
  FPS, music, voice and streaming.
- **Ambient effects**: Cinema only (Theater). Reverb in competitive games
  or voice "smears" temporal cues; in music, room reverb destroys the
  original mix.

## 5. Sources consulted

- https://goopfinder.com/blog/competitive-fps-eq-guide (CS2/Valorant/Siege)
- https://www.switchbladegaming.com/game-settings/best-audio-fps-games
- https://www.switchbladegaming.com/game-settings/best-gaming-headset
- https://soundmavericks.com/best-headphone-eq-settings-for-gaming
- https://evezone.evetech.co.za/quick-bytes/eq-for-footsteps-the-frequencies-that-actually-matter
- https://epzaudio.com/blogs/guides/gaming-iem-eq-settings-fps-footsteps
- https://blog.fifinedesign.com/learn/how-to-hear-footsteps-audio-better
- https://dovesonic.com/guides/best-audio-settings-for-footsteps-gaming
- https://windowsreport.com/equalizer-settings-gaming
- https://www.reddit.com/r/headphones/comments/8dfcom/ (stereo vs virtual 7.1)
- https://www.reddit.com/r/gamingsuggestions/comments/165tf86/ (FPS surround)
- https://www.evetech.co.za/surround-7-1-vs-stereo-gaming/e/3743
- https://www.turtlebeach.com/blog/7-1-surround-sound-vs-stereo-gaming
- https://gamingreviewguide.com/surround-sound-vs-stereo-vs-gaming-audio-2026
- https://gearedgaming.com/audio/guides/virtual-surround-vs-stereo
- HG23 Octane specs: fantech.ph/product/fantech-hg23-octane-7-1,
  e-catalog.com/FANTECH-HG23-OCTANE-7-1.htm, fantech.id, chamacomputers.lk

## 6. Application notes

- The presets apply to **new profiles** and to "Restore defaults"; profiles
  already saved by the user (`config.json`) are not overwritten.
- Applying to the device still goes through the confirmation dialog
  (project rule). EQ is volatile on power-cycle (re-apply offered on
  reconnect).
- Fine adjustments by ear (unanimous consensus: "adjust based on what you
  hear") remain available in the UI — the values are a verified starting
  point, not an absolute truth.