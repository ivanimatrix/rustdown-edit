//! Comprobación de actualizaciones en segundo plano y su integración en la interfaz.

use super::*;
use crate::i18n::t;
use crate::update::{CheckResult, ReleaseInfo};

impl App {
    /// Lanza la consulta a GitHub Releases en un hilo para no bloquear la interfaz.
    pub(super) fn start_update_check(&mut self, ctx: &egui::Context) {
        if matches!(self.update_state, UpdateUi::Checking) {
            return;
        }
        self.update_state = UpdateUi::Checking;
        self.update_rx = None;
        let (tx, rx) =
            std::sync::mpsc::channel::<Result<CheckResult, String>>();
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let res = crate::update::check_latest(crate::APP_VERSION);
            let _ = tx.send(res);
            ctx2.request_repaint();
        });
        self.update_rx = Some(rx);
    }

    /// Procesa el resultado de la comprobación y lanza la automática una vez.
    pub(super) fn update_tick(&mut self, ctx: &egui::Context) {
        if !self.update_auto_started {
            self.update_auto_started = true;
            #[cfg(not(test))]
            self.start_update_check(ctx);
        }
        let Some(rx) = &self.update_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(CheckResult::UpToDate { latest })) => {
                self.update_rx = None;
                self.update_state = UpdateUi::UpToDate(latest);
            }
            Ok(Ok(CheckResult::UpdateAvailable { current, release })) => {
                self.update_rx = None;
                self.status = format!(
                    "{}: v{}",
                    t(self.lang, "update_available_title"),
                    release.version
                );
                self.update_state = UpdateUi::Available {
                    current,
                    release,
                };
                self.show_update_dialog = true;
            }
            Ok(Err(e)) => {
                self.update_rx = None;
                self.update_state = UpdateUi::Failed(e);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.update_rx = None;
                self.update_state = UpdateUi::Failed(t(self.lang, "update_failed").to_string());
            }
        }
    }

    /// Abre la página de la release en el navegador del sistema.
    pub(super) fn open_release_url(&mut self, release: &ReleaseInfo) {
        if let Err(e) = crate::update::open_url(&release.url) {
            self.status = format!("{}: {e}", t(self.lang, "error"));
        }
    }
}
