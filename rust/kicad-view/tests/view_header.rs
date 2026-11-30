// SPDX-License-Identifier: GPL-3.0-or-later
//! Header behaviour of `VIEW` and `VIEW_CONTROLS`, independent of the oracle corpus.
use kicad_view::view::{BaseSet, RenderTarget, View, ViewId, VIEW_SOURCE_UNIT};
use kicad_view::view_controls::{VcSettings, ViewControlsBase};
use kicad_view::{ViewError, VIEW_SOURCES_UNIT};

#[test]
fn render_target_values_are_those_of_the_enumeration() {
    for v in 0..=7 {
        assert_eq!(RenderTarget::new(v).map(RenderTarget::value), Ok(v));
    }
    for v in [-1, 8, i32::MIN, i32::MAX] {
        assert!(matches!(
            RenderTarget::new(v),
            Err(ViewError::Undefined { .. })
        ));
    }
    assert_eq!(RenderTarget::TARGETS_NUMBER.value(), 4);
}

#[test]
fn base_set_reads_outside_the_set_are_refused() {
    let Ok(mut set) = BaseSet::new(3) else {
        panic!("a three-bit set fits");
    };
    assert_eq!(set.set(2, true), Ok(()));
    assert_eq!(set.get(2), Ok(true));
    assert_eq!(set.get(0), Ok(false));
    assert!(set.get(3).is_err());
    assert!(set.set(3, true).is_err());
}

#[test]
fn constructors_defer_to_the_common_view_sources() {
    assert_eq!(
        View::new(ViewId(1)).err(),
        Some(ViewError::Unported {
            upstream: "KIGFX::VIEW::VIEW",
            unit: VIEW_SOURCE_UNIT
        })
    );
    let reset = Some(ViewError::Unported {
        upstream: "KIGFX::VC_SETTINGS::Reset",
        unit: VIEW_SOURCES_UNIT,
    });
    assert_eq!(VcSettings::new().err(), reset);
    assert_eq!(ViewControlsBase::new(None).err(), reset);
}

/// A caller-controlled size the host cannot allocate is a typed refusal, never a panic.
#[test]
fn base_set_of_an_unallocatable_size_is_a_resource_refusal() {
    let result = std::panic::catch_unwind(|| BaseSet::new(usize::MAX));
    assert!(matches!(
        result,
        Ok(Err(kicad_view::ViewError::ResourceLimit { .. }))
    ));
}
