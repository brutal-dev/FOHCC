//! hg23-test — read-first verification harness for the HG23 HID protocol.
//!
//! Subcommands:
//!   list            enumerate HID interfaces + report descriptors
//!   probe           try dialect x read-length combos (READ-ONLY)
//!   recon           read-only register/offset sweep with chosen params
//!   fw              read MCU registers 0xE0..0xEF (firmware/identity area)
//!   chipid          read the 0x7FF2 chip-ID oracle (READ-ONLY)
//!   eqread          read EQ state: enable + 5 bands in value/dB (READ-ONLY)
//!   eqwrite         write EQ bands (--db 12,9,0,3,6 [--eq on|off]) (needs --confirm)
//!   filt71          Virtual 7.1 on/off via UAExt filter (needs --confirm)
//!   filtfx          effect mode via UAExt filter (needs --confirm)
//!
//! No writes happen unless a write subcommand is given `--confirm`
//! (project rule: device writes require explicit confirmation).

use hg23_hid::{hexdump, Dialect, Transport, VID, PID};
use hidapi::HidApi;
use std::time::Duration;

fn sel_iface(idx: Option<usize>) -> Option<hidapi::DeviceInfo> {
    let api = HidApi::new().ok()?;
    let devs = Transport::list(&api);
    if devs.is_empty() {
        eprintln!("Nenhum dispositivo VID_{VID:04X}&PID_{PID:04X} encontrado.");
        return None;
    }
    match idx {
        Some(i) => devs.into_iter().nth(i),
        // The vendor collection may not expose a device interface on this
        // device (only the consumer collection does); fall back to it —
        // empirically it carries the 4-byte output report of the D4 dialect.
        None => Transport::pick_vendor(&devs)
            .map(|d| d.clone())
            .or_else(|| devs.first().cloned()),
    }
}

fn cmd_list() {
    let api = HidApi::new().expect("HidApi::new");
    let devs = Transport::list(&api);
    if devs.is_empty() {
        println!("Nenhum dispositivo VID_{VID:04X}&PID_{PID:04X} encontrado — headset conectado?");
        return;
    }
    for (i, d) in devs.iter().enumerate() {
        println!(
            "[{i}] vid={:04x} pid={:04x} usage_page={:04x} usage={:04x}\n    path={}",
            d.vendor_id(),
            d.product_id(),
            d.usage_page(),
            d.usage(),
            d.path().to_string_lossy()
        );
        if let Some(s) = d.product_string() {
            println!("    product={s:?}");
        }
    }
    // Report descriptors of each interface
    for (i, d) in devs.iter().enumerate() {
        let dev = match api.open_path(d.path()) {
            Ok(x) => x,
            Err(e) => {
                println!("\n[{i}] não foi possível abrir para descriptor: {e}");
                continue;
            }
        };
        let mut buf = [0u8; 4096];
        match dev.get_report_descriptor(&mut buf) {
            Ok(n) if n > 0 => {
                println!("\n=== [{i}] report descriptor ({n} bytes) ===");
                for line in hexdump(&buf[..n]).lines() {
                    println!("  {line}");
                }
            }
            Ok(_) => println!("\n[{i}] descriptor vazio"),
            Err(e) => println!("\n[{i}] descriptor indisponível: {e}"),
        }
    }
}

fn cmd_probe(idx: Option<usize>) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    println!("Interface: {path} (usage_page={:04x})\n", sel.usage_page());

    for d in [Dialect::D5, Dialect::D4] {
        for &len in &[4u32, 5, 8, 16, 64] {
            let Ok(mut t) = Transport::open_path(&path) else {
                eprintln!("falha ao abrir {path}");
                return;
            };
            let poll = t.poll_idle(d, len, 60);
            let r100 = t.raw_read(d, 0x100, len);
            let r0b = t.raw_read(d, 0x0B, len);
            let fw = t.reg_read(d, len, 0, 0xE3);
            println!(
                "{} len={:<2} poll_idle={:<5} read(0x100)={:<6} read(0x0B)={:<6} reg_read(0xE3)={:?}",
                d.name(),
                len,
                poll,
                r100.map(|v| format!("{v:02X}")).unwrap_or("-".into()),
                r0b.map(|v| format!("{v:02X}")).unwrap_or("-".into()),
                fw
            );
        }
    }
    println!("\n(Leitura de 0x100/0x0B bem-sucedida em um dialen+comprimento => protocolo ativo.)");
}

