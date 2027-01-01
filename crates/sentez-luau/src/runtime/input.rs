use super::*;

impl LuauRuntime {
    /// Update the active controller before delivering its first button event.
    pub fn gamepad_connection(&self, connected: bool) {
        let result = self.entered_result(|| {
            crate::gameplay::user_input_service::gamepad_connection(&self.lua, connected)
        });
        if let Err(error) = result {
            self.shared.report_bridge(Bridge::Input, sentez_types::names::GamepadEnabled, &error);
        }
    }

    /// On-screen prompts after projection, occlusion and exclusivity.
    pub fn visible_prompts(&self) -> Vec<crate::PromptView> {
        crate::gameplay::user_input_service::proximity_prompt::views(&self.lua)
    }

    /// Refresh a stationary pointer without emitting a synthetic Mouse.Move.
    pub fn detector_cursor(
        &self,
        point: Option<sentez_types::Vector2>,
        recast: bool,
    ) -> mlua::Result<Option<String>> {
        self.entered_result(|| {
            crate::gameplay::user_input_service::refresh_detector(
                &self.lua,
                &self.shared.dm,
                point,
                recast,
            )
        })
    }

    pub fn prompt_pointer(&self, id: InstanceId, pressed: bool) -> mlua::Result<()> {
        self.entered_result(|| {
            crate::gameplay::user_input_service::proximity_prompt::pointer(&self.lua, id, pressed)
        })
    }

    pub fn mode(&self) -> RunMode {
        self.shared.mode.get()
    }

    /// Mark a session as hosted by Studio, independently of simulation mode.
    pub fn set_studio(&self, studio: bool) {
        self.shared.studio.set(studio);
    }
    pub fn set_mode(&self, mode: RunMode) {
        self.shared.mode.set(mode);
    }

    pub fn input(
        &self,
        kind: &str,
        name: &str,
        phase: &str,
        x: f32,
        y: f32,
        z: f32,
    ) -> mlua::Result<()> {
        let result = self.entered_result(|| {
            self.lua
                .named_registry_value::<Table>("gameplay")?
                .get::<Function>("input")?
                .call((kind, name, phase, x, y, z))
        });
        if let Err(e) = &result {
            self.shared
                .report_bridge(Bridge::Input, &[kind, name, phase].join(" "), e);
        }
        result
    }

    /// Notify input listeners without dispatching gameplay actions for a GUI press or release.
    pub fn button_press(&self, kind: &str, key: &str, phase: &str, point: sentez_types::Vector2) {
        use crate::gameplay::user_input_service::{input_item, notify_input};
        let result = self.entered_result(|| {
            let pos = sentez_types::Vector3::new(point.x, point.y, 0.);
            let (item, _) = input_item(&self.lua, kind, key, phase, pos)?;
            notify_input(&self.lua, item, phase, true)
        });
        if let Err(e) = result {
            self.shared.report_bridge(Bridge::Input, kind, &e);
        }
    }

    pub fn text_box_focus(&self, id: InstanceId, focused: bool, enter: bool) {
        use sentez_types::names;
        let event = if focused {
            names::Focused
        } else {
            names::FocusLost
        };
        let result = self.entered_result(|| {
            let value = if focused {
                crate::instance::instance_to_lua(&self.lua, &self.shared, id)?
            } else {
                Value::Nil
            };
            self.lua
                .set_named_registry_value(names::TextBoxFocused, value)?;
            let args = if focused {
                MultiValue::new()
            } else {
                [Value::Boolean(enter), Value::Nil].into_iter().collect()
            };
            signals::fire(&self.lua, &self.shared, id, event, args);
            Ok(())
        });
        if let Err(e) = result {
            self.shared.report_bridge(Bridge::Input, event, &e);
        }
    }

    pub fn button_click(
        &self,
        id: InstanceId,
        kind: &str,
        key: &str,
        state: &str,
        point: sentez_types::Vector2,
    ) {
        use sentez_types::{names, Vector3};
        let result = self.entered_result(|| {
            let (item, _) = crate::gameplay::user_input_service::input_item(
                &self.lua,
                kind,
                key,
                state,
                Vector3::new(point.x, point.y, Default::default()),
            )?;
            signals::fire(
                &self.lua,
                &self.shared,
                id,
                names::MouseButton1Click,
                MultiValue::new(),
            );
            let args = [Value::Table(item), Value::Integer(1)]
                .into_iter()
                .collect();
            signals::fire(&self.lua, &self.shared, id, names::Activated, args);
            Ok(())
        });
        if let Err(e) = result {
            self.shared
                .report_bridge(Bridge::Input, names::Activated, &e);
        }
    }

    pub fn cursor(&self) -> mlua::Result<(bool, String)> {
        let result = self.entered_result(|| {
            self.lua
                .named_registry_value::<Table>("gameplay")?
                .get::<Function>("cursor")?
                .call(())
        });
        if let Err(e) = &result {
            self.shared.report_bridge(Bridge::Cursor, "", e);
        }
        result
    }

    pub fn viewport(&self, w: f32, h: f32, dx: f32, dy: f32, wheel: f32) -> mlua::Result<()> {
        let result = self.entered_result(|| {
            self.lua
                .named_registry_value::<Table>("gameplay")?
                .get::<Function>("view")?
                .call((w, h, dx, dy, wheel))
        });
        if let Err(e) = &result {
            let size = [w, h, dx, dy, wheel].map(|v| v.to_string()).join(" ");
            self.shared.report_bridge(Bridge::Viewport, &size, e);
        }
        result
    }

    /// Why the VM was cut short since the last call, if it was. The host discards a cut VM.
    pub fn take_abort(&self) -> Option<Abort> {
        self.shared.meter.take_abort()
    }
}
