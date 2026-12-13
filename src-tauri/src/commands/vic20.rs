use super::c64::Region;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CartridgeSlot {
    Cart2,
    Cart4,
    Cart6,
    CartA,
    CartB,
    CartMega,
}

impl CartridgeSlot {
    pub fn vice_switch(self) -> &'static str {
        match self {
            Self::Cart2 => "-cart2",
            Self::Cart4 => "-cart4",
            Self::Cart6 => "-cart6",
            Self::CartA => "-cartA",
            Self::CartB => "-cartB",
            Self::CartMega => "-cartmega",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cart2 => "$2000",
            Self::Cart4 => "$4000",
            Self::Cart6 => "$6000",
            Self::CartA => "$A000",
            Self::CartB => "$B000",
            Self::CartMega => "Mega-Cart",
        }
    }

    fn from_address(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "2000" | "2" => Some(Self::Cart2),
            "4000" | "4" => Some(Self::Cart4),
            "6000" | "6" => Some(Self::Cart6),
            "a000" | "a" => Some(Self::CartA),
            "b000" | "b" => Some(Self::CartB),
            "mega" | "megacart" => Some(Self::CartMega),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CartridgeSpec {
    Single(CartridgeSlot),
    Multi(Vec<(CartridgeSlot, String)>),
}

impl CartridgeSpec {
    fn summary(&self) -> String {
        match self {
            Self::Single(slot) => slot.label().to_string(),
            Self::Multi(parts) => parts
                .iter()
                .map(|(slot, _)| slot.label())
                .collect::<Vec<_>>()
                .join(" + "),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Overrides {
    pub region: Option<Region>,
    pub memory: Option<String>,
    pub true_drive: Option<bool>,
    pub virtual_devices: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Layers {
    pub global: Overrides,
    pub game: Overrides,
    pub retroarch_config: Option<String>,
}

#[derive(Debug, Default)]
pub struct Metadata {
    pub region: String,
    pub true_drive: String,
    pub gemus: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Value<T: Serialize> {
    pub value: Option<T>,
    pub source: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resolved {
    pub region: Value<Region>,
    pub memory: Value<String>,
    pub true_drive: Value<bool>,
    pub virtual_devices: Value<bool>,
    pub cartridge: Option<String>,
    #[serde(skip)]
    pub cartridge_spec: Option<CartridgeSpec>,
    #[serde(skip)]
    pub ram_init: Option<u8>,
    pub warnings: Vec<String>,
}

fn region(value: &str) -> Option<Region> {
    match value.trim().to_ascii_uppercase().as_str() {
        "1" | "3" | "4" | "P" | "B" => Some(Region::Pal),
        "2" | "N" => Some(Region::Ntsc),
        _ => None,
    }
}

fn boolean(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "yes" | "true" => Some(true),
        "0" | "no" | "false" => Some(false),
        _ => None,
    }
}

/// Validates and normalizes a VIC-20 memory expansion specifier to a VICE `-memory` value.
pub fn normalize_memory(value: &str) -> Option<String> {
    let trimmed = value.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "none" | "unexpanded" | "0" | "0k" => Some("none".into()),
        "3k" => Some("3k".into()),
        "8k" => Some("8k".into()),
        "16k" => Some("16k".into()),
        "24k" => Some("24k".into()),
        "32k" | "35k" | "all" => Some("all".into()),
        _ => {
            let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            if parts.is_empty()
                || !parts
                    .iter()
                    .all(|part| matches!(*part, "0" | "1" | "2" | "3" | "5"))
            {
                return None;
            }
            Some(parts.join(","))
        }
    }
}

fn choose<T: Clone + Serialize>(
    game: Option<T>,
    global: Option<T>,
    gemus: Option<T>,
    database: Option<T>,
) -> Value<T> {
    for (value, source) in [
        (game, "Game override"),
        (global, "Global override"),
        (gemus, "GEMUS"),
        (database, "Database"),
    ] {
        if value.is_some() {
            return Value { value, source };
        }
    }
    Value {
        value: None,
        source: "Emulator default",
    }
}

pub fn resolve(metadata: &Metadata, layers: &Layers) -> Result<Resolved, String> {
    let global_memory = match layers.global.memory.as_deref() {
        Some(raw) if !raw.trim().is_empty() => Some(
            normalize_memory(raw)
                .ok_or_else(|| format!("VIC-20 memory expansion '{raw}' is not supported"))?,
        ),
        _ => None,
    };
    let game_memory = match layers.game.memory.as_deref() {
        Some(raw) if !raw.trim().is_empty() => Some(
            normalize_memory(raw)
                .ok_or_else(|| format!("VIC-20 memory expansion '{raw}' is not supported"))?,
        ),
        _ => None,
    };

    let mut gemus_memory: Option<String> = None;
    let mut gemus_true_drive: Option<bool> = None;
    let mut gemus_virtual_devices: Option<bool> = None;
    let mut single_cart: Option<CartridgeSlot> = None;
    let mut multi_cart: Vec<(CartridgeSlot, String)> = Vec::new();
    let mut ram_init: Option<u8> = None;
    let mut warnings = Vec::new();

    for line in metadata
        .gemus
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with([';', '#']))
    {
        let Some((key, value)) = line.split_once('=') else {
            warnings.push(format!("Unrecognised GEMUS instruction: {line}"));
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        let supported = match key.as_str() {
            "memory" => {
                if let Some(normalized) = normalize_memory(value) {
                    gemus_memory = Some(normalized);
                    true
                } else {
                    false
                }
            }
            "xram" => match value.to_ascii_lowercase().as_str() {
                "off" | "no" | "false" | "0" => {
                    gemus_memory = Some("none".into());
                    true
                }
                _ => false,
            },
            "cart" => {
                if let Some(slot) = CartridgeSlot::from_address(value) {
                    single_cart = Some(slot);
                    true
                } else {
                    false
                }
            }
            "cart2000" | "cart4000" | "cart6000" | "carta000" | "cartb000" => {
                let addr = key.strip_prefix("cart").unwrap_or("");
                if let Some(slot) = CartridgeSlot::from_address(addr) {
                    if !value.is_empty() {
                        multi_cart.push((slot, value.to_string()));
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            "ram" => {
                if let Ok(pattern) = value.parse::<u8>() {
                    ram_init = Some(pattern);
                    true
                } else {
                    false
                }
            }
            "vtde" => {
                gemus_true_drive = boolean(value);
                gemus_true_drive.is_some()
            }
            "vyde" => {
                gemus_virtual_devices = boolean(value);
                gemus_virtual_devices.is_some()
            }
            "msg" => {
                warnings.push(value.to_string());
                true
            }
            _ => false,
        };
        if !supported {
            warnings.push(format!("GEMUS instruction not applied: {line}"));
        }
    }

    let cartridge_spec = if !multi_cart.is_empty() {
        Some(CartridgeSpec::Multi(multi_cart))
    } else {
        single_cart.map(CartridgeSpec::Single)
    };

    let true_drive = choose(
        layers.game.true_drive,
        layers.global.true_drive,
        gemus_true_drive,
        boolean(&metadata.true_drive),
    );
    let mut virtual_devices = choose(
        layers.game.virtual_devices,
        layers.global.virtual_devices,
        gemus_virtual_devices,
        None,
    );
    if virtual_devices.value.is_none() {
        if let Some(enabled) = true_drive.value {
            virtual_devices = Value {
                value: Some(!enabled),
                source: "Derived from true-drive",
            };
        }
    }
    if true_drive.value == Some(false) && virtual_devices.value == Some(false) {
        warnings.push("True-drive emulation and virtual device traps are both disabled; disk games may not load.".into());
    }

    let mut memory = choose(game_memory, global_memory, gemus_memory, None);
    if memory.value.is_none() {
        memory = Value {
            value: Some("none".into()),
            source: "Database (unexpanded)",
        };
    }

    Ok(Resolved {
        region: choose(
            layers.game.region,
            layers.global.region,
            None,
            region(&metadata.region),
        ),
        memory,
        true_drive,
        virtual_devices,
        cartridge: cartridge_spec.as_ref().map(CartridgeSpec::summary),
        cartridge_spec,
        ram_init,
        warnings,
    })
}

pub fn vice_args(settings: &Resolved) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(region) = settings.region.value {
        args.push(
            match region {
                Region::Pal => "-pal",
                Region::Ntsc => "-ntsc",
            }
            .into(),
        );
    }
    if let Some(memory) = settings.memory.value.as_deref() {
        args.extend(["-memory".into(), memory.to_string()]);
    }
    if let Some(enabled) = settings.true_drive.value {
        for drive in [8, 9] {
            args.push(format!(
                "{}drive{drive}truedrive",
                if enabled { "-" } else { "+" }
            ));
        }
    }
    if let Some(enabled) = settings.virtual_devices.value {
        for device in [1, 2, 4, 5, 6, 7, 8, 9, 10, 11] {
            args.push(format!(
                "{}trapdevice{device}",
                if enabled { "-" } else { "+" }
            ));
        }
    }
    args
}

/// Appends optional VICE switches (`+cart` for non-cartridge launches, `-raminitstartvalue`)
/// only when the probed `xvic` build advertises them.
pub fn optional_vice_args(
    settings: &Resolved,
    is_cartridge_launch: bool,
    capabilities: &super::vice_compat::Capabilities,
) -> Vec<String> {
    let mut extra = Vec::new();
    if !is_cartridge_launch && capabilities.switches.contains("+cart") {
        extra.push("+cart".into());
    }
    if let Some(pattern) = settings.ram_init {
        if capabilities.switches.contains("-raminitstartvalue") {
            extra.extend(["-raminitstartvalue".into(), pattern.to_string()]);
        }
    }
    extra
}

fn infer_cartridge_slot_from_path(path: &Path) -> Option<CartridgeSlot> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "20" => return Some(CartridgeSlot::Cart2),
        "40" => return Some(CartridgeSlot::Cart4),
        "60" => return Some(CartridgeSlot::Cart6),
        "a0" => return Some(CartridgeSlot::CartA),
        "b0" => return Some(CartridgeSlot::CartB),
        _ => {}
    }
    if ext == "crt" {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if stem.ends_with("-2000") || stem.ends_with("_2000") {
            return Some(CartridgeSlot::Cart2);
        }
        if stem.ends_with("-4000") || stem.ends_with("_4000") {
            return Some(CartridgeSlot::Cart4);
        }
        if stem.ends_with("-6000") || stem.ends_with("_6000") {
            return Some(CartridgeSlot::Cart6);
        }
        if stem.ends_with("-a000") || stem.ends_with("_a000") {
            return Some(CartridgeSlot::CartA);
        }
        if stem.ends_with("-b000") || stem.ends_with("_b000") {
            return Some(CartridgeSlot::CartB);
        }
    }
    None
}

fn find_cartridge_part<'a>(files: &'a [PathBuf], stem: &str) -> Option<&'a PathBuf> {
    let target = stem.replace('\\', "/");
    let target_name = Path::new(&target)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&target);
    let target_stem = Path::new(&target)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(target_name);

    files
        .iter()
        .find(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(target_name))
        })
        .or_else(|| {
            files.iter().find(|path| {
                path.file_stem().and_then(|s| s.to_str()).is_some_and(|s| {
                    s.eq_ignore_ascii_case(target_name) || s.eq_ignore_ascii_case(target_stem)
                })
            })
        })
}

