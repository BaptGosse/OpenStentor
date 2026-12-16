//! The icon of the notification area on Linux, through the StatusNotifierItem protocol.

use ksni::blocking::TrayMethods;

use crate::background::{APP_ID, TrayActions};

struct Icon {
    actions: TrayActions,
}

impl ksni::Tray for Icon {
    fn id(&self) -> String {
        APP_ID.into()
    }

    fn icon_name(&self) -> String {
        APP_ID.into()
    }

    fn title(&self) -> String {
        "OpenStentor".into()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        (self.actions.show)();
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;
        vec![
            StandardItem {
                label: "Show OpenStentor".into(),
                icon_name: "window-new".into(),
                activate: Box::new(|t: &mut Self| (t.actions.show)()),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|t: &mut Self| (t.actions.quit)()),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub struct Handle(ksni::blocking::Handle<Icon>);

impl Handle {
    pub fn stop(self) {
        drop(self.0.shutdown());
    }
}

pub fn spawn(actions: TrayActions) -> Result<Handle, String> {
    Icon { actions }.spawn().map(Handle).map_err(|e| e.to_string())
}
