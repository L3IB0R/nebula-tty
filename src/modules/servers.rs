//! Servidores: puertos, seguridad, servicios caídos y sesiones.
//!
//! Pestaña exclusiva de la TTY —sólo se muestra si `crate::tty::active()`—
//! pensada para mirar una máquina desde un terminal de texto: qué puertos
//! están abiertos y a quién exponen, el estado del cortafuegos y del ssh,
//! qué servicios se han caído y quién está dentro de la caja.

use crate::action::Action;
use crate::app::Ctx;
use crate::data::{Level, PortInfo, ServerSnap};
use crate::ui;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::Frame;

#[derive(Default)]
pub struct Servers {
    pub scroll: u16,
    /// Menú local (tecla m): refrescar.
    pub menu: crate::menus::Menu,
    /// Sección activa (←/→).
    section: usize,
    /// Filtro de la lista de puertos (tecla f).
    filter: Filter,
    /// Texto escrito en el filtro «buscar».
    query: String,
    /// ¿Se está escribiendo el filtro?
    typing: bool,
}

/// Secciones de la pestaña, en el orden de ←/→.
const SECTIONS: &[&str] = &["puertos", "seguridad", "servicios", "sesiones"];

/// Filas del menú local.
const SRV_MENU: &[&str] = &["refrescar"];

/// Qué muestra la lista de puertos.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Filter {
    #[default]
    Escuchando,
    Todas,
    Exuestas,
    Riesgo,
    Buscar,
}

impl Filter {
    fn next(self) -> Self {
        match self {
            Filter::Escuchando => Filter::Todas,
            Filter::Todas => Filter::Exuestas,
            Filter::Exuestas => Filter::Riesgo,
            Filter::Riesgo => Filter::Buscar,
            Filter::Buscar => Filter::Escuchando,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Filter::Escuchando => "escuchando",
            Filter::Todas => "todas",
            Filter::Exuestas => "expuestas",
            Filter::Riesgo => "riesgo",
            Filter::Buscar => "buscar",
        }
    }
}