/// Resolves VIC-20 cartridge attachment arguments (`-cart2`, `-cartA`, `-cartmega`, etc.).
/// Returns `Ok(Some(args))` when this launch is a cartridge (and must NOT use `-autostart`),
/// or `Ok(None)` for standard disk/tape/PRG launches.
pub fn resolve_cartridge_args(
    settings: &Resolved,
    primary: &Path,
    files: &[PathBuf],
) -> Result<Option<Vec<String>>, String> {
    match &settings.cartridge_spec {
        Some(CartridgeSpec::Multi(parts)) => {
            let mut args = Vec::with_capacity(parts.len() * 2);
            for (slot, stem) in parts {
                let matched = find_cartridge_part(files, stem).ok_or_else(|| {
                    format!(
                        "VIC-20 cartridge file '{stem}' for {} was not found in the archive.",
                        slot.label()
                    )
                })?;
                args.push(slot.vice_switch().into());
                args.push(matched.to_string_lossy().to_string());
            }
            Ok(Some(args))
        }
        Some(CartridgeSpec::Single(slot)) => Ok(Some(vec![
            slot.vice_switch().into(),
            primary.to_string_lossy().to_string(),
        ])),
        None => Ok(infer_cartridge_slot_from_path(primary).map(|slot| {
            vec![
                slot.vice_switch().into(),
                primary.to_string_lossy().to_string(),
            ]
        })),
    }
}

