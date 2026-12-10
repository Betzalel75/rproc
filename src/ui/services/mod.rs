use std::rc::Rc;

use slint::{ModelRc, SharedString, VecModel};

use crate::i18n::{m, text};
use crate::monitor::services::{self, ServiceInfo, ServiceScope};
use crate::theme;
use crate::{MainWindow, ServiceRow};

pub mod properties;

pub struct State {
    pub entries: Vec<ServiceInfo>,
    pub filter: String,
    message: Option<(String, String, Result<(), String>)>,
    pub show_only_running: bool,
    rows_model: Rc<VecModel<ServiceRow>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            entries: services::list(),
            filter: String::new(),
            message: None,
            show_only_running: false,
            rows_model: Rc::new(VecModel::default()),
        }
    }
}

impl State {
    pub fn refresh(&mut self) {
        self.entries = services::list();
    }

    /// Run a systemctl action against the unit at `index`, record the outcome,
    /// and reload the list on success.
    pub fn action(&mut self, index: usize, action: &str) {
        let Some(svc) = self.entries.get(index).cloned() else {
            return;
        };
        let result = services::control(&svc.name, action, &svc.scope);
        let ok = result.is_ok();
        self.message = Some((action.to_owned(), svc.name, result));
        if ok {
            self.refresh();
        }
    }
}

fn ss(s: &str) -> SharedString {
    s.into()
}

pub fn scope_str(s: &ServiceScope) -> &'static str {
    let msg = m();
    match s {
        ServiceScope::System => msg.svc_scope_system,
        ServiceScope::User => msg.svc_scope_user,
    }
}

fn active_color(s: &str) -> slint::Color {
    match s {
        "active" => theme::ok(),
        "activating" | "reloading" => theme::warn(),
        "failed" => theme::err(),
        _ => theme::text_dim(),
    }
}

pub fn apply(window: &MainWindow, state: &State) {
    let filter = state.filter.to_lowercase();
    let mut rows: Vec<ServiceRow> = Vec::new();
    for (i, s) in state.entries.iter().enumerate() {
        if state.show_only_running && s.active != "active" {
            continue;
        }
        if !filter.is_empty()
            && !s.name.to_lowercase().contains(&filter)
            && !s.description.to_lowercase().contains(&filter)
        {
            continue;
        }
        rows.push(ServiceRow {
            index: i as i32,
            name: ss(&s.name),
            scope: ss(scope_str(&s.scope)),
            active: ss(&s.active),
            active_color: active_color(&s.active),
            sub: ss(&s.sub),
            description: ss(&s.description),
        });
    }
    let shown = rows.len();
    crate::ui::model::sync(&state.rows_model, rows);
    window.set_svc_rows(ModelRc::from(state.rows_model.clone()));
    window.set_svc_count_label(ss(&m().svc_units_shown.replace("{n}", &shown.to_string())));
    window.set_svc_running_only(state.show_only_running);
    match &state.message {
        Some((action, name, result)) => {
            let label = match action.as_str() {
                "start" => text("start", "Démarrage de"),
                "stop" => text("stop", "Arrêt de"),
                "restart" => text("restart", "Redémarrage de"),
                _ => action,
            };
            let message = match result {
                Ok(()) => format!("{label} {name} {}", text("ok", "réussi")),
                Err(e) => format!("{label} {name}{} {e}", text(":", "\u{a0}:")),
            };
            window.set_svc_message(ss(&message));
            window.set_svc_message_ok(result.is_ok());
        }
        None => window.set_svc_message(ss("")),
    }
}
