//! hg23-cli — verificação ao vivo da camada `hg23-audio` (mic via MMDevice +
//! orquestração [`DeviceSession`]).
//!
//! Subcomandos:
//!   miclist              enumera endpoints de captura do Windows (READ-ONLY)
//!   micinfo <idx>        volume/mute/canais do endpoint idx (READ-ONLY)
//!   micset <idx> <pct>   define volume (e --mute on|off) — exige --confirm
//!   session              abre a sessão (HID + filtro UAExt) e lê chip-ID + EQ (READ-ONLY)
//!   apply <preset>       aplica preset embutido via DeviceSession — exige --confirm
//!                        (mic: --mic <idx> explícito; sem --mic, HG23 é
//!                        detectado por VID/PID e, senão, usa o 1º endpoint)
//!
//! Regra do projeto: escrita no dispositivo só com `--confirm` explícito.
//! Subcomandos de escrita individuais (eqwrite/filt71/filtfx) continuam no
//! `hg23-test` (crate hg23-hid).

use hg23_audio::session::{DIALECT, READ_LEN};
use hg23_audio::{ApplyScope, DeviceSession, MicController, MicTarget};
use hg23_hid::eq;
use hg23_profile::{presets, BAND_HZ};

fn exit2(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2);
}

fn mic_controller() -> MicController {
    MicController::new().unwrap_or_else(|e| exit2(&format!("falha ao inicializar COM: {e}")))
}

fn capture_devices(mc: &MicController) -> Vec<hg23_audio::CaptureDevice> {
    mc.list().unwrap_or_else(|e| exit2(&format!("erro ao enumerar captura: {e}")))
}

/// Enumera os endpoints de captura do Windows (índice = posição na lista).
fn cmd_miclist() {
    let mc = mic_controller();
    let devs = capture_devices(&mc);
    if devs.is_empty() {
        println!("nenhum endpoint de captura ativo encontrado");
        return;
    }
    for (i, d) in devs.iter().enumerate() {
        println!(
            "[{i}]{}{} {}  (canais={})",
            if d.is_default { " *" } else { "  " },
            if d.is_headset() { " [HG23]" } else { "      " },
            d.label(),
            d.channels
        );
        println!("     id={}", d.id);
        if let Some(p) = &d.interface_path {
            println!("     iface={p}");
        }
    }
    println!("\n(* = capture default · [HG23] = mic do headset; `apply` sem --mic\n prefere o [HG23] e cai para o default se não houver)");
}

fn pick_device(mc: &MicController, idx: Option<usize>) -> hg23_audio::CaptureDevice {
    let devs = capture_devices(mc);
    match idx {
        Some(i) => devs.into_iter().nth(i).unwrap_or_else(|| exit2("idx fora do alcance (veja miclist)")),
        None => devs
            .iter()
            .find(|d| d.is_default)
            .or_else(|| devs.first())
            .cloned()
            .unwrap_or_else(|| exit2("nenhum endpoint de captura encontrado")),
    }
}

/// Volume/mute/canais de um endpoint de captura (READ-ONLY).
fn cmd_micinfo(idx: Option<usize>) {
    let mc = mic_controller();
    let d = pick_device(&mc, idx);
    println!("dispositivo [{}]: {}", idx.map(|i| i.to_string()).unwrap_or_else(|| "default".into()), d.label());
    println!("  id       = {}", d.id);
    println!("  canais   = {}", d.channels);
    println!("  default  = {}", if d.is_default { "sim" } else { "não" });
    match mc.get_volume(&d.id) {
        Ok(v) => println!("  volume   = {v}%"),
        Err(e) => println!("  volume   = ERRO: {e}"),
    }
    match mc.get_mute(&d.id) {
        Ok(m) => println!("  mute     = {}", if m { "sim" } else { "não" }),
        Err(e) => println!("  mute     = ERRO: {e}"),
    }
}