fn sweep(t: &mut Transport, d: Dialect, len: u32, zone: u8) {
    println!("\n--- Offsets RAW (sem handshake) ---");
    for range in [(0x00u16, 0x17u16), (0x100, 0x130)] {
        let mut vals: Vec<String> = Vec::new();
        for o in range.0..=range.1 {
            match t.raw_read(d, o, len) {
                Some(v) => vals.push(format!("{o:03X}={v:02X}")),
                None => vals.push(format!("{o:03X}=--")),
            }
        }
        println!("[{:#04X}..{:#04X}] {}", range.0, range.1, vals.join(" "));
    }

    println!("\n--- Registradores MCU (handshake, zone={zone}) ---");
    for range in [(0x00u8, 0x2Fu8), (0xE0, 0xFF)] {
        let vals = t.regs_read(d, len, zone, range.0, range.1);
        let parts: Vec<String> = vals
            .iter()
            .enumerate()
            .map(|(i, v)| {
                format!(
                    "{:02X}={}",
                    range.0 + i as u8,
                    v.map(|x| format!("{x:02X}")).unwrap_or("--".into())
                )
            })
            .collect();
        println!("[{:#04X}..{:#04X}] {}", range.0, range.1, parts.join(" "));
    }
}

fn cmd_recon(idx: Option<usize>, dialect: Dialect, len: u32, zone: u8, delay: u64) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface"); t.step_delay_ms = delay;
    println!("recon via {} (len={len}) em {path}", dialect.name());
    sweep(&mut t, dialect, len, zone);
    log_traffic(&t, "recon");
}

fn cmd_fw(idx: Option<usize>, dialect: Dialect, len: u32, delay: u64) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface"); t.step_delay_ms = delay;
    println!("fw via {}", dialect.name());
    let vals = t.regs_read(dialect, len, 0, 0xE0, 0xEF);
    for (i, v) in vals.iter().enumerate() {
        let reg = 0xE0 + i as u8;
        match v {
            Some(x) if *x != 0 => println!("  reg {reg:02X} = {x:02X} ('{}')", (*x as char).escape_default()),
            Some(x) => println!("  reg {reg:02X} = {x:02X}"),
            None => println!("  reg {reg:02X} = --"),
        }
    }
    log_traffic(&t, "fw");
}

/// Read-only: try several zone bytes on key registers (0xE3 fw, 0xE1 rgb
/// mode, 0x11 palette, 0xF1 brightness) to find which zone the MCU expects.
fn cmd_zonescan(idx: Option<usize>, dialect: Dialect, len: u32, delay: u64) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface"); t.step_delay_ms = delay;
    println!("zonescan via {}", dialect.name());
    let regs = [0xE3u8, 0xE1, 0x11, 0xF1];
    for zone in [0u8, 1, 2, 3, 0xFF] {
        let vals: Vec<String> = regs
            .iter()
            .map(|r| {
                let v = t.reg_read(dialect, len, zone, *r);
                format!("{r:02X}={}", v.map(|x| format!("{x:02X}")).unwrap_or("--".into()))
            })
            .collect();
        println!("  zone {zone:02X}: {}", vals.join(" "));
    }
}