fn metadata_from_connection(
    conn: &rusqlite::Connection,
    game_id: &str,
) -> rusqlite::Result<Metadata> {
    use rusqlite::OptionalExtension;
    let mut stmt = conn.prepare("PRAGMA table_info(Games)")?;
    let columns = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    let expression = |column: &str| {
        if columns.iter().any(|c| c.eq_ignore_ascii_case(column)) {
            format!("COALESCE({column}, '')")
        } else {
            "''".into()
        }
    };
    let scope = if columns.iter().any(|c| c == "platform_id") {
        " AND platform_id='vic20'"
    } else {
        ""
    };
    let sql = format!(
        "SELECT {}, {}, {} FROM Games WHERE GA_Id=?1{scope}",
        expression("V_PalNTSC"),
        expression("V_TrueDriveEmu"),
        expression("Gemus")
    );
    Ok(conn
        .query_row(&sql, [game_id], |row| {
            Ok(Metadata {
                region: row.get(0)?,
                true_drive: row.get(1)?,
                gemus: row.get(2)?,
            })
        })
        .optional()?
        .unwrap_or_default())
}

pub fn load_metadata(game_id: Option<&str>) -> Metadata {
    let Some(game_id) = game_id else {
        return Metadata::default();
    };
    let Ok(conn) = rusqlite::Connection::open_with_flags(
        crate::database::get_db_path(),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    ) else {
        return Metadata::default();
    };
    metadata_from_connection(&conn, game_id).unwrap_or_default()
}

