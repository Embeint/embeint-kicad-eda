// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/core/include/core/raii.h`: the scoped `NULLER`, `WINDOW_THAWER` and `WINDOW_DISABLER`.
//!
//! A `wxWindow` is a host object: the `wxWindow` members these bodies call (`IsFrozen`, `Thaw`,
//! `Freeze`, `Disable`, `Enable`, `Raise`) are the methods of [`WxWindow`], and what the toolkit
//! returns is the host's reply. A destructor that calls the host is an explicit `destroy`, since
//! a host call can fail and `Drop` cannot report it; `NULLER`'s destructor calls nothing and is
//! `Drop`. A null window that a body dereferences is refused as undefined.

use crate::ui_header::{UiHeaderError, UiResult};

/// The `wxWindow` members `raii.h` calls.
pub trait WxWindow {
    /// `IsFrozen()`.
    fn is_frozen(&mut self) -> UiResult<bool>;
    /// `Thaw()`.
    fn thaw(&mut self) -> UiResult<()>;
    /// `Freeze()`.
    fn freeze(&mut self) -> UiResult<()>;
    /// `Disable()` (its `bool` result is discarded by these bodies).
    fn disable(&mut self) -> UiResult<()>;
    /// `Enable()` (its `bool` result is discarded by these bodies).
    fn enable(&mut self) -> UiResult<()>;
    /// `Raise()`.
    fn raise(&mut self) -> UiResult<()>;
}

/// `NULLER`: nulls the referenced pointer when it goes out of scope.
pub struct Nuller<'a, P> {
    what: &'a mut Option<P>,
}

impl<'a, P> Nuller<'a, P> {
    /// `NULLER( void*& aPtr )`.
    pub fn new(ptr: &'a mut Option<P>) -> Self {
        Self { what: ptr }
    }

    /// The referenced pointer, while the guard holds it.
    pub fn get(&self) -> &Option<P> {
        self.what
    }

    /// The referenced pointer, mutable, while the guard holds it.
    pub fn get_mut(&mut self) -> &mut Option<P> {
        self.what
    }
}

impl<P> Drop for Nuller<'_, P> {
    /// `~NULLER()`: `m_what = nullptr`.
    fn drop(&mut self) {
        *self.what = None;
    }
}

const NULL_WINDOW: UiHeaderError = UiHeaderError::Undefined {
    upstream: "WINDOW_THAWER::WINDOW_THAWER",
    reason: "dereferencing a null wxWindow",
};

/// `WINDOW_THAWER`: thaws a window completely, refreezes it as often on destruction.
pub struct WindowThawer<'a, W: WxWindow> {
    window: &'a mut W,
    freeze_count: i32,
}

impl<'a, W: WxWindow> WindowThawer<'a, W> {
    /// `WINDOW_THAWER( wxWindow* aWindow )`: `while( m_window->IsFrozen() ) { m_window->Thaw();
    /// m_freezeCount++; }`.
    ///
    /// # Errors
    /// [`UiHeaderError::Undefined`] for a null window or when `m_freezeCount++` overflows; the
    /// host's error.
    pub fn new(window: Option<&'a mut W>) -> UiResult<Self> {
        let window = window.ok_or(NULL_WINDOW)?;
        let mut freeze_count = 0i32;
        while window.is_frozen()? {
            window.thaw()?;
            freeze_count = freeze_count
                .checked_add(1)
                .ok_or(UiHeaderError::Undefined {
                    upstream: "WINDOW_THAWER::WINDOW_THAWER",
                    reason: "m_freezeCount++ overflows int",
                })?;
        }
        Ok(Self {
            window,
            freeze_count,
        })
    }

    /// `m_freezeCount`.
    pub fn freeze_count(&self) -> i32 {
        self.freeze_count
    }

    /// `~WINDOW_THAWER()`: `while( m_freezeCount > 0 ) { m_window->Freeze(); m_freezeCount--; }`.
    pub fn destroy(mut self) -> UiResult<()> {
        while self.freeze_count > 0 {
            self.window.freeze()?;
            self.freeze_count -= 1;
        }
        Ok(())
    }
}

/// `WINDOW_DISABLER`: disables a window, re-enables and raises it on destruction.
pub struct WindowDisabler<'a, W: WxWindow> {
    win: Option<&'a mut W>,
}

impl<'a, W: WxWindow> WindowDisabler<'a, W> {
    /// `WINDOW_DISABLER( wxWindow* aWindow )`.
    pub fn new(window: Option<&'a mut W>) -> UiResult<Self> {
        let mut disabler = Self { win: window };
        if let Some(win) = disabler.win.as_deref_mut() {
            win.disable()?;
        }
        Ok(disabler)
    }

    /// `SuspendForTrueModal()`.
    pub fn suspend_for_true_modal(&mut self) -> UiResult<()> {
        match self.win.as_deref_mut() {
            Some(win) => win.enable(),
            None => Ok(()),
        }
    }

    /// `ResumeAfterTrueModal()`.
    pub fn resume_after_true_modal(&mut self) -> UiResult<()> {
        match self.win.as_deref_mut() {
            Some(win) => win.disable(),
            None => Ok(()),
        }
    }

    /// `~WINDOW_DISABLER()`.
    pub fn destroy(mut self) -> UiResult<()> {
        if let Some(win) = self.win.as_deref_mut() {
            win.enable()?;
            win.raise()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Script {
        frozen: Vec<bool>,
        calls: Vec<&'static str>,
    }

    impl WxWindow for Script {
        fn is_frozen(&mut self) -> UiResult<bool> {
            self.calls.push("IsFrozen");
            Ok(if self.frozen.is_empty() {
                false
            } else {
                self.frozen.remove(0)
            })
        }
        fn thaw(&mut self) -> UiResult<()> {
            self.calls.push("Thaw");
            Ok(())
        }
        fn freeze(&mut self) -> UiResult<()> {
            self.calls.push("Freeze");
            Ok(())
        }
        fn disable(&mut self) -> UiResult<()> {
            self.calls.push("Disable");
            Ok(())
        }
        fn enable(&mut self) -> UiResult<()> {
            self.calls.push("Enable");
            Ok(())
        }
        fn raise(&mut self) -> UiResult<()> {
            self.calls.push("Raise");
            Ok(())
        }
    }

    #[test]
    fn guards() -> UiResult<()> {
        let mut pointer = Some(7usize);
        {
            let guard = Nuller::new(&mut pointer);
            assert_eq!(*guard.get(), Some(7));
        }
        assert_eq!(pointer, None);

        let mut w = Script {
            frozen: vec![true, true, false],
            ..Script::default()
        };
        let thawer = WindowThawer::new(Some(&mut w))?;
        assert_eq!(thawer.freeze_count(), 2);
        thawer.destroy()?;
        assert_eq!(
            w.calls,
            ["IsFrozen", "Thaw", "IsFrozen", "Thaw", "IsFrozen", "Freeze", "Freeze"]
        );
        assert!(WindowThawer::<Script>::new(None).is_err());

        let mut w = Script::default();
        let mut disabler = WindowDisabler::new(Some(&mut w))?;
        disabler.suspend_for_true_modal()?;
        disabler.resume_after_true_modal()?;
        disabler.destroy()?;
        assert_eq!(w.calls, ["Disable", "Enable", "Disable", "Enable", "Raise"]);
        WindowDisabler::<Script>::new(None)?.destroy()?;
        Ok(())
    }
}