/// Wide read-only scan of raw bridge offsets; prints non-zero runs.
fn cmd_scanraw(idx: Option<usize>, dialect: Dialect, len: u32, from: u16, to: u16, delay: u64) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");
    t.step_delay_ms = delay;
    println!("scanraw {from:03X}..{to:03X} via {}", dialect.name());
    let mut run_start: Option<u16> = None;
    let mut run: Vec<String> = Vec::new();
    for o in from..=to {
        match t.raw_read(dialect, o, len) {
            Some(v) if v != 0 => {
                if run_start.is_none() {
                    run_start = Some(o);
                }
                run.push(format!("{o:03X}={v:02X}"));
            }
            Some(_) => {
                if let Some(s) = run_start.take() {
                    println!("  [{:03X}..{:03X}] {}", s, o - 1, run.join(" "));
                    run.clear();
                }
            }
            None => {
                if let Some(s) = run_start.take() {
                    println!("  [{:03X}..{:03X}] {}", s, o - 1, run.join(" "));
                    run.clear();
                }
                println!("  {o:03X}=LEITURA-FALHOU");
            }
        }
    }
    if let Some(s) = run_start {
        println!("  [{:03X}..{:03X}] {}", s, to, run.join(" "));
    }
}

/// Safe raw-write sanity test on EQ band 0 (offsets 0x11E/0x11F). EQ is off
/// on this unit, so writing is inaudible; the original bytes are restored.
/// Confirms the RAW write path used by SetEQ (FUN_10016f90 -> FUN_10015110).
fn cmd_eqtest(idx: Option<usize>, dialect: Dialect, len: u32, delay: u64, confirm: bool) {
    if !confirm {
        eprintln!("recusa: escrita exige --confirm");
        std::process::exit(2);
    }
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");
    t.step_delay_ms = delay;
    println!("eqtest: teste de escrita RAW na banda 0 do EQ (0x11E/0x11F)");
    let o0: u16 = 0x11E;
    let orig0 = t.raw_read(dialect, o0, len);
    let orig1 = t.raw_read(dialect, o0 + 1, len);
    println!("  originais: 11E={:?} 11F={:?}", orig0, orig1);
    // write a test pattern
    let w0 = t.raw_write(dialect, o0, 0x55);
    let w1 = t.raw_write(dialect, o0 + 1, 0x0F);
    println!("  escrita 0x55/0x0F enviada: {w0}/{w1}");
    let rb0 = t.raw_read(dialect, o0, len);
    let rb1 = t.raw_read(dialect, o0 + 1, len);
    println!("  readback:    11E={rb0:?} 11F={rb1:?}  => {}",
        if rb0 == Some(0x55) && rb1 == Some(0x0F) { "ESCRITA RAW FUNCIONA" } else { "NÃO persistiu" });
    // restore
    if let Some(v) = orig0 { t.raw_write(dialect, o0, v); }
    if let Some(v) = orig1 { t.raw_write(dialect, o0 + 1, v); }
    let chk0 = t.raw_read(dialect, o0, len);
    let chk1 = t.raw_read(dialect, o0 + 1, len);
    println!("  restaurado:  11E={chk0:?} 11F={chk1:?}");
}

/// Full read-only scan of the MCU register space (0x00..0xFF) via the
/// handshake; prints non-zero registers. Empty space => RGB/fw/brightness
/// registers are not implemented on this unit.
fn cmd_mcuscan(idx: Option<usize>, dialect: Dialect, len: u32, zone: u8, delay: u64) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");
    t.step_delay_ms = delay;
    println!("mcuscan 0x00..0xFF via {} zone={zone:02X}", dialect.name());
    let mut found = Vec::new();
    for reg in 0x00u8..=0xFF {
        if let Some(v) = t.reg_read(dialect, len, zone, reg) {
            if v != 0 {
                found.push(format!("{reg:02X}={v:02X}"));
            }
        }
    }
    if found.is_empty() {
        println!("  TODOS os 256 registradores MCU leram 0x00 — espaço de registradores vazio/não implementado nesta unidade.");
    } else {
        println!("  não-zero: {}", found.join(" "));
    }
}

