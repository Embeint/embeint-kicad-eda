// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/kiplatform/port/wxgtk/touchpad.cpp`: no native touchpad gestures on GTK.

use alloc::boxed::Box;

use kicad_kiplatform::touchpad::{
    TouchpadGestureCallback, TouchpadGestureHandler, TouchpadPlatform,
};

use crate::host::Handle;

/// `bool IsNativeTouchpadGestureAvailable()`: `false`.
pub fn is_native_touchpad_gesture_available() -> bool {
    false
}

/// `std::unique_ptr<TOUCHPAD_GESTURE_HANDLER> CreateTouchpadGestureHandler( wxWindow*,
/// TOUCHPAD_GESTURE_CALLBACK )`: `nullptr`. The callback, taken by value, is destroyed unused.
pub fn create_touchpad_gesture_handler(
    _input_window: Handle,
    callback: TouchpadGestureCallback,
) -> Option<Box<dyn TouchpadGestureHandler>> {
    drop(callback);
    None
}

/// The GTK bodies behind the accepted header trait. Both are infallible and make no call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WxgtkTouchpad;

impl TouchpadPlatform for WxgtkTouchpad {
    type Window = crate::host::Ptr;

    fn is_native_touchpad_gesture_available(&mut self) -> bool {
        is_native_touchpad_gesture_available()
    }

    fn create_touchpad_gesture_handler(
        &mut self,
        input_window: Option<&Self::Window>,
        callback: TouchpadGestureCallback,
    ) -> Option<Box<dyn TouchpadGestureHandler>> {
        create_touchpad_gesture_handler(input_window.copied(), callback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_native_gestures() {
        let mut platform = WxgtkTouchpad;
        assert!(!platform.is_native_touchpad_gesture_available());
        assert!(platform
            .create_touchpad_gesture_handler(None, TouchpadGestureCallback::new(|_| {}))
            .is_none());
        assert!(create_touchpad_gesture_handler(
            Some(crate::host::Ptr(7)),
            TouchpadGestureCallback::empty()
        )
        .is_none());
    }
}
