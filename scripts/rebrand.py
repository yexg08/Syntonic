# aplica el nombre de syntonic sobre el codigo del proyecto original
# se puede volver a correr despues de traer cambios de upstream (desde la raiz del repo)

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
missing = []


crlf = set()


def read(path):
    text = path.read_bytes().decode("utf-8")
    # en windows git deja los archivos con CRLF (se normaliza para buscar)
    if "\r\n" in text:
        crlf.add(path)
    return text.replace("\r\n", "\n")


def write(path, text):
    if path in crlf:
        text = text.replace("\n", "\r\n")
    path.write_bytes(text.encode("utf-8"))


def rename_visible(path, comment):
    # los comentarios se dejan como estan para chocar menos con upstream
    lines = read(path).split("\n")
    out = []
    for line in lines:
        if not line.lstrip().startswith(comment):
            line = line.replace("rocks.zapfast.ZapFast", "io.github.yexg08.Syntonic")
            line = line.replace("ZapFast", "Syntonic")
        out.append(line)
    if out != lines:
        write(path, "\n".join(out))


def swap(name, old, new):
    path = ROOT / name
    text = read(path)
    if old in text:
        write(path, text.replace(old, new))
    elif new not in text:
        missing.append(f"{name}: {old!r}")


for path in [*ROOT.glob("src/**/*.rs"), ROOT / "build.rs"]:
    rename_visible(path, "//")
for path in ROOT.glob("assets/i18n/*.po*"):
    rename_visible(path, "#")

# identificadores internos (carpetas de datos, arranque automatico, notificaciones)
swap("Cargo.toml", '[[bin]]\nname = "zapfast"', '[[bin]]\nname = "syntonic"')
swap("tests/update_flags.rs", "CARGO_BIN_EXE_zapfast", "CARGO_BIN_EXE_syntonic")
swap("src/main.rs", '#[command(name = "zapfast"', '#[command(name = "syntonic"')
swap("src/main.rs", 'icon: Some("zapfast".into())', 'icon: Some("syntonic".into())')
swap("src/app.rs", 'id: "zapfast",', 'id: "syntonic",')
swap("src/autostart.rs", 'Autostart::new("zapfast",', 'Autostart::new("syntonic",')
swap("src/paths.rs", 'ProjectDirs::from("me", "paolino", name)', 'ProjectDirs::from("io.github", "yexg08", name)')
swap("src/paths.rs", 'Self::of("zapfast")', 'Self::of("syntonic")')
swap("src/notify.rs", "me.paolino.zapfast", "io.github.yexg08.syntonic")
swap("packaging/windows/zapfast.iss", "me.paolino.zapfast", "io.github.yexg08.syntonic")
swap("src/notify.rs", '.desktop_entry("zapfast")', '.desktop_entry("syntonic")')
swap("src/notify.rs", '.icon("zapfast")', '.icon("syntonic")')
swap("src/notify.rs", "[0x00, 0xa8, 0x84]", "[0xf4, 0xf1, 0xec]")

# colores de la S (icono de respaldo y plantilla de la barra de macos)
swap("src/util.rs", "const INK: f32 = 14.0;", "const INK: f32 = 79.0;")
swap("src/util.rs", "const DISC: f32 = 168.0;", "const DISC: f32 = 241.0;")
swap(
    "src/util.rs",
    "rgba[index] = 0;\n            rgba[index + 1] = 168;\n            rgba[index + 2] = 132;",
    "rgba[index] = 59;\n            rgba[index + 1] = 53;\n            rgba[index + 2] = 224;",
)

# el actualizador nunca debe instalar nada del proyecto original
updates = ROOT / "src/updates.rs"
config = """// syntonic solo se actualiza desde sus propias releases (firmadas por su flujo de GitHub)
pub const CONFIG: UpdateConfig = UpdateConfig {
    publisher_key: Some(include_str!("../assets/update-public-key.hex")),
    ..UpdateConfig::new(
        "yexg08/Syntonic",
        "Syntonic",
        "syntonic",
        env!("CARGO_PKG_VERSION"),
    )
};
"""
text = read(updates)
if "yexg08/Syntonic" not in text:
    text, found = re.subn(
        r"/// [^\n]*releases and the names[^\n]*\npub const CONFIG: UpdateConfig = UpdateConfig \{.*?\n\};\n",
        lambda _: config,
        text,
        flags=re.S,
    )
    if not found:
        missing.append("src/updates.rs: CONFIG")
    text = text.replace("{MacConfig, ReqwestTransport, UpdateConfig}", "{ReqwestTransport, UpdateConfig}")
    text = text.replace('assert_eq!(CONFIG.slug, "zapfast");', 'assert_eq!(CONFIG.slug, "syntonic");')
    write(updates, text)
swap(
    "src/settings.rs",
    "            download_updates_automatically: false,\n            save_contacts_to_phone",
    "            download_updates_automatically: true,\n            save_contacts_to_phone",
)
swap("src/settings.rs", "assert!(!parsed.download_updates_automatically);", "assert!(parsed.download_updates_automatically);")

if missing:
    print("no encontrado (revisar a mano):")
    print("\n".join(missing))
    sys.exit(1)
print("listo")