/// CONFIRMED write test (project rule: needs --confirm). Writes palette
/// mode-1 color-1 (regs 0x11/0x12/0x13 = R/G/B) through the MCU transaction,
/// reads back, cycles red->green->blue with pauses so the user can watch the
/// headset, then restores the baseline.
fn cmd_writetest(idx: Option<usize>, dialect: Dialect, len: u32, zone: u8, delay: u64, confirm: bool) {
    if !confirm {
        eprintln!("recusa: escrita no dispositivo exige --confirm");
        std::process::exit(2);
    }
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface"); t.step_delay_ms = delay;
    println!("writetest via {} zone={zone:02X} — OBSERVE O HEADSET", dialect.name());

    let baseline: Vec<Option<u8>> = (0x11..=0x13).map(|r| t.reg_read(dialect, len, zone, r)).collect();
    let fmt_opt = |v: &Option<u8>| v.map(|x| format!("{x:02X}")).unwrap_or_else(|| "--".into());
    println!("baseline 0x11..0x13 = [{}]", (0x11..=0x13).zip(baseline.iter()).map(|(r, v)| format!("{r:02X}={}", fmt_opt(v))).collect::<Vec<_>>().join(" "));

    let set_color = |t: &mut Transport, r: u8, g: u8, b: u8| {
        let ok = t.reg_write(dialect, len, zone, 0x11, r)
            && t.reg_write(dialect, len, zone, 0x12, g)
            && t.reg_write(dialect, len, zone, 0x13, b);
        println!("  escrever RGB({r:02X},{g:02X},{b:02X}) -> {}", if ok { "enviado" } else { "FALHOU no HID" });
    };

    set_color(&mut t, 0xFF, 0x00, 0x00);
    let rb: Vec<Option<u8>> = (0x11..=0x13).map(|r| t.reg_read(dialect, len, zone, r)).collect();
    println!("  readback = [{}]", (0x11..=0x13).zip(rb.iter()).map(|(r, v)| format!("{r:02X}={}", fmt_opt(v))).collect::<Vec<_>>().join(" "));
    println!("  (aguarde 4s observando...)");
    std::thread::sleep(Duration::from_secs(4));

    set_color(&mut t, 0x00, 0xFF, 0x00);
    std::thread::sleep(Duration::from_secs(4));
    set_color(&mut t, 0x00, 0x00, 0xFF);
    std::thread::sleep(Duration::from_secs(4));

    // restore baseline if it was readable and non-trivial
    let restore: Vec<u8> = baseline.into_iter().map(|v| v.unwrap_or(0)).collect();
    if restore.iter().any(|&v| v != 0) {
        println!("  restaurando baseline {:?}", restore.iter().map(|v| format!("{v:02X}")).collect::<Vec<_>>());
        for (i, &v) in restore.iter().enumerate() {
            t.reg_write(dialect, len, zone, 0x11 + i as u8, v);
        }
    } else {
        println!("  baseline todo zero — nada a restaurar (se o LED mudou, desligar/ligar o headset restaura o padrão de fábrica)");
    }
    log_traffic(&t, "writetest");
}