fn config_value(text: &str, key: &str) -> Option<String> {
    text.lines()
        .filter_map(|line| {
            let (name, value) = line.trim().split_once('=')?;
            if name.trim() != key {
                return None;
            }
            let value = value.trim();
            Some(if let Some(quoted) = value.strip_prefix('"') {
                quoted.split('"').next().unwrap_or("").to_string()
            } else {
                value.split('#').next().unwrap_or("").trim().to_string()
            })
        })
        .next_back()
}

fn replace_option(text: &mut String, key: &str, value: &str) {
    *text = text
        .lines()
        .filter(|line| {
            line.split_once('=')
                .is_none_or(|(name, _)| name.trim() != key)
        })
        .map(|line| format!("{line}\n"))
        .collect();
    text.push_str(&format!("{key} = \"{value}\"\n"));
}

fn retroarch_memory_option(memory: &str) -> Option<&'static str> {
    match memory {
        "none" => Some("none"),
        "3k" => Some("3kB"),
        "8k" => Some("8kB"),
        "16k" => Some("16kB"),
        "24k" => Some("24kB"),
        "all" => Some("35kB"),
        _ => None,
    }
}

fn retroarch_options(settings: &Resolved, existing: &str) -> String {
    let mut text = existing.to_string();
    if let Some(region) = settings.region.value {
        replace_option(
            &mut text,
            "vice_vic20_model",
            if region == Region::Pal {
                "VIC20 PAL"
            } else {
                "VIC20 NTSC"
            },
        );
    }
    if let Some(memory) = settings
        .memory
        .value
        .as_deref()
        .and_then(retroarch_memory_option)
    {
        replace_option(&mut text, "vice_vic20_memory_expansions", memory);
    }
    for (key, value) in [
        ("vice_drive_true_emulation", settings.true_drive.value),
        ("vice_virtual_device_traps", settings.virtual_devices.value),
    ] {
        if let Some(enabled) = value {
            replace_option(&mut text, key, if enabled { "enabled" } else { "disabled" });
        }
    }
    text
}

