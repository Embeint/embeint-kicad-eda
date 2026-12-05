// SPDX-License-Identifier: GPL-3.0-or-later
use crate::parameter::{Allocation, Argument, Empty, Parameter};
use crate::{copy_slice, unavailable, Error, Pointer, Result, SOURCE_UNIT};
use alloc::vec::Vec;
use kicad_math::vector::Vector2D;

/// const char* map keys are pointer identities, NOT mangled-name string equality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeNamePointer(pub u64);
#[derive(Clone, Copy, Debug)]
pub struct TypeEntry {
    pub name: TypeNamePointer,
    pub tool: Pointer,
    /// Host identity of the derived pointer after static_cast. It may differ
    /// from the TOOL_BASE subobject pointer under multiple inheritance.
    pub cast_tool: Pointer,
    /// Whether the fixture's non-null TOOL_BASE* points into an object of the requested
    /// derived type. A bad static downcast is undefined, even without a later dereference.
    pub downcast_valid: bool,
}
/// Source-owner supplied state, also used by explicitly labelled header fixtures.
/// This is not TOOL_MANAGER(). Entries must be unique as in the C++ maps.
pub struct ManagerState {
    pub tool_order: Vec<Pointer>,
    pub registered: Vec<Pointer>,
    pub id_index: Vec<(i32, Pointer)>,
    pub type_index: Vec<TypeEntry>,
    pub active_tools: Vec<i32>,
    pub action_manager: Pointer,
    pub model: Pointer,
    pub view: Pointer,
    pub view_controls: Pointer,
    pub holder: Pointer,
    pub settings: Pointer,
    pub menu_cursor: Vector2D,
    pub menu_active: bool,
    pub warp_after_menu: bool,
}
pub struct ToolManager {
    state: ManagerState,
}
#[derive(Clone, Copy, Debug)]
pub enum Target<'a> {
    Name(&'a str),
    Action(Pointer),
}
pub trait ManagerHost {
    fn action_from_name(&mut self, _name: &str) -> Result<Pointer> {
        // UNPORTED(common.tool.application.ui.p007): TOOL_ACTION::TOOL_ACTION(string,...)
        unavailable(
            "TOOL_ACTION::TOOL_ACTION(string,...)",
            crate::EVENT_SOURCE_UNIT,
        )
    }
    fn destroy_converted_action(&mut self, _action: Pointer) -> Result<()> {
        // UNPORTED(common.tool.application.ui.p007): TOOL_ACTION::~TOOL_ACTION
        unavailable("TOOL_ACTION::~TOOL_ACTION", crate::EVENT_SOURCE_UNIT)
    }
    fn do_run_action(
        &mut self,
        _target: Target<'_>,
        _now: bool,
        _parameter: &dyn Parameter,
        _commit: Pointer,
        _from_api: bool,
    ) -> Result<bool> {
        // UNPORTED(common.tool.application.ui.p008): TOOL_MANAGER::doRunAction
        unavailable("TOOL_MANAGER::doRunAction", SOURCE_UNIT)
    }
    fn find_tool(&mut self, _id: i32) -> Result<Pointer> {
        // UNPORTED(common.tool.application.ui.p008): TOOL_MANAGER::FindTool(int)
        unavailable("TOOL_MANAGER::FindTool(int)", SOURCE_UNIT)
    }
}
impl ManagerHost for () {}
impl ToolManager {
    pub fn new() -> Result<Self> {
        // UNPORTED(common.tool.application.ui.p008): TOOL_MANAGER::TOOL_MANAGER
        unavailable("TOOL_MANAGER::TOOL_MANAGER", SOURCE_UNIT)
    }
    pub fn from_state_fixture(state: ManagerState) -> Result<Self> {
        if state
            .registered
            .iter()
            .enumerate()
            .any(|(i, x)| state.registered.iter().skip(i + 1).any(|y| x == y))
            || state
                .id_index
                .iter()
                .enumerate()
                .any(|(i, x)| state.id_index.iter().skip(i + 1).any(|y| x.0 == y.0))
            || state.type_index.iter().enumerate().any(|(i, x)| {
                state
                    .type_index
                    .iter()
                    .skip(i + 1)
                    .any(|y| x.name == y.name)
            })
        {
            return Err(Error::InvalidState("duplicate map keys"));
        }
        Ok(Self { state })
    }
    pub fn destroy(self) -> Result<()> {
        // UNPORTED(common.tool.application.ui.p008): TOOL_MANAGER::~TOOL_MANAGER
        unavailable("TOOL_MANAGER::~TOOL_MANAGER", SOURCE_UNIT)
    }
    pub fn get_action_manager(&self) -> Pointer {
        self.state.action_manager
    }
    pub fn get_view(&self) -> Pointer {
        self.state.view
    }
    pub fn get_view_controls(&self) -> Pointer {
        self.state.view_controls
    }
    pub fn get_model(&self) -> Pointer {
        self.state.model
    }
    pub fn clear_model(&mut self) {
        self.state.model = Pointer(0);
    }
    pub fn get_settings(&self) -> Pointer {
        self.state.settings
    }
    pub fn get_tool_holder(&self) -> Pointer {
        self.state.holder
    }
    pub fn get_current_tool_id(&self) -> i32 {
        self.state.active_tools.first().copied().unwrap_or(-1)
    }
    pub fn get_current_tool(&self, host: &mut impl ManagerHost) -> Result<Pointer> {
        host.find_tool(self.get_current_tool_id())
    }
    pub fn get_current_tool_state(&self) -> Pointer {
        self.state
            .id_index
            .iter()
            .find(|x| x.0 == self.get_current_tool_id())
            .map_or(Pointer(0), |x| x.1)
    }
    pub fn get_tool(&self, key: TypeNamePointer) -> Result<Pointer> {
        match self.state.type_index.iter().find(|x| x.name == key) {
            Some(x) if x.tool.0 != 0 && !x.downcast_valid => {
                Err(Error::Undefined("invalid TOOL_BASE static downcast"))
            }
            Some(x) if x.tool.0 == 0 => Ok(Pointer(0)),
            Some(x) => Ok(x.cast_tool),
            None => Ok(Pointer(0)),
        }
    }
    pub fn tools(&self) -> Result<Vec<Pointer>> {
        copy_slice(&self.state.tool_order, "TOOL_MANAGER::Tools vector copy")
    }
    pub fn is_registered(&self, tool: Pointer) -> bool {
        self.state.registered.contains(&tool)
    }
    pub fn is_context_menu_active(&self) -> bool {
        self.state.menu_active
    }
    pub fn veto_context_menu_mouse_warp(&mut self) {
        self.state.warp_after_menu = false;
    }
    pub fn get_menu_cursor_pos(&self) -> Vector2D {
        self.state.menu_cursor
    }
    /// Fixture observation only, not an extra upstream getter.
    pub fn fixture_warp_after_menu(&self) -> bool {
        self.state.warp_after_menu
    }

