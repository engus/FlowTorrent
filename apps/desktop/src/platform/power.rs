use crate::{
    app::AppSnapshot,
    domain::{DesiredState, TorrentSnapshot, TransferState},
    ui::i18n::Locale,
};
use tokio::sync::watch;

#[cfg_attr(target_os = "macos", path = "power/macos.rs")]
#[cfg_attr(target_os = "windows", path = "power/windows.rs")]
mod native;

fn downloading(rows: &[TorrentSnapshot]) -> bool {
    rows.iter().any(|row| {
        row.desired_state == DesiredState::Active
            && row.state == TransferState::Downloading
            && row.checked_downloaded_bytes < row.selected_bytes
    })
}

fn required(snapshot: &AppSnapshot) -> bool {
    snapshot.settings.ui.prevent_sleep && downloading(&snapshot.torrents)
}

/// Observe the durable preferences and all transfers independently of UI visibility.
pub async fn monitor(snapshots: watch::Receiver<AppSnapshot>) {
    let system = Locale::from_system_tag(&sys_locale::get_locale().unwrap_or_default());
    monitor_with(snapshots, |language| {
        let locale = Locale::from_preference(language, system);
        let label = locale.text("Скачивание", "Download");
        native::Request::acquire(&format!("FlowTorrent: {label}"))
    })
    .await
}

async fn monitor_with<G>(
    mut snapshots: watch::Receiver<AppSnapshot>,
    acquire: impl Fn(crate::settings::LanguagePreference) -> anyhow::Result<G>,
) {
    loop {
        let language = match snapshots.wait_for(required).await {
            Ok(snapshot) => snapshot.settings.ui.language,
            Err(_) => return,
        };
        match acquire(language) {
            Ok(_guard) => {
                if snapshots.wait_for(|s| !required(s)).await.is_err() {
                    return;
                }
            }
            Err(error) => {
                tracing::warn!(%error, "Failed to prevent idle sleep");
                tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TorrentId;

    fn row(state: TransferState) -> TorrentSnapshot {
        TorrentSnapshot {
            priority: Default::default(),
            id: TorrentId([4; 20]),
            name: "example".into(),
            selected_bytes: 100,
            checked_downloaded_bytes: 20,
            checking: None,
            download_bps: 0,
            upload_bps: 0,
            session_uploaded_bytes: 0,
            state,
            error: None,
            destination: Default::default(),
            desired_state: DesiredState::Active,
        }
    }

    #[test]
    fn only_active_unfinished_downloads_prevent_sleep_even_between_rate_samples() {
        use TransferState::*;
        let mut rows = vec![];
        for state in [
            Checking,
            Connecting,
            WaitingForSources,
            NoFilesSelected,
            Paused,
            Seeding,
            Completed,
            Error,
        ] {
            rows.push(row(state));
        }
        assert!(!downloading(&rows));
        rows.push(row(Downloading));
        assert!(downloading(&rows));
        let mut last = rows.pop().unwrap();
        last.desired_state = DesiredState::Paused;
        assert!(!downloading(std::slice::from_ref(&last)));
        last.desired_state = DesiredState::Active;
        last.checked_downloaded_bytes = last.selected_bytes;
        assert!(!downloading(&[last]));
    }

    #[test]
    fn hidden_downloads_share_one_request_and_release_on_opt_out_completion_or_exit() {
        use TransferState::*;
        use std::{
            cell::Cell,
            pin::pin,
            task::{Context, Waker},
        };
        let snapshot = AppSnapshot {
            torrents: vec![row(Downloading), row(Downloading)],
            settings: crate::settings::Settings::defaults(Default::default()),
            visible: false,
            details: None,
            settings_recovery: None,
            blocked_state_path: None,
            preview: None,
            resolving_magnet: false,
            error: None,
        };
        let (tx, rx) = watch::channel(snapshot);
        let acquired = Cell::new(0);
        let released = Cell::new(0);
        struct Guard<'a>(&'a Cell<i32>);
        impl Drop for Guard<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let mut task = pin!(monitor_with(rx, |_| {
            acquired.set(acquired.get() + 1);
            Ok(Guard(&released))
        }));
        let mut cx = Context::from_waker(Waker::noop());
        let mut check = |starts, stops| {
            assert!(task.as_mut().poll(&mut cx).is_pending());
            assert_eq!((acquired.get(), released.get()), (starts, stops));
        };
        check(1, 0);
        tx.send_modify(|s| s.torrents[0].state = Paused);
        check(1, 0);
        tx.send_modify(|s| s.settings.ui.prevent_sleep = false);
        check(1, 1);
        tx.send_modify(|s| s.settings.ui.prevent_sleep = true);
        check(2, 1);
        tx.send_modify(|s| s.torrents[1].state = Seeding);
        check(2, 2);
        tx.send_modify(|s| s.torrents[0].state = Downloading);
        check(3, 2);
        drop(tx);
        assert!(task.as_mut().poll(&mut cx).is_ready());
        assert_eq!(released.get(), 3);
    }
}
