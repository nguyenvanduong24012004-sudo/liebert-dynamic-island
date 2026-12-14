use std::io::Write;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::platform::FullscreenState;
use crate::state::{ListenerStatus, NotificationItem};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DaemonSnapshot {
    pub config: Config,
    pub paused: bool,
    pub listener_status: ListenerStatus,
    pub active_notification: Option<NotificationItem>,
    pub fullscreen: FullscreenState,
    pub open_settings: bool,
    pub test_notification: bool,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DaemonToUi {
    Snapshot(Box<DaemonSnapshot>),
    Notification(NotificationItem),
    Removed(String),
    Status(ListenerStatus),
    Fullscreen(FullscreenState),
    ConfigUpdated(Config),
    SetPaused(bool),
    OpenSettings,
    TestNotification,
    Shutdown,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UiToDaemon {
    ConfigSaved(Config),
    DismissNotification,
    TogglePause,
    TestNotification,
    UiClosing,
    ExitDaemon,
}

pub fn write_msg<T: Serialize>(writer: &mut impl Write, msg: &T) -> std::io::Result<()> {
    let encoded = serde_json::to_string(msg).map_err(std::io::Error::other)?;
    writer.write_all(encoded.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()
}

pub fn read_msg<T: DeserializeOwned>(line: &str) -> serde_json::Result<T> {
    serde_json::from_str(line.trim_end_matches(['\r', '\n']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_and_commands_round_trip() {
        let snap = DaemonSnapshot {
            config: Config::default(),
            paused: false,
            listener_status: ListenerStatus::Listening,
            active_notification: Some(NotificationItem {
                id: "n-1".to_owned(),
                app_name: "Test".to_owned(),
                title: "Hello".to_owned(),
                body: "World".to_owned(),
                icon_rgba: None,
                timestamp: 42,
            }),
            fullscreen: FullscreenState::default(),
            open_settings: true,
            test_notification: false,
        };
        let msg = DaemonToUi::Snapshot(Box::new(snap));
        let mut buf = Vec::new();
        write_msg(&mut buf, &msg).expect("serialize snapshot");
        let line = String::from_utf8(buf).expect("utf8");
        let decoded: DaemonToUi = read_msg(&line).expect("deserialize snapshot");
        assert_eq!(decoded, msg);

        let cmd = UiToDaemon::TogglePause;
        let mut cmd_buf = Vec::new();
        write_msg(&mut cmd_buf, &cmd).expect("serialize cmd");
        let cmd_line = String::from_utf8(cmd_buf).expect("utf8");
        let decoded_cmd: UiToDaemon = read_msg(&cmd_line).expect("deserialize cmd");
        assert_eq!(decoded_cmd, cmd);
    }
}