/// Write-variant probe: tries several wire encodings against a scratch offset
/// (default 0x110, the zone-select register — safe, rewritten by every
/// transaction), reading back after each. Also reads the chip-ID oracle at
/// 0x7FF2/0x7FF3 (the DLL's support check expects 0x80 there).
fn cmd_wrprobe(idx: Option<usize>, dialect: Dialect, len: u32, delay: u64, confirm: bool, off: u16, val: u8, pair: bool) {
    if !confirm {
        eprintln!("recusa: escrita no dispositivo exige --confirm");
        std::process::exit(2);
    }
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");
    t.step_delay_ms = delay;
    println!("wrprobe offset={off:03X} valor={val:02X} pair={pair} — readback após cada variante");

    // Oracle: chip ID at 0x7FF2/0x7FF3 (DLL support check expects 0x80).
    let id0 = t.raw_read(dialect, 0x7FF2, len);
    let id1 = t.raw_read(dialect, 0x7FF3, len);
    println!("chip-id D5: 7FF2={:?} 7FF3={:?} (esperado 0x80 em 7FF2)", id0, id1);

    let off2 = off + 1;
    let orig = t.raw_read(dialect, off, len);
    let orig2 = if pair { t.raw_read(dialect, off2, len) } else { None };
    println!(
        "original {}{} = {}",
        format!("{off:03X}"),
        if pair { format!("/{off2:03X}") } else { String::new() },
        format!("{}{}", orig.map(|v| format!("{v:02X}")).unwrap_or("--".into()),
            orig2.map(|v| format!("/{v:02X}")).unwrap_or_default())
    );

    let lo = (off & 0xFF) as u8;
    let hi = (off >> 8) as u8;
    let lo2 = (off2 & 0xFF) as u8;
    let hi2 = (off2 >> 8) as u8;
    // Each variant: (name, send closure). For pair mode the closure writes
    // both offsets (second write uses val+1 to distinguish).
    let variants: Vec<(&str, fn(&mut Transport, u8, u8, u8, u8, u8, u8, u8, bool, u32))> = vec![
        ("d5-pair", |t, lo, hi, v, lo2, hi2, v2, _o2, pair, len| {
            t.send_report(&[0x00, 0x60, lo, hi, 0x10]);
            t.send_report(&[0x00, 0x60, v, 0x01, 0x20]);
            if pair {
                t.send_report(&[0x00, 0x60, lo2, hi2, 0x10]);
                t.send_report(&[0x00, 0x60, v2, 0x01, 0x20]);
            }
            let _ = len;
        }),
        ("d5-pair-gap10", |t, lo, hi, v, lo2, hi2, v2, _o2, pair, _len| {
            t.send_report(&[0x00, 0x60, lo, hi, 0x10]);
            t.send_report(&[0x00, 0x60, v, 0x01, 0x20]);
            std::thread::sleep(Duration::from_millis(10));
            if pair {
                t.send_report(&[0x00, 0x60, lo2, hi2, 0x10]);
                t.send_report(&[0x00, 0x60, v2, 0x01, 0x20]);
            }
        }),
        ("d4-sub1", |t, lo, hi, v, lo2, hi2, v2, _o2, pair, _len| {
            t.send_report(&[0x01, lo, hi, 0x90]);
            t.send_report(&[0x01, v, 0x01, 0xA0]);
            if pair {
                t.send_report(&[0x01, lo2, hi2, 0x90]);
                t.send_report(&[0x01, v2, 0x01, 0xA0]);
            }
        }),
    ];

    let mut winner: Option<&str> = None;
    for (name, send) in &variants {
        let before = t.raw_read(dialect, off, len);
        let before2 = if pair { t.raw_read(dialect, off2, len) } else { None };
        send(&mut t, lo, hi, val, lo2, hi2, val.wrapping_add(1), 0, pair, len);
        let after = t.raw_read(dialect, off, len);
        let after2 = if pair { t.raw_read(dialect, off2, len) } else { None };
        let stuck = after == Some(val) && (!pair || after2 == Some(val.wrapping_add(1)));
        println!(
            "  {name:<16} antes={} depois={} => {}",
            format!("{}{}", before.map(|v| format!("{v:02X}")).unwrap_or("--".into()),
                before2.map(|v| format!("/{v:02X}")).unwrap_or_default()),
            format!("{}{}", after.map(|v| format!("{v:02X}")).unwrap_or("--".into()),
                after2.map(|v| format!("/{v:02X}")).unwrap_or_default()),
            if stuck { "PERSISTIU!" } else { "não persistiu" }
        );
        if stuck && winner.is_none() {
            winner = Some(name);
        }
    }

    // restore original using the winning variant (or d5-pair as fallback)
    let use_name = winner.unwrap_or("d5-pair");
    if let Some(o) = orig {
        match use_name {
            "d4-sub1" => {
                t.send_report(&[0x01, lo, hi, 0x90]);
                t.send_report(&[0x01, o, 0x01, 0xA0]);
            }
            _ => {
                t.send_report(&[0x00, 0x60, lo, hi, 0x10]);
                t.send_report(&[0x00, 0x60, o, 0x01, 0x20]);
            }
        }
    }
    if pair {
        if let Some(o2) = orig2 {
            match use_name {
                "d4-sub1" => {
                    t.send_report(&[0x01, lo2, hi2, 0x90]);
                    t.send_report(&[0x01, o2, 0x01, 0xA0]);
                }
                _ => {
                    t.send_report(&[0x00, 0x60, lo2, hi2, 0x10]);
                    t.send_report(&[0x00, 0x60, o2, 0x01, 0x20]);
                }
            }
        }
    }
    let chk = t.raw_read(dialect, off, len);
    let chk2 = if pair { t.raw_read(dialect, off2, len) } else { None };
    println!(
        "restauração via {use_name}: {}{} = {}{}",
        format!("{off:03X}"), if pair { format!("/{off2:03X}") } else { String::new() },
        chk.map(|v| format!("{v:02X}")).unwrap_or("--".into()),
        chk2.map(|v| format!("/{v:02X}")).unwrap_or_default()
    );
    match winner {
        Some(w) => println!("VENCEDOR: {w}"),
        None => println!("NENHUMA variante persistiu"),
    }
    log_traffic(&t, "wrprobe");
}

