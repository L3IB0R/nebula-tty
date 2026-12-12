# Changelog

Todo lo notable de Nébula, formato basado en [Keep a Changelog](https://keepachangelog.com/es/1.1.0/),
y el proyecto sigue [SemVer](https://semver.org/lang/es/).

## [Sin publicar]

### Añadido
- **Accesibilidad** (`[accessibility]` en `config.toml` y *Ajustes →
  Accesibilidad*): **texto grande** (menos cromo y sin barra lateral),
  **alto contraste**, **menos movimiento** (sin cortina ni transiciones),
  **sólo ASCII** y **sin color** (paleta monocroma). En la consola del
  kernel los glifos se filtran solos: caja y bloques sí, emoji no.
- **antiX Core como objetivo de primera clase**: detección de distro,
  init y gestor de red (`src/platform.rs`); **Servicios** funciona con
  sysvinit (`service --status-all` + `/etc/init.d`) igual que con systemd;
  **Red** cae a `ip` cuando no hay NetworkManager; el arranque saluda con
  la plataforma real.
- **Instaladores por distro**: `install-antix.sh`, `install-ubuntu.sh` e
  `install-arch.sh` (binario del release según arquitectura, fuente de
  consola opcional, teclado español) y `scripts/diagnostico.sh` para
  recoger el estado de la máquina destino.
- **Pestaña Servidores** (exclusiva de la TTY, sólo se ve sin entorno
  gráfico): cuatro secciones con `←`/`→` — **puertos** (`ss` con filtros
  `f` escuchando · todas · expuestas · riesgo y `/` buscar, marcando lo
  expuesto a todas las interfaces y lo que no debería verse desde fuera),
  **seguridad** (cortafuegos, fail2ban, `PermitRootLogin` y
  `PasswordAuthentication`, cuentas uid 0, intentos fallidos en
  `auth.log` y avisos de seguridad de apt), **servicios**
  (`systemctl --failed` con el estado general) y **sesiones**
  (`who` · `loginctl` · `last`). Prueba: `scripts/fase8.py`.

### Quitado
- **Vídeo fuera de Entretenimiento**: con la TUI sin ventana y sin
  decodificación no reproduces vídeo, así que se va la búsqueda de
  `yt-dlp` y todo su motor (fase de resultados, teclas y mensajes). El
  resto del menú queda igual: anime, música local, imágenes, radio,
  descargas de música por URL, emisoras y terminales.
- **Métricas animadas fuera**: las sparklines de red y de memoria y los
  gauges de CPU/memoria se leen ya en **texto plano**. Siguen las barras
  estáticas de texto (núcleos, swap y micro-barras de procesos).

### Cambiado
- **Anime**: «buscar anime» ya no busca dentro de la TUI — abre `ani-cli`
  en la consola embebida y le deja el flujo entero: él pide la búsqueda,
  él lista los animes y los capítulos y **sólo reproduce el que tú elijas**
  (adiós a que arrancara un capítulo sin escogerlo). Fuera la ficha de
  AniList, la fase de episodio y las teclas `e`/`D`.

## [0.1.0] - 2026-11-14

**Nébula TTY** — arranca como bifurcación de Nébula v0.7.0: mismo panel,
sin interfaz gráfica, para la consola de texto, un SSH o un servidor sin X.

### Cambiado
- **Identidad**: paquete y binario `nebula-tty`, configuración propia en
  `~/.config/nebula-tty/` (no toca la de Nébula).
- **Detección de entorno** (`src/tty.rs`): sin `DISPLAY`/`WAYLAND_DISPLAY`
  —o `NEBULA_TTY=1`— el programa se comporta como TTY; `NEBULA_TTY=0` lo apaga.
- **Ratón**: sin `EnableMouseCapture` en TTY; todo se maneja por teclado.
- **Fondo**: en TTY se salta la imagen (fondo sólido), sin decodificar.
- **Vídeo**: mpv con `--vo=tct` dentro de la consola embebida en vez de ventana.
- **Anime**: ani-cli con `ANI_CLI_PLAYER_FLAGS='--vo=tct' --no-detach`:
  el capítulo se ve en el panel y su menú llega al cerrarlo.
- **Imágenes**: timg corre en la consola embebida cuando no hay emulador externo.

## [0.7.0] - 2026-11-14

Versión "terminales embebidas": Nébula crece como centro de mando y limpia su salida.

### Añadido
- **Señales del sistema** (`src/signals.rs`): módulo dedicado para capturar y reaccionar a señales Unix.
- **Consola embebida**: `Alt+T` abre una **tercera PTY** con `Job::Shell` — una terminal real
  dentro de Nébula, sin emulador externo.
- **Radio**: reproductor de emisoras añadido al módulo de entretenimiento.
- **Siembra de cmus**: Nébula arranca y sincroniza `cmus` si está instalado.
- **`install.sh`**: instalador que crea `~/Música/Nébula` y copia el binario a `~/.local/bin`.
- **`scripts/mant.py`**: suite de mantenimiento (13 comprobaciones) para regresiones rápidas.

### Mejorado
- **Salida limpia**: Nébula restaura la terminal al salir sin dejar restos de estado.
- Documentación ampliada: README, ayuda en pantalla (`HELP`), `GITHUB.md`.

### Técnico
- `.gitignore` del proyecto; CI con GitHub Actions (`fmt` + `clippy -D warnings` + `build`).
- Suite completa verde: smoke (20) + fase 7 (38) + mantenimiento (13/13).

## [0.6.0] y anteriores

Las fases 1 a 6 (Inicio, Sistema, Proyectos, Git, Desarrollo, Red, Paquetes,
Servicios, Contenedores, Notas, Ajustes, temas y fondo de pantalla real)
quedan descritas en la historia del repositorio.

[0.7.0]: https://github.com/L3IB0R/nebula/releases/tag/v0.7.0
