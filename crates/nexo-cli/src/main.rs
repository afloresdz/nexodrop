//! Consola interactiva del motor. `ayuda` muestra las órdenes.

use std::{env, path::PathBuf};

use anyhow::{Context, bail};
use nexo_core::{Event, Nexo, Options, PromptKind, Visibility};
use tokio::io::{AsyncBufReadExt, BufReader};

const HELP: &str = "\
ver                         dispositivos, envíos y portapapeles
visible | privado           quién puede encontrar este equipo
emparejar <nº|ip:puerto>    empareja con un equipo
si | si otro | no           responde a la pregunta pendiente; «otro» empareja el equipo de otra persona
enviar <nº> <ruta>          envía un archivo o carpeta
abrir <nº> <url>            abre un enlace en otro equipo
cascos                      trae los cascos a este equipo
olvidar <nº>                desempareja; si es de los tuyos, en todos
desvincular                 saca este equipo de los tuyos
salir";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).init();
    let mut args = env::args().skip(1);
    let home = PathBuf::from(env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).unwrap_or(".".into()));
    let mut options = Options {
        data_dir: home.join(".nexo-cli"),
        name: nexo_platform::device_name(),
        downloads: home.join("NexoDrop"),
        port: 0,
        discovery: true,
    };
    let mut clipboard = true;
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("falta el valor de {arg}"));
        match arg.as_str() {
            "--datos" => options.data_dir = value()?.into(),
            "--descargas" => options.downloads = value()?.into(),
            "--nombre" => options.name = value()?,
            "--puerto" => options.port = value()?.parse()?,
            "--sin-mdns" => options.discovery = false,
            "--sin-portapapeles" => clipboard = false,
            _ => bail!("opción desconocida: {arg}"),
        }
    }
    std::fs::create_dir_all(&options.downloads)?;

    // IOBluetooth necesita un bucle de eventos de macOS, que aquí no existe.
    let mut host = nexo_platform::host(cfg!(not(target_os = "macos")));
    if !clipboard {
        host.clipboard = None;
    }
    let nexo = Nexo::start(options, host).await?;
    println!("{} · puerto {} · {}", nexo.snapshot().me.name, nexo.port(), &nexo.id().to_string()[..8]);

    let mut events = nexo.events();
    tokio::spawn(async move {
        while let Ok(e) = events.recv().await {
            match e {
                Event::Prompt(p) => match p.kind {
                    PromptKind::Pair { code, .. } => println!("¿{} muestra el código {code}? (si/no)", p.device_name),
                    PromptKind::Files { title, files, size } => {
                        println!("{} envía {title} ({files} archivos, {size} bytes). ¿Aceptar? (si/no)", p.device_name)
                    }
                },
                other => println!("{other:?}"),
            }
        }
    });

    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Some(line) = lines.next_line().await? {
        match run(&nexo, line.trim()).await {
            Ok(true) => {}
            Ok(false) => break,
            Err(e) => println!("error: {e:#}"),
        }
    }
    nexo.shutdown();
    Ok(())
}

async fn run(nexo: &Nexo, line: &str) -> anyhow::Result<bool> {
    let mut parts = line.splitn(3, ' ');
    let (cmd, a, b) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let device = |n: &str| -> anyhow::Result<_> {
        let i: usize = n.parse().context("número de dispositivo")?;
        Ok(nexo.snapshot().devices.get(i.wrapping_sub(1)).context("no existe")?.id)
    };
    match cmd {
        "" => {}
        "ver" => {
            let s = nexo.snapshot();
            for (i, d) in s.devices.iter().enumerate() {
                println!(
                    "{}. {} {:?} emparejado={} propio={} en línea={}{}",
                    i + 1, d.name, d.platform, d.trusted, d.family, d.online,
                    d.via.map(|v| format!(" por {v:?}")).unwrap_or_default()
                );
            }
            for t in s.transfers {
                println!("{} {:?} {}/{} a {} KB/s {}", t.title, t.state, t.done, t.size, t.rate / 1000, t.error.unwrap_or_default());
            }
            if s.me.lan_hidden {
                println!("una VPN de este equipo no deja pasar la red local");
            }
            for c in s.clips {
                println!("copiado: {}", if c.image.is_some() { "[imagen]" } else { &c.text });
            }
        }
        "visible" => nexo.set_visibility(Visibility::Everyone),
        "privado" => nexo.set_visibility(Visibility::Trusted),
        "si" | "no" => {
            for p in nexo.snapshot().prompts {
                nexo.answer(p.id, cmd == "si", a != "otro");
            }
        }
        "emparejar" => {
            // En otra tarea: la confirmación llega por esta misma consola.
            let (nexo, target) = (nexo.clone(), a.to_owned());
            let id = target.parse::<std::net::SocketAddr>().is_err().then(|| device(&target)).transpose()?;
            tokio::spawn(async move {
                let res = match id {
                    Some(id) => nexo.pair(id).await,
                    None => nexo.pair_with_address(target.parse().unwrap()).await.map(drop),
                };
                println!("{}", res.map_or_else(|e| format!("error: {e}"), |_| "emparejados".into()));
            });
        }
        "enviar" => drop(nexo.send(device(a)?, vec![b.into()])),
        "abrir" => nexo.open_url(device(a)?, b).await?,
        "olvidar" => nexo.forget(device(a)?).await?,
        "desvincular" => nexo.forget(nexo.id()).await?,
        "cascos" => {
            let h = nexo.snapshot().headsets.into_iter().next().context("no hay cascos emparejados")?;
            nexo.take_headset(&h.address).await?;
        }
        "salir" => return Ok(false),
        _ => println!("{HELP}"),
    }
    Ok(true)
}