/// Define volume/mute de um endpoint de captura (REQUER --confirm).
/// Escrita 100% reversível no lado do Windows (nenhum registrador do headset).
fn cmd_micset(idx: Option<usize>, percent: Option<u8>, mute: Option<bool>, confirm: bool) {
    if !confirm {
        exit2("recusa: escrita exige --confirm");
    }
    let (Some(idx), Some(percent)) = (idx, percent) else {
        exit2("use: micset <idx> <percent 0-100> [--mute on|off] --confirm");
    };
    let mc = mic_controller();
    let d = pick_device(&mc, Some(idx));
    mc.set_volume(&d.id, percent).unwrap_or_else(|e| exit2(&format!("set_volume: {e}")));
    if let Some(m) = mute {
        mc.set_mute(&d.id, m).unwrap_or_else(|e| exit2(&format!("set_mute: {e}")));
    }
    // readback
    let v = mc.get_volume(&d.id).unwrap_or(255);
    let m = mc.get_mute(&d.id).unwrap_or(false);
    println!(
        "micset [{}]: volume={} (pedido {percent}%)  mute={} (pedido {})",
        d.label(),
        v,
        if m { "sim" } else { "não" },
        mute.map(|b| if b { "sim" } else { "não" }).unwrap_or_else(|| "manter".into())
    );
}

/// Abre a sessão completa (HID + filtro UAExt) e lê o estado atual (READ-ONLY).
fn cmd_session() {
    let mut sess = DeviceSession::open().unwrap_or_else(|e| exit2(&format!("headset não encontrado: {e}")));
    println!("HID       = {}", sess.hid.path);
    match &sess.filter {
        Some(f) => println!("filtro UAExt = {} (disponível)", f.path()),
        None => println!("filtro UAExt = INDISPONÍVEL ({})", sess.filter_error.as_deref().unwrap_or("?")),
    }
    if let Some((a, b)) = sess.hid.read_chip_id(DIALECT, READ_LEN) {
        println!(
            "chip-id   = {a:02X} {b:02X} {}",
            if a == eq::CHIP_ID_EXPECTED { "(OK — protocolo saudável)" } else { "(?)" }
        );
    } else {
        println!("chip-id   = FALHOU na leitura");
    }
    match sess.read_eq() {
        Some(st) => {
            println!("EQ        = {}", if st.enabled { "LIGADO" } else { "desligado" });
            for (i, &v) in st.bands.iter().enumerate() {
                println!(
                    "  banda {} ({:>6} Hz): valor=0x{:03X}  ~{:+.1} dB",
                    i + 1,
                    BAND_HZ[i],
                    v,
                    eq::value_to_db(v)
                );
            }
        }
        None => println!("EQ        = FALHOU na leitura"),
    }
}

/// Lê/define o 3D via HID. `3d` lê (READ-ONLY); `3d on|off --confirm` escreve.
fn cmd_3d(set: Option<bool>, confirm: bool) {
    let mut sess =
        DeviceSession::open().unwrap_or_else(|e| exit2(&format!("headset não encontrado: {e}")));
    match set {
        None => {
            match sess.hid.read_3d(DIALECT, READ_LEN) {
                Some(on) => println!("3D        = {}", if on { "LIGADO" } else { "desligado" }),
                None => exit2("falha ao ler 3D"),
            }
            if let Some(p) = sess.hid.read_3d_params(DIALECT, READ_LEN) {
                println!("params    = [{}, {}, {}, {}]", p[0], p[1], p[2], p[3]);
            }
        }
        Some(on) => {
            if !confirm {
                exit2("recusa: escrita exige --confirm");
            }
            let before = sess.hid.read_3d(DIALECT, READ_LEN);
            let ok = sess.hid.set_3d(DIALECT, READ_LEN, on);
            let after = sess.hid.read_3d(DIALECT, READ_LEN);
            println!(
                "set 3D {}: {}  (antes={:?} depois={:?})",
                if on { "on" } else { "off" },
                if ok { "OK" } else { "FALHOU" },
                before,
                after
            );
            if !ok || after != Some(on) {
                exit2("readback não confere — use o valor anterior para restaurar");
            }
        }
    }
}

