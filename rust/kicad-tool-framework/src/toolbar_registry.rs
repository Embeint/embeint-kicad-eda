// SPDX-License-Identifier: GPL-3.0-or-later
//! `common/tool/ui/toolbar_context_menu_registry.cpp`: one application-owned
//! registry context replaces the two native process-wide maps. Callback copying
//! remains a host operation; this registry never constructs or invokes a menu.
use alloc::vec::Vec;
pub const UNIT: &str = "common.tool.ui.application.pure.p001";

/// The host's by-value std::function copy, including a throwing target copy.
/// A successful copy is independently owned and outlives later registrations.
pub trait CopyFactory: Sized {
    type Error;
    fn try_copy(&self) -> core::result::Result<Self, Self::Error>;
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Resource,
    InvalidState,
    Copy(E),
}
struct Entry<F> {
    key: Vec<u8>,
    factory: Option<F>,
}
#[derive(Default)]
struct FactoryMap<F> {
    entries: Vec<Entry<F>>,
}
impl<F> FactoryMap<F> {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
    fn set<E>(&mut self, key: &[u8], factory: Option<F>) -> core::result::Result<(), Error<E>> {
        match self.entries.binary_search_by(|e| e.key.as_slice().cmp(key)) {
            Ok(i) => {
                let old = core::mem::replace(
                    &mut self.entries.get_mut(i).ok_or(Error::InvalidState)?.factory,
                    factory,
                );
                drop(old);
            }
            Err(i) => {
                let mut owned = Vec::new();
                owned
                    .try_reserve_exact(key.len())
                    .map_err(|_| Error::Resource)?;
                owned.extend_from_slice(key);
                self.entries.try_reserve(1).map_err(|_| Error::Resource)?;
                if i > self.entries.len() {
                    return Err(Error::InvalidState);
                }
                self.entries.insert(
                    i,
                    Entry {
                        key: owned,
                        factory,
                    },
                );
            }
        }
        Ok(())
    }
}
impl<F: CopyFactory> FactoryMap<F> {
    fn get(&self, key: &[u8]) -> core::result::Result<Option<F>, Error<F::Error>> {
        match self.entries.binary_search_by(|e| e.key.as_slice().cmp(key)) {
            Ok(i) => self
                .entries
                .get(i)
                .ok_or(Error::InvalidState)?
                .factory
                .as_ref()
                .map(F::try_copy)
                .transpose()
                .map_err(Error::Copy),
            Err(_) => Ok(None),
        }
    }
}
pub struct ToolbarContextMenuRegistry<F> {
    actions: FactoryMap<F>,
    groups: FactoryMap<F>,
}
impl<F> Default for ToolbarContextMenuRegistry<F> {
    fn default() -> Self {
        Self::new()
    }
}
impl<F> ToolbarContextMenuRegistry<F> {
    pub fn new() -> Self {
        Self {
            actions: FactoryMap::new(),
            groups: FactoryMap::new(),
        }
    }
    fn get_action_menus(&mut self) -> &mut FactoryMap<F> {
        &mut self.actions
    }
    fn get_group_menus(&mut self) -> &mut FactoryMap<F> {
        &mut self.groups
    }
}
impl<F: CopyFactory> ToolbarContextMenuRegistry<F> {
    /// Register by value, replacing the old callable even when the new one is null.
    pub fn register_menu_factory(
        &mut self,
        name: &[u8],
        factory: Option<F>,
    ) -> core::result::Result<(), Error<F::Error>> {
        self.get_action_menus().set(name, factory)
    }
    pub fn register_group_menu_factory(
        &mut self,
        name: &[u8],
        factory: Option<F>,
    ) -> core::result::Result<(), Error<F::Error>> {
        self.get_group_menus().set(name, factory)
    }
    pub fn get_menu_factory(
        &mut self,
        name: &[u8],
    ) -> core::result::Result<Option<F>, Error<F::Error>> {
        self.get_action_menus().get(name)
    }
    pub fn get_group_menu_factory(
        &mut self,
        name: &[u8],
    ) -> core::result::Result<Option<F>, Error<F::Error>> {
        self.get_group_menus().get(name)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug, PartialEq, Eq)]
    struct F(u32);
    impl CopyFactory for F {
        type Error = ();
        fn try_copy(&self) -> core::result::Result<Self, ()> {
            if self.0 == 7 {
                Err(())
            } else {
                Ok(F(self.0))
            }
        }
    }
    #[test]
    fn copies_survive_replacement_and_namespaces_are_independent(
    ) -> core::result::Result<(), Error<()>> {
        let mut r = ToolbarContextMenuRegistry::new();
        r.register_menu_factory(b"a\0\xff", Some(F(1)))?;
        r.register_group_menu_factory(b"a\0\xff", Some(F(2)))?;
        let copy = r.get_menu_factory(b"a\0\xff")?;
        r.register_menu_factory(b"a\0\xff", None)?;
        assert_eq!(copy, Some(F(1)));
        assert_eq!(r.get_menu_factory(b"a\0\xff")?, None);
        assert_eq!(r.get_group_menu_factory(b"a\0\xff")?, Some(F(2)));
        assert_eq!(r.get_menu_factory(b"missing")?, None);
        Ok(())
    }
    #[test]
    fn copy_exception_leaves_registration_retrievable() -> core::result::Result<(), Error<()>> {
        let mut r = ToolbarContextMenuRegistry::new();
        r.register_menu_factory(b"", Some(F(7)))?;
        assert_eq!(r.get_menu_factory(b""), Err(Error::Copy(())));
        assert_eq!(r.get_menu_factory(b""), Err(Error::Copy(())));
        r.register_menu_factory(b"", Some(F(8)))?;
        assert_eq!(r.get_menu_factory(b"")?, Some(F(8)));
        Ok(())
    }
}