/// Chip ID oracle (READ-ONLY): 0x7FF2 deve ser 0x80 (suporte da DLL oficial).
fn cmd_chipid(idx: Option<usize>, dialect: Dialect, len: u32) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");
    match t.read_chip_id(dialect, len) {
        Some((a, b)) => println!(
            "chip-id: 7FF2={a:02X} 7FF3={b:02X} => {}",
            if a == hg23_hid::eq::CHIP_ID_EXPECTED { "OK (protocolo saudável)" } else { "SURPRESA (esperado 0x80)" }
        ),
        None => println!("chip-id: FALHOU na leitura"),
    }
}

/// Estado do EQ (READ-ONLY): enable + bandas 1-5 em valor e dB.
fn cmd_eqread(idx: Option<usize>, dialect: Dialect, len: u32) {
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");
    print_chip(&mut t, dialect, len);
    match t.eq_read_state(dialect, len) {
        Some(st) => {
            println!("EQ enabled = {}", if st.enabled { "SIM" } else { "não" });
            for (i, &v) in st.bands.iter().enumerate() {
                println!(
                    "  banda {} ({} Hz): valor=0x{:03X} ({})  ~{:+.1} dB",
                    i + 1,
                    hg23_hid::eq::BAND_HZ[i],
                    v,
                    v,
                    hg23_hid::eq::value_to_db(v)
                );
            }
        }
        None => println!("EQ: FALHOU na leitura"),
    }
}

fn print_chip(t: &mut Transport, dialect: Dialect, len: u32) {
    if let Some((a, b)) = t.read_chip_id(dialect, len) {
        println!("chip-id: {a:02X} {b:02X} {}", if a == hg23_hid::eq::CHIP_ID_EXPECTED { "(OK)" } else { "(?)" });
    }
}