    pub fn run_name(&self, host: &mut impl ManagerHost, name: &str) -> Result<bool> {
        host.do_run_action(Target::Name(name), true, &Empty, Pointer(0), false)
    }
    pub fn run_name_parameter<A: Argument>(
        &self,
        host: &mut impl ManagerHost,
        allocator: &mut impl Allocation,
        name: &str,
        argument: A,
    ) -> Result<bool> {
        if !A::CAN_FORM_POINTER || A::POINTER_CONVERTIBLE_TO_COMMIT {
            if A::CONVERTIBLE_TO_COMMIT {
                return Err(Error::IllFormed("RunAction(name,T) overload set"));
            }
            // The named candidate is removed, but the action candidate may still
            // bind a temporary TOOL_ACTION through its non-explicit string ctor.
            let action = match host.action_from_name(name) {
                Ok(action) => action,
                Err(Error::Terminate) => return Err(Error::Terminate),
                Err(e) => {
                    argument.destroy_argument();
                    return Err(e);
                }
            };
            let result = argument.with_parameter(allocator, |p| {
                host.do_run_action(Target::Action(action), true, p, Pointer(0), false)
            });
            if matches!(result, Err(Error::Terminate)) {
                return result;
            }
            match host.destroy_converted_action(action) {
                Ok(()) => return result,
                Err(Error::Unported { upstream, unit }) => {
                    return Err(Error::Unported { upstream, unit })
                }
                Err(_) => return Err(Error::Terminate),
            }
        }
        argument.with_parameter(allocator, |p| {
            host.do_run_action(Target::Name(name), true, p, Pointer(0), false)
        })
    }
    pub fn run_action(&self, host: &mut impl ManagerHost, action: Pointer) -> Result<bool> {
        host.do_run_action(Target::Action(action), true, &Empty, Pointer(0), false)
    }
    pub fn run_action_parameter<A: Argument>(
        &self,
        host: &mut impl ManagerHost,
        allocator: &mut impl Allocation,
        action: Pointer,
        argument: A,
    ) -> Result<bool> {
        if A::CONVERTIBLE_TO_COMMIT {
            return Err(Error::IllFormed("RunAction(action,T) enable_if"));
        }
        argument.with_parameter(allocator, |p| {
            host.do_run_action(Target::Action(action), true, p, Pointer(0), false)
        })
    }
    pub fn run_synchronous(
        &self,
        host: &mut impl ManagerHost,
        action: Pointer,
        commit: Pointer,
    ) -> Result<bool> {
        host.do_run_action(Target::Action(action), true, &Empty, commit, false)
    }
    pub fn run_synchronous_parameter<A: Argument>(
        &self,
        host: &mut impl ManagerHost,
        allocator: &mut impl Allocation,
        action: Pointer,
        commit: Pointer,
        argument: A,
    ) -> Result<bool> {
        argument.with_parameter(allocator, |p| {
            host.do_run_action(Target::Action(action), true, p, commit, false)
        })
    }
    pub fn post_name(&self, host: &mut impl ManagerHost, name: &str) -> Result<bool> {
        host.do_run_action(Target::Name(name), false, &Empty, Pointer(0), false)
    }
    pub fn post_name_parameter<A: Argument>(
        &self,
        host: &mut impl ManagerHost,
        allocator: &mut impl Allocation,
        name: &str,
        argument: A,
    ) -> Result<bool> {
        argument.with_parameter(allocator, |p| {
            host.do_run_action(Target::Name(name), false, p, Pointer(0), false)
        })
    }
    pub fn post_action_parameter<A: Argument>(
        &self,
        host: &mut impl ManagerHost,
        allocator: &mut impl Allocation,
        action: Pointer,
        argument: A,
    ) -> Result<bool> {
        if A::CONVERTIBLE_TO_COMMIT {
            return Err(Error::IllFormed("PostAction(action,T) enable_if"));
        }
        argument.with_parameter(allocator, |p| {
            host.do_run_action(Target::Action(action), false, p, Pointer(0), false)
        })
    }
    /// The zero-parameter action overload returns void and discards the bool.
    pub fn post_action(&self, host: &mut impl ManagerHost, action: Pointer) -> Result<()> {
        host.do_run_action(Target::Action(action), false, &Empty, Pointer(0), false)?;
        Ok(())
    }
    pub fn post_api_action(
        &self,
        host: &mut impl ManagerHost,
        action: Pointer,
        commit: Pointer,
    ) -> Result<bool> {
        host.do_run_action(Target::Action(action), false, &Empty, commit, true)
    }
}
