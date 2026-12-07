// SPDX-License-Identifier: GPL-3.0-or-later
//! `common/ui_events.cpp` declarations, registered by the host. The application
//! owns this bundle instead of process-global tags. Numeric IDs, registration
//! lifetime and UI delivery remain host responsibilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEvent {
    UnitsChanged,
    LanguageChanged,
    ShowErrorInfobar,
    ShowWarningInfobar,
}
pub const EVENTS: [UiEvent; 4] = [
    UiEvent::UnitsChanged,
    UiEvent::LanguageChanged,
    UiEvent::ShowErrorInfobar,
    UiEvent::ShowWarningInfobar,
];
impl UiEvent {
    pub const fn name(self) -> &'static str {
        match self {
            Self::UnitsChanged => "EDA_EVT_UNITS_CHANGED",
            Self::LanguageChanged => "EDA_LANG_CHANGED",
            Self::ShowErrorInfobar => "EDA_EVT_SHOW_ERROR_INFOBAR",
            Self::ShowWarningInfobar => "EDA_EVT_SHOW_WARNING_INFOBAR",
        }
    }
}
/// Same host boundary as `wxNewEventType()` in `wxDEFINE_EVENT`.
/// The host supplies actual event-type values; this module never numbers them.
pub trait EventHost {
    type EventType;
    fn new_event_type(&mut self) -> Self::EventType;
}
pub struct UiEvents<T> {
    units_changed: T,
    language_changed: T,
    show_error_infobar: T,
    show_warning_infobar: T,
}
impl<T> UiEvents<T> {
    /// Four calls in source declaration order, once per application context.
    pub fn register(host: &mut impl EventHost<EventType = T>) -> Self {
        let units_changed = host.new_event_type();
        let language_changed = host.new_event_type();
        let show_error_infobar = host.new_event_type();
        let show_warning_infobar = host.new_event_type();
        Self {
            units_changed,
            language_changed,
            show_error_infobar,
            show_warning_infobar,
        }
    }
    pub fn get(&self, event: UiEvent) -> &T {
        match event {
            UiEvent::UnitsChanged => &self.units_changed,
            UiEvent::LanguageChanged => &self.language_changed,
            UiEvent::ShowErrorInfobar => &self.show_error_infobar,
            UiEvent::ShowWarningInfobar => &self.show_warning_infobar,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Host {
        values: alloc::collections::VecDeque<i32>,
        calls: usize,
    }
    impl EventHost for Host {
        type EventType = i32;
        fn new_event_type(&mut self) -> i32 {
            self.calls += 1;
            self.values.pop_front().unwrap_or(111)
        }
    }
    #[test]
    fn registration_preserves_host_values_and_order() {
        let values = [i32::MIN, 42, -17, i32::MAX];
        let mut host = Host {
            values: values.into_iter().collect(),
            calls: 0,
        };
        let events = UiEvents::register(&mut host);
        for (event, value) in EVENTS.into_iter().zip(values) {
            assert_eq!(*events.get(event), value);
        }
        assert!(host.values.is_empty());
        assert_eq!(host.calls, 4);
    }
}
