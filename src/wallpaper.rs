use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Identifica un proceso swaybg por su PID verificado y la ruta que tiene configurada.
pub struct ProcesoSwaybg {
    pub pid: u32,
    pub ruta: String,
    ejecutable: PathBuf,
}

/// Busca swaybg en `/proc`, verificando el ejecutable real antes de leer sus argumentos.
pub fn proceso_fondo_actual() -> Option<ProcesoSwaybg> {
    let entries = fs::read_dir("/proc").ok()?;
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        let comm = match fs::read_to_string(entry.path().join("comm")) {
            Ok(comm) => comm,
            Err(_) => continue,
        };
        if comm.trim() != "swaybg" {
            continue;
        }
        let executable = match fs::read_link(entry.path().join("exe")) {
            Ok(executable) => executable,
            Err(_) => continue,
        };
        if Path::new(&executable)
            .file_name()
            .and_then(|name| name.to_str())
            != Some("swaybg")
        {
            continue;
        }

        let cmdline = match fs::read(entry.path().join("cmdline")) {
            Ok(cmdline) => cmdline,
            Err(_) => continue,
        };
        let args: Vec<String> = cmdline
            .split(|byte| *byte == 0)
            .filter(|part| !part.is_empty())
            .map(|part| String::from_utf8_lossy(part).into_owned())
            .collect();
        let image_arg = args.iter().position(|arg| arg == "-i" || arg == "--image");
        if let Some(path) = image_arg.and_then(|index| args.get(index + 1)) {
            return Some(ProcesoSwaybg {
                pid,
                ruta: path.clone(),
                ejecutable: executable,
            });
        }
    }
    None
}

/// Devuelve la ruta del fondo configurado por el proceso swaybg verificado.
pub fn ruta_fondo_actual() -> Option<String> {
    proceso_fondo_actual().map(|proceso| proceso.ruta)
}

/// Cambia el fondo y termina únicamente el swaybg actual que se identificó en `/proc`.
pub fn aplicar_fondo(path: &str) -> io::Result<()> {
    let proceso = proceso_fondo_actual();
    let ejecutable = if let Some(proceso) = proceso {
        let pid = proceso.pid.to_string();
        let mut ultimo_error = None;
        let mut senal_enviada = false;

        // Se usa una ruta fija y argumentos separados; no se consulta PATH ni se inicia una shell.
        for kill_path in ["/bin/kill", "/usr/bin/kill"] {
            match Command::new(kill_path).args(["-TERM", &pid]).status() {
                Ok(status) if status.success() => {
                    senal_enviada = true;
                    break;
                }
                Ok(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "no se pudo detener el proceso swaybg identificado",
                    ));
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    ultimo_error = Some(error);
                }
                Err(error) => return Err(error),
            }
        }

        if !senal_enviada {
            return Err(ultimo_error.unwrap_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "no se encontró el comando kill")
            }));
        }
        proceso.ejecutable
    } else {
        buscar_swaybg_sistema().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no se encontró un swaybg del sistema confiable",
            )
        })?
    };

    Command::new(ejecutable)
        .args(["-i", path, "-m", "fill"])
        .spawn()?;
    Ok(())
}

/// Busca swaybg en ubicaciones del sistema sin depender del PATH heredado.
fn buscar_swaybg_sistema() -> Option<PathBuf> {
    ["/usr/bin/swaybg", "/usr/local/bin/swaybg", "/bin/swaybg"]
        .iter()
        .map(PathBuf::from)
        .find(|path| {
            fs::metadata(path)
                .map(|metadata| {
                    metadata.is_file()
                        && metadata.uid() == 0
                        && metadata.permissions().mode() & 0o111 != 0
                        && metadata.permissions().mode() & 0o022 == 0
                })
                .unwrap_or(false)
        })
}
