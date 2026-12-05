// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{unavailable, Error, Pointer, Result, SOURCE_UNIT};
use alloc::string::String;
use alloc::vec::Vec;
use kicad_map_helpers::wx_string::WxString;

pub const ENVVARS_CHANGED: i32 = 1;
pub const TEXTVARS_CHANGED: i32 = 2;
pub const HOTKEYS_CHANGED: i32 = 4;
/// Fixed-underlying enum class MOUSE_DRAG_ACTION: every int is defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseDragAction(pub i32);
impl MouseDragAction {
    pub const DRAG_ANY: Self = Self(-2);
    pub const DRAG_SELECTED: Self = Self(-1);
    pub const SELECT: Self = Self(0);
    pub const ZOOM: Self = Self(1);
    pub const PAN: Self = Self(2);
    pub const NONE: Self = Self(3);
}
pub struct HolderState<S> {
    pub manager: Pointer,
    pub dispatcher: Pointer,
    pub selection: S,
    pub tool_stack: Vec<String>,
    pub immediate_actions: bool,
    pub drag_action: MouseDragAction,
    pub move_warps_cursor: bool,
}
pub struct ToolsHolder<S> {
    state: HolderState<S>,
}
impl<S> ToolsHolder<S> {
    pub fn new() -> Result<Self> {
        // UNPORTED(common.tool.application.ui.p008): TOOLS_HOLDER::TOOLS_HOLDER
        unavailable("TOOLS_HOLDER::TOOLS_HOLDER", SOURCE_UNIT)
    }
    pub fn from_state_fixture(state: HolderState<S>) -> Self {
        Self { state }
    }
    pub fn get_tool_manager(&self) -> Pointer {
        self.state.manager
    }
    pub fn get_tool_dispatcher(&self) -> Pointer {
        self.state.dispatcher
    }
    pub fn get_current_selection(&mut self) -> &mut S {
        &mut self.state.selection
    }
    pub fn tool_stack_is_empty(&self) -> bool {
        self.state.tool_stack.is_empty()
    }
    pub fn get_do_immediate_actions(&self) -> bool {
        self.state.immediate_actions
    }
    pub fn get_drag_action(&self) -> MouseDragAction {
        self.state.drag_action
    }
    pub fn get_move_warps_cursor(&self) -> bool {
        self.state.move_warps_cursor
    }
    // These are genuinely empty *default virtual bodies*, not missing host effects.
    pub fn register_ui_update_handler<C>(&mut self, _id: i32, _conditions: &C) {}
    pub fn unregister_ui_update_handler(&mut self, _id: i32) {}
    pub fn display_tool_msg(&mut self, _message: &WxString) {}
    pub fn select_toolbar_action(&mut self, _action: Pointer) {}
    pub fn refresh_canvas(&mut self) {}
    pub fn config_base_name(&mut self) -> WxString {
        WxString::new()
    }
    /// The inline destructor's body is empty. Automatic member destruction follows it:
    /// vector<string> before SELECTION (the flags/pointers are trivial).
    pub fn destroy(self, destroy_selection: impl FnOnce(S) -> Result<()>) -> Result<()> {
        drop(self.state.tool_stack);
        match destroy_selection(self.state.selection) {
            Err(Error::Unported { upstream, unit }) => Err(Error::Unported { upstream, unit }),
            Err(_) => Err(Error::Terminate),
            Ok(()) => Ok(()),
        }
    }
}

/// The complete event copy is delegated, not reconstructed from a command name. Its
/// constructor is a separate, unported source dependency. Implementations preserve all
/// members (including ki::any, commit and synchronous-state pointers).
pub trait EventValue: Sized {
    fn copy_event(&self) -> Result<Self>;
    /// TOOL_EVENT's implicit destructor: noexcept, including its members.
    fn destroy_event(self);
}
pub trait HolderHost<E: EventValue> {
    fn push_tool(&mut self, _event: &E) -> Result<()> {
        // UNPORTED(common.tool.application.ui.p008): TOOLS_HOLDER::PushTool
        unavailable("TOOLS_HOLDER::PushTool", SOURCE_UNIT)
    }
    fn pop_tool(&mut self, _event: &E) -> Result<()> {
        // UNPORTED(common.tool.application.ui.p008): TOOLS_HOLDER::PopTool
        unavailable("TOOLS_HOLDER::PopTool", SOURCE_UNIT)
    }
}
impl<E: EventValue> HolderHost<E> for () {}
impl<S, E: EventValue> HolderHost<E> for ToolsHolder<S> {}

/// Explicit fallible destruction avoids a Rust Drop that loses PopTool's typed error.
/// The borrow keeps the holder alive, the event is an owned copy, and there is no Clone.
/// Use with_scope for guaranteed cleanup of ordinary and fallible-body continuations.
#[must_use]
pub struct ScopedToolPusher<'a, E: EventValue, H: HolderHost<E>> {
    holder: &'a mut H,
    event: E,
}
impl<'a, E: EventValue, H: HolderHost<E>> ScopedToolPusher<'a, E, H> {
    pub fn begin(holder: Option<&'a mut H>, event: &E) -> Result<Self> {
        let copied = event.copy_event()?; // member construction precedes the body
        let Some(holder) = holder else {
            copied.destroy_event();
            return Err(Error::Undefined("null SCOPED_TOOL_PUSHER holder"));
        };
        if let Err(error) = holder.push_tool(&copied) {
            if !matches!(error, Error::Terminate) {
                copied.destroy_event(); // failed constructor never calls PopTool
            }
            return Err(error);
        }
        Ok(Self {
            holder,
            event: copied,
        })
    }
    pub fn finish(self) -> Result<()> {
        let result = self.holder.pop_tool(&self.event);
        // C++ destructor is implicitly noexcept(true).
        match result {
            Ok(()) => {
                self.event.destroy_event();
                Ok(())
            }
            Err(Error::Unported { upstream, unit }) => {
                // Adapter boundary unwinding is instrumentation, not a returning
                // native PopTool or a successfully completed destructor.
                self.event.destroy_event();
                Err(Error::Unported { upstream, unit })
            }
            // The pinned noexcept call boundary terminates before member cleanup.
            Err(_) => Err(Error::Terminate),
        }
    }
    pub fn with_scope<R>(
        holder: Option<&'a mut H>,
        event: &E,
        body: impl FnOnce(&mut H) -> Result<R>,
    ) -> Result<R> {
        let pusher = Self::begin(holder, event)?;
        let result = body(pusher.holder);
        // Termination of an inner noexcept destructor stops unwinding: an outer
        // pusher must not pop or destroy its event after that point.
        if matches!(result, Err(Error::Terminate)) {
            return result;
        }
        let cleanup = pusher.finish();
        cleanup?;
        result
    }
}