fn config_path(value: &str, base: &Path) -> PathBuf {
    let normalized = value.replace('\\', "/");
    if let Some(suffix) = normalized.strip_prefix(":/") {
        return base.join(suffix);
    }
    let path = PathBuf::from(&normalized);
    if let Some(suffix) = normalized.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(suffix);
        }
    }
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn find_retroarch_config(emulator: &Path, layers: &Layers) -> Result<Option<PathBuf>, String> {
    if let Some(config) = layers
        .retroarch_config
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        let config = PathBuf::from(config.replace('\\', "/"));
        if !config.is_file() {
            return Err("The configured RetroArch configuration file does not exist".into());
        }
        return Ok(Some(config));
    }
    let mut candidates = vec![emulator
        .parent()
        .unwrap_or(Path::new("."))
        .join("retroarch.cfg")];
    if let Some(appdata) = std::env::var_os("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("RetroArch/retroarch.cfg"));
    }
    if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
        candidates.push(PathBuf::from(config).join("retroarch/retroarch.cfg"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(&home).join(".config/retroarch/retroarch.cfg"));
        candidates.push(
            PathBuf::from(home).join("Library/Application Support/RetroArch/config/retroarch.cfg"),
        );
    }
    Ok(candidates.into_iter().find(|p| p.is_file()))
}

fn quote_command(value: &str) -> Result<String, String> {
    if value.contains(['"', '\n', '\r', '\0']) {
        return Err(
            "A VIC-20 launch path contains unsupported quotes or control characters".into(),
        );
    }
    Ok(format!("\"{}\"", value.replace('\\', "/")))
}

pub fn prepare_retroarch(
    dir: &Path,
    emulator: &Path,
    content: &Path,
    primary: &Path,
    files: &[PathBuf],
    settings: &Resolved,
    layers: &Layers,
) -> Result<(PathBuf, PathBuf), String> {
    let config_path = find_retroarch_config(emulator, layers)?;
    let config = config_path
        .as_ref()
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let base = config_path
        .as_deref()
        .and_then(Path::parent)
        .or_else(|| emulator.parent())
        .unwrap_or(Path::new("."));
    let options_path = config_value(&config, "core_options_path")
        .filter(|s| !s.is_empty())
        .map(|s| self::config_path(&s, base))
        .unwrap_or_else(|| base.join("retroarch-core-options.cfg"));
    let mut existing = if options_path.is_file() {
        std::fs::read_to_string(&options_path).map_err(|e| e.to_string())?
    } else {
        String::new()
    };
    let core_name = "VICE xvic";
    let config_directory = config_value(&config, "rgui_config_directory")
        .filter(|s| !s.is_empty())
        .map(|s| self::config_path(&s, base))
        .unwrap_or_else(|| base.join("config"));
    let core_options = config_directory
        .join(core_name)
        .join(format!("{core_name}.opt"));
    if config_value(&config, "global_core_options").as_deref() != Some("true")
        && core_options.is_file()
    {
        existing.push('\n');
        existing.push_str(&std::fs::read_to_string(core_options).map_err(|e| e.to_string())?);
    }
    let options = dir.join("vic20-core-options.cfg");
    std::fs::write(&options, retroarch_options(settings, &existing)).map_err(|e| e.to_string())?;
    let fragment = dir.join("vic20-launch.cfg");
    std::fs::write(
        &fragment,
        format!(
            "core_options_path = {}\nglobal_core_options = \"true\"\ngame_specific_options = \"false\"\nauto_overrides_enable = \"false\"\nconfig_save_on_exit = \"false\"\n",
            quote_command(&options.to_string_lossy())?
        ),
    )
    .map_err(|e| e.to_string())?;

    let cart_args = resolve_cartridge_args(settings, primary, files)?;
    let needs_custom_memory_cmd = settings
        .memory
        .value
        .as_deref()
        .is_some_and(|m| retroarch_memory_option(m).is_none());

    let content = if cart_args.is_some() || needs_custom_memory_cmd {
        let command = dir
            .join(content.file_name().unwrap_or(std::ffi::OsStr::new("game")))
            .with_extension("cmd");
        let mut args = vice_args(settings);
        args.retain(|arg| {
            !(arg.starts_with(['-', '+'])
                && (arg.contains("truedrive")
                    || arg
                        .get(1..)
                        .is_some_and(|arg| arg.starts_with("trapdevice"))))
        });
        if let Some(cart_args) = cart_args {
            args.extend(cart_args);
        } else {
            args.extend(["-autostart".into(), primary.to_string_lossy().to_string()]);
            if primary != content {
                args.push(content.to_string_lossy().to_string());
            }
        }
        let text = args
            .iter()
            .map(|arg| quote_command(arg))
            .collect::<Result<Vec<_>, _>>()?
            .join(" ");
        std::fs::write(&command, text).map_err(|e| e.to_string())?;
        command
    } else {
        content.to_path_buf()
    };
    Ok((content, fragment))
}