/// Escreve o EQ (REQUER --confirm): mostra o estado anterior (para
/// restauração), escreve as bandas dB dadas, opcionalmente liga/desliga o EQ,
/// e relê para confirmar.
fn cmd_eqwrite(
    idx: Option<usize>,
    dialect: Dialect,
    len: u32,
    dbs: Option<String>,
    eqopt: Option<String>,
    confirm: bool,
) {
    if !confirm {
        eprintln!("recusa: escrita no dispositivo exige --confirm");
        std::process::exit(2);
    }
    let Some(sel) = sel_iface(idx) else { return };
    let path = sel.path().to_string_lossy().into_owned();
    let mut t = Transport::open_path(&path).expect("abrir interface");

    let Some(db_str) = dbs else {
        eprintln!("use --db com 5 valores separados por vírgula (ex.: 12,9,0,3,6)");
        std::process::exit(2);
    };
    let mut bands = [0u16; hg23_hid::eq::BAND_COUNT];
    let vals: Vec<&str> = db_str.split(',').collect();
    if vals.len() != hg23_hid::eq::BAND_COUNT {
        eprintln!("--db precisa de exatamente {} valores", hg23_hid::eq::BAND_COUNT);
        std::process::exit(2);
    }
    for (i, s) in vals.iter().enumerate() {
        let db: f32 = s.trim().parse().unwrap_or_else(|_| {
            eprintln!("dB inválido: {s}");
            std::process::exit(2);
        });
        bands[i] = hg23_hid::eq::db_to_value(db);
        println!("banda {}: {db:+.1} dB -> 0x{:03X}", i + 1, bands[i]);
    }

    // estado anterior (restauração manual)
    if let Some(st) = t.eq_read_state(dialect, len) {
        let dbs_now: Vec<String> = st.bands.iter().map(|v| format!("{:+.1}", hg23_hid::eq::value_to_db(*v))).collect();
        println!("estado ANTERIOR: enabled={} bands=[{}]", if st.enabled { "sim" } else { "não" }, dbs_now.join(","));
    }

    let mut ok = true;
    for (i, &v) in bands.iter().enumerate() {
        if !t.eq_write_band(dialect, len, (i + 1) as u8, v) {
            ok = false;
        }
    }
    if let Some(mode) = eqopt.as_deref() {
        let enabled = match mode {
            "on" => true,
            "off" => false,
            _ => {
                eprintln!("--eq deve ser on|off (keep = não mexer)");
                std::process::exit(2);
            }
        };
        ok &= t.set_eq_enable(dialect, len, enabled);
    }

    // readback
    if let Some(st) = t.eq_read_state(dialect, len) {
        let match_bands = st.bands.iter().zip(bands.iter()).all(|(a, b)| (a & 0x0FFF) == (b & 0x0FFF));
        println!(
            "READBACK: enabled={} bands=[{}] => {}",
            if st.enabled { "sim" } else { "não" },
            st.bands.iter().map(|v| format!("0x{:03X}", v)).collect::<Vec<_>>().join(","),
            if match_bands && ok { "ESCRITA OK" } else { "DIVERGENTE" }
        );
    }
    log_traffic(&t, "eqwrite");
}

/// Virtual 7.1 via filtro UAExt (REQUER --confirm).
fn cmd_filt71(idx: Option<usize>, on: Option<bool>, confirm: bool) {
    if !confirm {
        eprintln!("recusa: escrita no dispositivo exige --confirm");
        std::process::exit(2);
    }
    let Some(on) = on else {
        eprintln!("use --on ou --off");
        std::process::exit(2);
    };
    let _ = idx;
    match hg23_hid::filter::FilterDev::open() {
        Ok(mut f) => {
            println!("filtro aberto: {}", f.path());
            match f.virtual71(on) {
                Ok(_) => println!("Virtual 7.1 {} — OK", if on { "LIGADO" } else { "DESLIGADO" }),
                Err(e) => println!("Virtual 7.1: ERRO no IOCTL: {e}"),
            }
        }
        Err(e) => println!("filtro UAExt não abriu: {e} (dispositivo conectado? driver oficial instalado?)"),
    }
}

/// Effect mode via filtro UAExt (REQUER --confirm).
fn cmd_filtfx(mode: Option<u32>, confirm: bool) {
    if !confirm {
        eprintln!("recusa: escrita no dispositivo exige --confirm");
        std::process::exit(2);
    }
    let Some(mode) = mode else {
        eprintln!("use --mode N (0=None 1=Theater 2=Bathroom 3=Livingroom 4=StoneGallery)");
        std::process::exit(2);
    };
    match hg23_hid::filter::FilterDev::open() {
        Ok(mut f) => {
            println!("filtro aberto: {}", f.path());
            match f.effect_mode(mode) {
                Ok(_) => println!("Effect mode {mode} — OK"),
                Err(e) => println!("Effect mode: ERRO no IOCTL: {e}"),
            }
        }
        Err(e) => println!("filtro UAExt não abriu: {e}"),
    }
}