/// Aplica um preset embutido via DeviceSession::apply (REQUER --confirm).
/// Imprime o relatório completo + o estado EQ anterior (referência para
/// reverter com `hg23-test eqwrite ... --confirm`).
fn cmd_apply(name: Option<String>, mic_idx: Option<usize>, confirm: bool) {
    if !confirm {
        exit2("recusa: escrita exige --confirm");
    }
    let all = presets();
    let names: Vec<String> = all.iter().map(|p| p.name.clone()).collect();
    let Some(name) = name else {
        exit2(&format!("use: apply <preset> --confirm   presets: {}", names.join(" | ")));
    };
    let preset = all
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(&name))
        .unwrap_or_else(|| exit2(&format!("preset não encontrado: {name} (opções: {})", names.join(" | "))));

    // alvo de mic (apenas se o perfil pede mic): --mic explícito > headset
    // (match VID/PID) > primeiro endpoint de captura.
    let mc = mic_controller();
    let mic_id = if preset.mic.is_some() {
        let found = match mic_idx {
            Some(i) => Some(pick_device(&mc, Some(i))),
            None => mc
                .find_headset()
                .ok()
                .flatten()
                .or_else(|| capture_devices(&mc).into_iter().next()),
        };
        match found {
            Some(d) => {
                println!(
                    "mic alvo: {} ({})",
                    d.label(),
                    if mic_idx.is_some() {
                        "escolhido via --mic".to_string()
                    } else {
                        "auto — HG23 preferido, senão primeiro endpoint".to_string()
                    }
                );
                Some(d.id.clone())
            }
            None => {
                println!("aviso: perfil pede mic mas nenhum endpoint de captura foi encontrado — mic será pulado");
                None
            }
        }
    } else {
        None
    };

    let mut sess = DeviceSession::open().unwrap_or_else(|e| exit2(&format!("headset não encontrado: {e}")));
    let target = mic_id.as_ref().map(|id| MicTarget { controller: &mc, device_id: id });
    let rep = sess.apply(&preset, target, ApplyScope::Full);

    println!("\n== apply '{}' ==", preset.name);
    println!("EQ        : {} — enabled={} bandas_db=[{}]",
        if rep.eq_ok { "OK" } else { "FALHOU" },
        if preset.eq.enabled { "sim" } else { "não" },
        preset.eq.bands_db.iter().map(|b| format!("{b:+.1}")).collect::<Vec<_>>().join(", "));
    println!("7.1       : {}", match rep.v71_ok {
        Some(true) => "escrito via filtro (OK)",
        Some(false) => "FALHOU no IOCTL",
        None => "pulado (filtro indisponível)",
    });
    println!("efeito    : {} — {}", preset.effect_mode, match rep.fx_ok {
        Some(true) => "escrito via filtro (OK)",
        Some(false) => "FALHOU no IOCTL",
        None => "pulado (filtro indisponível)",
    });
    println!("mic       : {}", match rep.mic_ok {
        Some(true) => "OK",
        Some(false) => "FALHOU",
        None => "pulado",
    });
    for n in &rep.notes {
        println!("aviso     : {n}");
    }
    if let Some(before) = &rep.eq_before {
        let dbs: Vec<String> = before.bands.iter().map(|v| format!("{:+.1}", eq::value_to_db(*v))).collect();
        println!("\nEQ ANTERIOR (referência para reverter): enabled={} bands_db=[{}]",
            if before.enabled { "sim" } else { "não" }, dbs.join(", "));
        println!("reverter EQ:  hg23-test eqwrite --db {} --eq {} --confirm",
            dbs.join(","), if before.enabled { "on" } else { "off" });
    }
    println!("reverter 7.1/efeito (se aplicados): hg23-test filt71 --off --confirm  /  hg23-test filtfx --mode 0 --confirm");
}

/// `micmix` — caminho winmm/mixer do oficial. `micmix` (ou `micmix probe`)
/// enumera dispositivos de mixer + controles (READ-ONLY); `micmix get <dev>
/// <ctrl>` lê um controle (READ-ONLY); `micmix set <dev> <ctrl> <valor>`
/// escreve — exige `--confirm`. IDs de controle em hex (ex.: 0x50030001).
fn parse_ctrl(s: &str) -> Option<u32> {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).ok()
}

fn cmd_micmix_probe() {
    let devs = hg23_audio::mixer::probe().unwrap_or_else(|e| exit2(&format!("probe: {e}")));
    if devs.is_empty() {
        println!("nenhum dispositivo de mixer encontrado");
        return;
    }
    for d in &devs {
        println!(
            "[{}] {}  (MID=0x{:04X} PID=0x{:04X})",
            d.id, d.name, d.mid, d.pid
        );
        for (li, l) in d.lines.iter().enumerate() {
            println!("    line {li} \"{}\" — {} controle(s)", l.name, l.controls.len());
            for c in &l.controls {
                let tag = hg23_audio::mixer::official_tag(c.id)
                    .map(|t| format!("   <- {t}"))
                    .unwrap_or_default();
                match c.value {
                    Some(v) if c.boolean => println!(
                        "      0x{:08X} \"{}\" = {}{}",
                        c.id,
                        c.name,
                        if v != 0 { "ON" } else { "off" },
                        tag
                    ),
                    Some(v) => println!(
                        "      0x{:08X} \"{}\" = {} (faixa {}..={}){}",
                        c.id, c.name, v, c.min, c.max, tag
                    ),
                    None => println!("      0x{:08X} \"{}\" = (não legível){}", c.id, c.name, tag),
                }
            }
        }
    }
}