#[tauri::command]
pub fn get_vic20_launch_settings(game_id: String, layers: Layers) -> Result<Resolved, String> {
    resolve(&load_metadata(Some(&game_id)), &layers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_decode_numeric_legacy_and_unknown_without_ntsc_fallback() {
        for (code, expected) in [
            ("1", Some(Region::Pal)),
            ("2", Some(Region::Ntsc)),
            ("3", Some(Region::Pal)),
            ("4", Some(Region::Pal)),
            (" p ", Some(Region::Pal)),
            ("N", Some(Region::Ntsc)),
            ("B", Some(Region::Pal)),
            ("0", None),
            ("", None),
        ] {
            let resolved = resolve(
                &Metadata {
                    region: code.into(),
                    ..Default::default()
                },
                &Layers::default(),
            )
            .unwrap();
            assert_eq!(resolved.region.value, expected, "{code:?}");
        }
    }

    #[test]
    fn resolves_memory_expansions_and_defaults_to_unexpanded() {
        for (gemus, expected) in [
            ("", "none"),
            ("memory=3k", "3k"),
            ("memory=8k", "8k"),
            ("memory=16k", "16k"),
            ("memory=24k", "24k"),
            ("memory=32k", "all"),
            ("memory=1,5", "1,5"),
            ("memory=3,5", "3,5"),
            ("memory=5", "5"),
            ("xram=off\ncart=a000", "none"),
        ] {
            let resolved = resolve(
                &Metadata {
                    region: "1".into(),
                    gemus: gemus.into(),
                    ..Default::default()
                },
                &Layers::default(),
            )
            .unwrap();
            assert_eq!(
                resolved.memory.value.as_deref(),
                Some(expected),
                "{gemus:?}"
            );
        }
    }

    #[test]
    fn resolves_single_and_multipart_cartridges() {
        let single = resolve(
            &Metadata {
                region: "1".into(),
                gemus: "ram=255\ncart=a000".into(),
                ..Default::default()
            },
            &Layers::default(),
        )
        .unwrap();
        assert_eq!(single.cartridge.as_deref(), Some("$A000"));
        assert_eq!(single.ram_init, Some(255));
        let args = resolve_cartridge_args(&single, Path::new("/tmp/gorf-a000.crt"), &[])
            .unwrap()
            .unwrap();
        assert_eq!(args, ["-cartA", "/tmp/gorf-a000.crt"]);

        let multi = resolve(
            &Metadata {
                region: "1".into(),
                gemus: "cart2000=Donkey Kong PAL-2000\r\ncarta000=Donkey Kong PAL-A000".into(),
                ..Default::default()
            },
            &Layers::default(),
        )
        .unwrap();
        assert_eq!(multi.cartridge.as_deref(), Some("$2000 + $A000"));
        let files = vec![
            PathBuf::from("/tmp/Donkey Kong PAL-2000.crt"),
            PathBuf::from("/tmp/Donkey Kong PAL-A000.crt"),
        ];
        let multi_args = resolve_cartridge_args(&multi, &files[0], &files)
            .unwrap()
            .unwrap();
        assert_eq!(
            multi_args,
            [
                "-cart2",
                "/tmp/Donkey Kong PAL-2000.crt",
                "-cartA",
                "/tmp/Donkey Kong PAL-A000.crt"
            ]
        );
    }

    #[test]
    fn game_overrides_global_then_gemus_then_database() {
        let metadata = Metadata {
            region: "1".into(),
            true_drive: "1".into(),
            gemus: "memory=16k".into(),
        };
        let mut layers = Layers::default();
        let base = resolve(&metadata, &layers).unwrap();
        assert_eq!(base.region.value, Some(Region::Pal));
        assert_eq!(base.memory.value.as_deref(), Some("16k"));
        assert_eq!(base.memory.source, "GEMUS");
        assert_eq!(base.true_drive.value, Some(true));
        assert_eq!(base.virtual_devices.value, Some(false));

        layers.global.memory = Some("8k".into());
        layers.global.region = Some(Region::Ntsc);
        let with_global = resolve(&metadata, &layers).unwrap();
        assert_eq!(with_global.memory.value.as_deref(), Some("8k"));
        assert_eq!(with_global.memory.source, "Global override");
        assert_eq!(with_global.region.value, Some(Region::Ntsc));

        layers.game.memory = Some("32k".into());
        let with_game = resolve(&metadata, &layers).unwrap();
        assert_eq!(with_game.memory.value.as_deref(), Some("all"));
        assert_eq!(with_game.memory.source, "Game override");
    }

    #[test]
    fn unknown_gemus_instructions_warn_without_failing() {
        let resolved = resolve(
            &Metadata {
                region: "1".into(),
                gemus: ";comment\nmemory=8k\nPOKE=25,6\nload=town".into(),
                ..Default::default()
            },
            &Layers::default(),
        )
        .unwrap();
        assert_eq!(resolved.memory.value.as_deref(), Some("8k"));
        assert_eq!(resolved.warnings.len(), 2);
    }

    #[test]
    fn retroarch_prepares_vic20_options_and_cmd_for_cartridges() {
        let dir = tempfile::tempdir().unwrap();
        let emu = dir.path().join("retroarch");
        let files = vec![
            dir.path().join("Ms Pacman PAL-6000.crt"),
            dir.path().join("Ms Pacman PAL-A000.crt"),
        ];
        let settings = resolve(
            &Metadata {
                region: "1".into(),
                true_drive: "0".into(),
                gemus: "cart6000=Ms Pacman PAL-6000\ncarta000=Ms Pacman PAL-A000".into(),
            },
            &Layers::default(),
        )
        .unwrap();
        let (content, fragment) = prepare_retroarch(
            dir.path(),
            &emu,
            &files[0],
            &files[0],
            &files,
            &settings,
            &Layers::default(),
        )
        .unwrap();
        assert_eq!(content.extension().and_then(|e| e.to_str()), Some("cmd"));
        let cmd = std::fs::read_to_string(&content).unwrap();
        assert!(cmd.contains("\"-pal\""));
        assert!(cmd.contains("\"-memory\" \"none\""));
        assert!(cmd.contains("\"-cart6\""));
        assert!(cmd.contains("\"-cartA\""));
        assert!(!cmd.contains("-autostart"));

        let opts = std::fs::read_to_string(dir.path().join("vic20-core-options.cfg")).unwrap();
        assert!(opts.contains("vice_vic20_model = \"VIC20 PAL\""));
        assert!(opts.contains("vice_vic20_memory_expansions = \"none\""));
        assert!(opts.contains("vice_drive_true_emulation = \"disabled\""));
        assert!(opts.contains("vice_virtual_device_traps = \"enabled\""));
        assert!(fragment.is_file());
    }
}
