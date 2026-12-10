use slint::{ModelRc, SharedString, VecModel};

use crate::i18n::{Lang, m, text};
use crate::settings::{REFRESH_PRESETS, Settings};
use crate::{MainWindow, RefreshPreset};

fn ss(s: &str) -> SharedString {
    s.into()
}

fn format_ms(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else if ms.is_multiple_of(1000) {
        format!("{} s", ms / 1000)
    } else {
        format!("{:.1} s", ms as f64 / 1000.0)
    }
}

pub fn apply(window: &MainWindow, settings: &Settings) {
    let current = settings.refresh_ms();
    let presets: Vec<RefreshPreset> = REFRESH_PRESETS
        .iter()
        .map(|(ms, label)| RefreshPreset {
            ms: *ms as i32,
            label: if *ms > 1000 {
                format!("{} {}", text("Every", "Toutes les"), format_ms(*ms)).into()
            } else {
                ss(label)
            },
            selected: current == *ms,
        })
        .collect();
    window.set_set_presets(ModelRc::new(VecModel::from(presets)));
    window.set_set_refresh_ms(current as i32);
    let msg = m();
    window.set_set_french(settings.lang() == Lang::Fr);
    window.set_set_refresh_label(ss(&msg.set_currently.replace("{}", &format_ms(current))));

    let daemon = settings.daemon_enabled();
    window.set_set_daemon_enabled(daemon);
    window.set_set_daemon_status(ss(if daemon {
        msg.set_bg_running
    } else {
        msg.set_bg_off
    }));

    let attribution = settings.attribution_enabled();
    window.set_set_attribution_enabled(attribution);
    window.set_set_attribution_status(ss(if attribution {
        text(
            "Attribution on — hover a graph",
            "Attribution activée — survolez un graphique",
        )
    } else {
        text("Attribution off", "Attribution désactivée")
    }));

    let gpu = settings.gpu_enabled();
    window.set_set_gpu_enabled(gpu);
    window.set_set_gpu_status(ss(if gpu {
        text("GPU monitoring on", "Surveillance du GPU activée")
    } else {
        text(
            "GPU monitoring off — NVML/CUDA not loaded",
            "Surveillance du GPU désactivée — NVML/CUDA non chargés",
        )
    }));

    window.set_set_version(ss(env!("CARGO_PKG_VERSION")));
    window.set_set_build(ss(if cfg!(debug_assertions) {
        msg.set_build_debug
    } else {
        msg.set_build_release
    }));
}