fn cmd_micmix_get(dev: Option<usize>, ctrl: Option<u32>) {
    let (Some(dev), Some(ctrl)) = (dev, ctrl) else {
        exit2("use: micmix get <dev> <ctrl-hex>   (veja `micmix` para IDs)");
    };
    let (name, c) =
        hg23_audio::mixer::read_control(dev, ctrl).unwrap_or_else(|e| exit2(&e));
    println!("{} / 0x{:08X} \"{}\"", name, c.id, c.name);
    if c.boolean {
        println!("  valor = {}", if c.value.unwrap_or(0) != 0 { "ON" } else { "off" });
    } else {
        println!(
            "  valor = {}  (faixa {}..={})",
            c.value.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            c.min,
            c.max
        );
    }
}

fn cmd_micmix_set(dev: Option<usize>, ctrl: Option<u32>, value: Option<u32>, confirm: bool) {
    if !confirm {
        exit2("recusa: escrita exige --confirm");
    }
    let (Some(dev), Some(ctrl), Some(value)) = (dev, ctrl, value) else {
        exit2("use: micmix set <dev> <ctrl-hex> <valor> --confirm");
    };
    let readback = hg23_audio::mixer::write_control(dev, ctrl, value)
        .unwrap_or_else(|e| exit2(&format!("set: {e}")));
    println!(
        "micmix set [{}][0x{ctrl:08X}] = {value}  (readback {readback})",
        if readback == value { "OK" } else { "DIVERGE!" }
    );
    if readback != value {
        exit2("readback divergente — verifique o controle (pode ser discreto/boost)");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().cloned().unwrap_or_default();
    let mut confirm = false;
    let mut mic_idx: Option<usize> = None;
    let mut mute: Option<bool> = None;
    let mut pos: Vec<String> = Vec::new();
    let mut it = args.into_iter().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--confirm" => confirm = true,
            "--mic" => mic_idx = it.next().and_then(|v| v.parse().ok()),
            "--mute" => match it.next().as_deref() {
                Some("on") => mute = Some(true),
                Some("off") => mute = Some(false),
                _ => exit2("--mute deve ser on|off"),
            },
            other => pos.push(other.to_string()),
        }
    }
    match cmd.as_str() {
        "miclist" => cmd_miclist(),
        "micinfo" => cmd_micinfo(pos.first().and_then(|v| v.parse().ok())),
        "micset" => {
            let idx = pos.first().and_then(|v| v.parse().ok());
            let percent = pos.get(1).and_then(|v| v.parse().ok());
            cmd_micset(idx, percent, mute, confirm);
        }
        "session" => cmd_session(),
        "3d" => {
            let set = match pos.first().map(String::as_str) {
                None => None,
                Some("on") => Some(true),
                Some("off") => Some(false),
                _ => exit2("use: 3d | 3d on|off --confirm"),
            };
            cmd_3d(set, confirm);
        }
        "apply" => cmd_apply(pos.first().cloned(), mic_idx, confirm),
        "micmix" => {
            let sub = pos.first().map(String::as_str).unwrap_or("probe");
            let dev = pos.get(1).and_then(|v| v.parse().ok());
            let ctrl = pos.get(2).and_then(|v| parse_ctrl(v));
            let value = pos.get(3).and_then(|v| v.parse().ok());
            match sub {
                "probe" => cmd_micmix_probe(),
                "get" => cmd_micmix_get(dev, ctrl),
                "set" => cmd_micmix_set(dev, ctrl, value, confirm),
                other => exit2(&format!("micmix: subcomando desconhecido: {other}")),
            }
        }
        other => exit2(&format!(
            "comando desconhecido: {other} (use: miclist | micinfo | micset | session | 3d | apply | micmix)"
        )),
    }
}