fn log_traffic(t: &Transport, tag: &str) {
    let dir = std::path::Path::new(r"C:\Users\caiqu\hg23-control\docs\runtime");
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join(format!("{tag}_{}.log", chrono_like_now()));
    let mut s = format!("== hg23-test {tag} ==\ntx={} rx={}\n", t.tx.len(), t.rx.len());
    s.push_str("\n-- TX --\n");
    for (i, p) in t.tx.iter().enumerate() {
        s.push_str(&format!("{i:04}: {}\n", p.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")));
    }
    s.push_str("\n-- RX --\n");
    for (i, p) in t.rx.iter().enumerate() {
        s.push_str(&format!("{i:04}: {}\n", p.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")));
    }
    match std::fs::write(&path, s) {
        Ok(_) => println!("[log: {}]", path.display()),
        Err(e) => eprintln!("não foi possível gravar log: {e}"),
    }
}

fn chrono_like_now() -> String {
    // Minimal timestamp without adding a dependency: seconds since epoch.
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{d}")
}

fn parse_dialect(s: &str) -> Dialect {
    match s.to_lowercase().as_str() {
        "d4" => Dialect::D4,
        _ => Dialect::D5,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().cloned().unwrap_or_else(|| "list".to_string());
    let mut idx: Option<usize> = None;
    let mut dialect = Dialect::D5;
    let mut len: u32 = 5;
    let mut zone: u8 = 0;
    let mut confirm = false;
    let mut delay: u64 = 0;
    let mut from: u16 = 0;
    let mut to: u16 = 0x2FF;
    let mut off: u16 = 0x110;
    let mut val: u8 = 0x5A;
    let mut pair = false;
    let mut db: Option<String> = None;
    let mut eqopt: Option<String> = None;
    let mut onoff: Option<bool> = None;
    let mut mode: Option<u32> = None;
    let mut it = args.into_iter().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--iface" => idx = it.next().and_then(|v| v.parse().ok()),
            "--dialect" => if let Some(v) = it.next() { dialect = parse_dialect(&v); },
            "--len" => if let Some(v) = it.next() { len = v.parse().unwrap_or(5); },
            "--zone" => if let Some(v) = it.next() { zone = v.parse().unwrap_or(0); },
            "--confirm" => confirm = true,
            "--delay" => if let Some(v) = it.next() { delay = v.parse().unwrap_or(0); },
            "--from" => if let Some(v) = it.next() { from = u32::from_str_radix(&v, 16).unwrap_or(0) as u16; },
            "--to" => if let Some(v) = it.next() { to = u32::from_str_radix(&v, 16).unwrap_or(0x2FF) as u16; },
            "--offset" => if let Some(v) = it.next() { off = u32::from_str_radix(&v, 16).unwrap_or(0x110) as u16; },
            "--value" => if let Some(v) = it.next() { val = u32::from_str_radix(&v, 16).unwrap_or(0x5A) as u8; },
            "--pair" => pair = true,
            "--db" => db = it.next(),
            "--eq" => eqopt = it.next(),
            "--on" => onoff = Some(true),
            "--off" => onoff = Some(false),
            "--mode" => mode = it.next().and_then(|v| v.parse().ok()),
            other => eprintln!("arg desconhecido: {other}"),
        }
    }
    match cmd.as_str() {
        "list" => cmd_list(),
        "probe" => cmd_probe(idx),
        "recon" => cmd_recon(idx, dialect, len, zone, delay),
        "fw" => cmd_fw(idx, dialect, len, delay),
        "zonescan" => cmd_zonescan(idx, dialect, len, delay),
        "scanraw" => cmd_scanraw(idx, dialect, len, from, to, delay),
        "mcuscan" => cmd_mcuscan(idx, dialect, len, zone, delay),
        "eqtest" => cmd_eqtest(idx, dialect, len, delay, confirm),
        "wrprobe" => cmd_wrprobe(idx, dialect, len, delay, confirm, off, val, pair),
        "writetest" => cmd_writetest(idx, dialect, len, zone, delay, confirm),
        "chipid" => cmd_chipid(idx, dialect, len),
        "eqread" => cmd_eqread(idx, dialect, len),
        "eqwrite" => cmd_eqwrite(idx, dialect, len, db, eqopt, confirm),
        "filt71" => cmd_filt71(idx, onoff, confirm),
        "filtfx" => cmd_filtfx(mode, confirm),
        other => {
            eprintln!("comando desconhecido: {other} (use: list | probe | recon | fw | zonescan | scanraw | mcuscan | eqtest | wrprobe | writetest | chipid | eqread | eqwrite | filt71 | filtfx)");
            std::process::exit(2);
        }
    }
    let _ = Duration::from_millis(0);
}