impl Servers {
    /// Puertos que pasa el filtro activo.
    fn filtered<'a>(&self, s: &'a ServerSnap) -> Vec<&'a PortInfo> {
        let q = self.query.to_lowercase();
        s.ports
            .iter()
            .filter(|p| match self.filter {
                Filter::Escuchando => p.listening,
                Filter::Todas => true,
                Filter::Exuestas => p.exposed,
                Filter::Riesgo => p.risky,
                Filter::Buscar => {
                    q.is_empty()
                        || p.addr.to_lowercase().contains(&q)
                        || p.proc.to_lowercase().contains(&q)
                        || p.proto.to_lowercase().contains(&q)
                        || p.state.to_lowercase().contains(&q)
                }
            })
            .collect()
    }

    pub fn render(&mut self, f: &mut Frame, area: Rect, ctx: &Ctx) {
        let t = ctx.theme;
        let rows = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(6),
            Constraint::Length(1),
        ])
        .split(area);

        // ── Secciones (←/→) ──
        let mut secs: Vec<Span> = Vec::new();
        for (i, name) in SECTIONS.iter().enumerate() {
            if i > 0 {
                secs.push(Span::styled(" · ", Style::default().fg(t.border)));
            }
            let on = i == self.section;
            secs.push(Span::styled(
                format!(" {name} "),
                Style::default()
                    .fg(if on { t.accent } else { t.fg_faint })
                    .add_modifier(if on {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ));
        }
        f.render_widget(ratatui::widgets::Paragraph::new(Line::from(secs)), rows[0]);

        // ── Contenido de la sección ──
        match self.section {
            0 => self.render_ports(f, rows[1], ctx),
            1 => self.render_security(f, rows[1], ctx),
            2 => self.render_services(f, rows[1], ctx),
            _ => self.render_sessions(f, rows[1], ctx),
        }

        // ── Menú local (tecla m) ──
        self.menu
            .render(f, area, " ⛨  Servidores ", SRV_MENU, t, ctx.wp);

        // ── Pie: los atajos, siempre a la vista ──
        ui::hint_bar(
            f,
            t,
            rows[2],
            &[
                ("←/→", "sección"),
                ("f", "filtro"),
                ("/", "buscar"),
                ("r", "refrescar"),
                ("m", "menú"),
            ],
        );
    }

    /// Sección 0: puertos abiertos o en uso, con su exposición.
    fn render_ports(&self, f: &mut Frame, area: Rect, ctx: &Ctx) {
        let t = ctx.theme;
        let s = ctx.servers;
        let ports = self.filtered(s);
        let title = if self.typing {
            format!(" ⛨  Puertos · {}▏ ", self.query)
        } else if matches!(self.filter, Filter::Buscar) && !self.query.is_empty() {
            format!(
                " ⛨  «{}» · {} puertos ",
                ui::truncate(&self.query, 18),
                ports.len()
            )
        } else {
            format!(" ⛨  {} · {} puertos ", self.filter.label(), ports.len())
        };
        let block = ui::panel_on(t, ctx.wp, area, title, 0.8);
        let inner = block.inner(area);
        f.render_widget(block, area);
        if inner.height < 2 {
            return;
        }

        // Leyenda, siempre a la vista.
        let legend = Line::from(vec![
            Span::styled("  ⚠ expuesto y riesgoso", Style::default().fg(t.err)),
            Span::styled("   ● expuesto a todo", Style::default().fg(t.warn)),
            Span::styled("   ○ escucha local", Style::default().fg(t.accent)),
            Span::styled("   · en uso", Style::default().fg(t.fg_faint)),
        ]);
        let mut lines = vec![legend];

        let start = (self.scroll as usize).min(ports.len().saturating_sub(1));
        for p in ports.iter().skip(start) {
            let (mark, col) = if p.exposed && p.risky {
                ("⚠", t.err)
            } else if p.exposed {
                ("●", t.warn)
            } else if p.listening {
                ("○", t.accent)
            } else {
                ("·", t.fg_faint)
            };
            let rest = (inner.width as usize).saturating_sub(52);
            lines.push(Line::from(vec![
                Span::styled(format!(" {mark} "), Style::default().fg(col)),
                Span::styled(
                    format!("{:<5}", ui::truncate(&p.proto, 5)),
                    Style::default().fg(col),
                ),
                Span::styled(
                    format!("{:<9}", ui::truncate(&p.state, 9)),
                    Style::default().fg(t.fg_dim),
                ),
                Span::styled(
                    format!("{:<26}", ui::truncate(&p.addr, 26)),
                    Style::default().fg(t.fg),
                ),
                Span::styled(ui::truncate(&p.proc, rest), Style::default().fg(t.fg_dim)),
            ]));
        }

        let vacio = if !s.ports_ok {
            "ss no disponible"
        } else if matches!(self.filter, Filter::Buscar) && !self.query.is_empty() {
            "nada coincide con la búsqueda"
        } else {
            "nada con este filtro"
        };
        f.render_widget(
            ratatui::widgets::Paragraph::new(if s.ports.is_empty() {
                vec![Line::from(Span::styled(
                    if s.ports_ok {
                        "sin puertos"
                    } else {
                        "ss no disponible"
                    },
                    Style::default().fg(t.fg_faint),
                ))]
            } else if lines.len() <= 1 {
                vec![Line::from(Span::styled(
                    vacio,
                    Style::default().fg(t.fg_faint),
                ))]
            } else {
                lines
            }),
            inner,
        );
    }

    /// Sección 1: comprobaciones de seguridad, con su gravedad.
    fn render_security(&self, f: &mut Frame, area: Rect, ctx: &Ctx) {
        let t = ctx.theme;
        let s = ctx.servers;
        let title = format!(" ⛨  Seguridad · {} ", s.checks.len());
        let block = ui::panel_on(t, ctx.wp, area, title, 0.8);
        let inner = block.inner(area);
        f.render_widget(block, area);
        if inner.height < 1 {
            return;
        }
        let start = (self.scroll as usize).min(s.checks.len().saturating_sub(1));
        let lines: Vec<Line> = s
            .checks
            .iter()
            .skip(start)
            .take(inner.height as usize)
            .map(|c| {
                let (mark, col) = match c.level {
                    Level::Ok => ("✓", t.ok),
                    Level::Warn => ("!", t.warn),
                    Level::Bad => ("✗", t.err),
                    Level::Unknown => ("?", t.fg_faint),
                };
                Line::from(vec![
                    Span::styled(format!(" {mark} "), Style::default().fg(col)),
                    Span::styled(
                        format!("{:<20}", ui::truncate(&c.label, 20)),
                        Style::default().fg(t.accent),
                    ),
                    Span::styled(
                        ui::truncate(&c.value, (inner.width as usize).saturating_sub(24)),
                        Style::default().fg(t.fg),
                    ),
                ])
            })
            .collect();
        f.render_widget(
            ratatui::widgets::Paragraph::new(if lines.is_empty() {
                vec![Line::from(Span::styled(
                    "sin comprobaciones",
                    Style::default().fg(t.fg_faint),
                ))]
            } else {
                lines
            }),
            inner,
        );
    }

    /// Sección 2: estado general y servicios caídos.
    fn render_services(&self, f: &mut Frame, area: Rect, ctx: &Ctx) {
        let t = ctx.theme;
        let s = ctx.servers;
        let title = if s.failed.is_empty() {
            " ⛨  Servicios · en orden ".into()
        } else {
            format!(" ⛨  Servicios · {} caídos ", s.failed.len())
        };
        let block = ui::panel_on(t, ctx.wp, area, title, 0.8);
        let inner = block.inner(area);
        f.render_widget(block, area);
        if inner.height < 1 {
            return;
        }
        let mut lines = Vec::new();
        if s.sys_state.is_empty() {
            lines.push(Line::from(Span::styled(
                "  systemctl no disponible",
                Style::default().fg(t.fg_faint),
            )));
        } else {
            let col = match s.sys_state.as_str() {
                "running" => t.ok,
                "degraded" | "maintenance" => t.warn,
                _ => t.err,
            };
            lines.push(Line::from(vec![
                Span::styled("  sistema  ", Style::default().fg(t.fg_dim)),
                Span::styled(
                    s.sys_state.clone(),
                    Style::default().fg(col).add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::default());
        }
        for (unit, estado) in &s.failed {
            lines.push(Line::from(vec![
                Span::styled("  ✗ ", Style::default().fg(t.err)),
                Span::styled(
                    format!("{:<34}", ui::truncate(unit, 34)),
                    Style::default().fg(t.fg),
                ),
                Span::styled(
                    ui::truncate(estado, (inner.width as usize).saturating_sub(38)),
                    Style::default().fg(t.fg_dim),
                ),
            ]));
        }
        if s.sys_state == "running" && s.failed.is_empty() {
            lines.push(Line::from(Span::styled(
                "  todos los servicios en orden ✓",
                Style::default().fg(t.ok),
            )));
        }
        let start = (self.scroll as usize).min(lines.len().saturating_sub(1));
        let shown: Vec<Line> = lines
            .into_iter()
            .skip(start)
            .take(inner.height as usize)
            .collect();
        f.render_widget(ratatui::widgets::Paragraph::new(shown), inner);
    }

    /// Sección 3: quién está dentro (who · loginctl · last).
    fn render_sessions(&self, f: &mut Frame, area: Rect, ctx: &Ctx) {
        let t = ctx.theme;
        let s = ctx.servers;
        let n: usize = s.sessions.iter().map(|(_, l)| l.len()).sum();
        let title = format!(" ⛨  Sesiones · {n} ");
        let block = ui::panel_on(t, ctx.wp, area, title, 0.8);
        let inner = block.inner(area);
        f.render_widget(block, area);
        if inner.height < 1 {
            return;
        }
        let mut lines: Vec<Line> = Vec::new();
        for (grupo, filas) in &s.sessions {
            lines.push(Line::from(Span::styled(
                format!("── {grupo} "),
                Style::default().fg(t.accent2).add_modifier(Modifier::BOLD),
            )));
            for fila in filas {
                lines.push(Line::from(Span::styled(
                    format!("  {fila}"),
                    Style::default().fg(t.fg),
                )));
            }
        }
        if lines.is_empty() {
            lines.push(Line::from(Span::styled(
                "sin sesiones registradas",
                Style::default().fg(t.fg_faint),
            )));
        }
        let start = (self.scroll as usize).min(lines.len().saturating_sub(1));
        let shown: Vec<Line> = lines
            .into_iter()
            .skip(start)
            .take(inner.height as usize)
            .collect();
        f.render_widget(ratatui::widgets::Paragraph::new(shown), inner);
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Option<Action> {
        // ── Escribiendo el filtro ──
        if self.typing {
            return match key.code {
                KeyCode::Esc => {
                    self.typing = false;
                    self.filter = Filter::Escuchando;
                    self.query.clear();
                    self.scroll = 0;
                    Some(Action::Keep)
                }
                KeyCode::Enter => {
                    self.typing = false;
                    self.scroll = 0;
                    Some(Action::Keep)
                }
                KeyCode::Backspace => {
                    self.query.pop();
                    self.scroll = 0;
                    Some(Action::Keep)
                }
                KeyCode::Char(c) if !c.is_control() => {
                    self.query.push(c);
                    self.scroll = 0;
                    Some(Action::Keep)
                }
                _ => Some(Action::Keep),
            };
        }

        // ── Menú local (m) ──
        if self.menu.open || matches!(key.code, KeyCode::Char('m')) {
            match self.menu.on_key(key, SRV_MENU.len()) {
                crate::menus::Nav::Pass => {}
                crate::menus::Nav::Handled => return Some(Action::Keep),
                crate::menus::Nav::Run(_) => return Some(Action::Refresh),
            }
        }

        match key.code {
            // ── Secciones ──
            KeyCode::Left => {
                self.section = (self.section + SECTIONS.len() - 1) % SECTIONS.len();
                self.scroll = 0;
                Some(Action::Keep)
            }
            KeyCode::Right => {
                self.section = (self.section + 1) % SECTIONS.len();
                self.scroll = 0;
                Some(Action::Keep)
            }
            KeyCode::Up => {
                self.scroll = self.scroll.saturating_sub(1);
                Some(Action::Keep)
            }
            KeyCode::Down => {
                self.scroll = self.scroll.saturating_add(1);
                Some(Action::Keep)
            }
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_sub(8);
                Some(Action::Keep)
            }
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(8);
                Some(Action::Keep)
            }
            // ── Filtro de puertos ──
            KeyCode::Char('f') if self.section == 0 => {
                self.filter = self.filter.next();
                self.scroll = 0;
                if self.filter == Filter::Buscar {
                    self.typing = true;
                    self.query.clear();
                } else {
                    self.query.clear();
                }
                Some(Action::Keep)
            }
            KeyCode::Char('/') if self.section == 0 => {
                self.filter = Filter::Buscar;
                self.typing = true;
                self.query.clear();
                self.scroll = 0;
                Some(Action::Keep)
            }
            KeyCode::Char('r') => Some(Action::Refresh),
            _ => None,
        }
    }
}
