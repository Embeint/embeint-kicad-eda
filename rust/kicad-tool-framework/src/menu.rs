// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{unavailable, Error, Pointer, Result, SOURCE_UNIT};
use alloc::vec::Vec;

/// S is the host's shared_ptr<ACTION_MENU> owner. GetSubMenus returns a mutable
/// reference to the actual container, allowing callers to share/reorder/erase owners.
pub struct ToolMenu<S> {
    sub_menus: Vec<S>,
}
impl<S> ToolMenu<S> {
    pub fn new(_tool: Pointer) -> Result<Self> {
        // UNPORTED(common.tool.application.ui.p008): TOOL_MENU::TOOL_MENU
        unavailable("TOOL_MENU::TOOL_MENU", SOURCE_UNIT)
    }
    pub fn from_state_fixture(sub_menus: Vec<S>) -> Self {
        Self { sub_menus }
    }
    pub fn get_sub_menus(&mut self) -> &mut Vec<S> {
        &mut self.sub_menus
    }
}
pub trait ZoomHost {
    type Allocation;
    type Menu;
    /// `operator new` happens before entering ZOOM_MENU's constructor.
    fn allocate(&mut self) -> Result<Self::Allocation>;
    fn construct(
        &mut self,
        allocation: &mut Self::Allocation,
        parent: Pointer,
    ) -> Result<Self::Menu>;
    /// Failed construction releases the new-expression allocation, never calls the
    /// destructor of the incompletely constructed ZOOM_MENU.
    fn release_failed(&mut self, allocation: Self::Allocation);
    fn complete(&mut self, allocation: Self::Allocation, menu: Self::Menu) -> Self::Menu;
}
pub struct ZoomMenu {
    parent: Pointer,
}
impl ZoomMenu {
    pub fn new(_parent: Pointer) -> Result<Self> {
        // UNPORTED(common.tool.application.ui.p008): ZOOM_MENU::ZOOM_MENU
        unavailable("ZOOM_MENU::ZOOM_MENU", SOURCE_UNIT)
    }
    pub fn from_state_fixture(parent: Pointer) -> Self {
        Self { parent }
    }
    /// `return new ZOOM_MENU(m_parent)`: same parent (including null), fresh
    /// object, no clone of current contents/title/base state.
    pub fn create<H: ZoomHost>(&self, host: &mut H) -> Result<H::Menu> {
        let mut allocation = host.allocate()?;
        match host.construct(&mut allocation, self.parent) {
            Ok(menu) => Ok(host.complete(allocation, menu)),
            Err(error) => {
                if !matches!(error, Error::Terminate) {
                    host.release_failed(allocation);
                }
                Err(error)
            }
        }
    }
}
