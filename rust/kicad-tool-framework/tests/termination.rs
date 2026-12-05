// SPDX-License-Identifier: GPL-3.0-or-later
//! Portable host-protocol probes, not qualification of unavailable native methods.
use kicad_include_pure::ki_any::{AnyType, Thrown, TypeInfo};
use kicad_math::vector::Vector2D;
use kicad_tool_framework::holder::{EventValue, HolderHost, ScopedToolPusher};
use kicad_tool_framework::manager::{ManagerHost, ManagerState, Target, ToolManager};
use kicad_tool_framework::menu::{ZoomHost, ZoomMenu};
use kicad_tool_framework::parameter::{Allocation, Parameter, ReferenceArgument, ValueArgument};
use kicad_tool_framework::{Error, Pointer, Result, SOURCE_UNIT};
use std::{cell::RefCell, rc::Rc};

type Log = Rc<RefCell<Vec<&'static str>>>;

#[derive(Clone)]
struct Traced<const SIZE: usize>(Log);
impl<const SIZE: usize> AnyType for Traced<SIZE> {
    const TYPE: TypeInfo = TypeInfo::new("terminal-host-probe");
    const SIZE: usize = SIZE;
    const ALIGN: usize = 4;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> std::result::Result<Self, Thrown> {
        self.0.borrow_mut().push("copy");
        Ok(self.clone())
    }
    fn take(&mut self) -> std::result::Result<Self, Thrown> {
        self.0.borrow_mut().push("move");
        Ok(self.clone())
    }
    fn destroy(self) {
        self.0.borrow_mut().push("destroy");
    }
}
impl<const SIZE: usize> EventValue for Traced<SIZE> {
    fn copy_event(&self) -> Result<Self> {
        self.0.borrow_mut().push("copy_event");
        Ok(self.clone())
    }
    fn destroy_event(self) {
        self.0.borrow_mut().push("destroy_event");
    }
}

struct Host {
    log: Log,
    error: Error,
    fail_conversion: bool,
}
impl ManagerHost for Host {
    fn action_from_name(&mut self, _: &str) -> Result<Pointer> {
        self.log.borrow_mut().push("convert");
        if self.fail_conversion {
            Err(self.error.clone())
        } else {
            Ok(Pointer(1))
        }
    }
    fn destroy_converted_action(&mut self, _: Pointer) -> Result<()> {
        self.log.borrow_mut().push("destroy_action");
        Ok(())
    }
    fn do_run_action(
        &mut self,
        _: Target<'_>,
        _: bool,
        _: &dyn Parameter,
        _: Pointer,
        _: bool,
    ) -> Result<bool> {
        self.log.borrow_mut().push("dispatch");
        Err(self.error.clone())
    }
}
impl<const SIZE: usize> HolderHost<Traced<SIZE>> for Host {
    fn push_tool(&mut self, _: &Traced<SIZE>) -> Result<()> {
        self.log.borrow_mut().push("push");
        Err(self.error.clone())
    }
}
impl ZoomHost for Host {
    type Allocation = ();
    type Menu = ();
    fn allocate(&mut self) -> Result<()> {
        self.log.borrow_mut().push("allocate");
        Ok(())
    }
    fn construct(&mut self, _: &mut (), _: Pointer) -> Result<()> {
        self.log.borrow_mut().push("construct");
        Err(self.error.clone())
    }
    fn release_failed(&mut self, _: ()) {
        self.log.borrow_mut().push("release_failed");
    }
    fn complete(&mut self, _: (), menu: ()) {
        self.log.borrow_mut().push("complete");
        menu
    }
}
impl Allocation for Host {
    fn external_parameter(&mut self) -> Result<()> {
        self.log.borrow_mut().push("allocate_parameter");
        Err(self.error.clone())
    }
}
fn errors() -> [Error; 3] {
    [
        Error::Terminate,
        Error::Thrown(Thrown {
            kind: "host-error",
            what: "ordinary exception".into(),
        }),
        Error::Unported {
            upstream: "host-boundary",
            unit: SOURCE_UNIT,
        },
    ]
}
fn manager() -> ToolManager {
    ToolManager::from_state_fixture(ManagerState {
        tool_order: vec![],
        registered: vec![],
        id_index: vec![],
        type_index: vec![],
        active_tools: vec![],
        action_manager: Pointer(0),
        model: Pointer(0),
        view: Pointer(0),
        view_controls: Pointer(0),
        holder: Pointer(0),
        settings: Pointer(0),
        menu_cursor: Vector2D::new(0.0, 0.0),
        menu_active: false,
        warp_after_menu: false,
    })
    .unwrap()
}
fn host(error: Error) -> Host {
    Host {
        log: Rc::new(RefCell::new(vec![])),
        error,
        fail_conversion: false,
    }
}

fn parameter_cleanup<const SIZE: usize>() {
    for error in errors() {
        let terminal = error == Error::Terminate;
        let mut h = host(error.clone());
        let value = Traced::<SIZE>(h.log.clone());
        let result =
            manager().run_action_parameter(&mut h, &mut (), Pointer(1), ValueArgument::<_>(value));
        assert_eq!(result, Err(error.clone()));
        let mut expected = vec!["copy", "move", "destroy", "dispatch"];
        if !terminal {
            expected.extend(["destroy", "destroy"]);
        }
        assert_eq!(*h.log.borrow(), expected);

        h.log.borrow_mut().clear();
        let value = Traced::<SIZE>(h.log.clone());
        let result = manager().run_action_parameter(
            &mut h,
            &mut (),
            Pointer(1),
            ReferenceArgument::<_>(&value),
        );
        assert_eq!(result, Err(error));
        let mut expected = vec!["copy", "dispatch"];
        if !terminal {
            expected.push("destroy");
        }
        assert_eq!(*h.log.borrow(), expected);
    }
}
#[test]
fn inline_and_external_parameters_stop_cleanup_on_terminal_dispatch() {
    parameter_cleanup::<4>();
    parameter_cleanup::<32>();
}

#[test]
fn terminal_allocation_skips_temporary_and_argument_destruction() {
    for error in errors() {
        let mut h = host(error.clone());
        let value = Traced::<32>(h.log.clone());
        let result = manager().run_action_parameter(
            &mut host(error.clone()),
            &mut h,
            Pointer(1),
            ValueArgument::<_>(value),
        );
        assert_eq!(result, Err(error.clone()));
        let mut expected = vec!["copy", "allocate_parameter"];
        if error != Error::Terminate {
            expected.extend(["destroy", "destroy"]);
        }
        assert_eq!(*h.log.borrow(), expected);
    }
}

#[test]
fn implicit_action_conversion_preserves_terminal_and_throwing_cleanup() {
    for error in errors() {
        for fail_conversion in [false, true] {
            let mut h = host(error.clone());
            h.fail_conversion = fail_conversion;
            let value = Traced::<4>(h.log.clone());
            let result = manager().run_name_parameter(
                &mut h,
                &mut (),
                "action",
                ValueArgument::<_, false, true>(value),
            );
            assert_eq!(result, Err(error.clone()));
            let mut expected = vec!["convert"];
            if !fail_conversion {
                expected.extend(["copy", "move", "destroy", "dispatch"]);
                if error != Error::Terminate {
                    expected.extend(["destroy", "destroy", "destroy_action"]);
                }
            } else if error != Error::Terminate {
                expected.push("destroy");
            }
            assert_eq!(*h.log.borrow(), expected);
        }
    }
}

#[test]
fn terminal_push_and_zoom_construction_do_not_unwind_the_caller() {
    for error in errors() {
        let mut h = host(error.clone());
        let value = Traced::<4>(h.log.clone());
        let result = ScopedToolPusher::with_scope(Some(&mut h), &value, |_| Ok(()));
        assert_eq!(result, Err(error.clone()));
        let mut expected = vec!["copy_event", "push"];
        if error != Error::Terminate {
            expected.push("destroy_event");
        }
        assert_eq!(*h.log.borrow(), expected);
        h.log.borrow_mut().clear();
        let result = ZoomMenu::from_state_fixture(Pointer(1)).create(&mut h);
        assert_eq!(result, Err(error.clone()));
        let mut expected = vec!["allocate", "construct"];
        if error != Error::Terminate {
            expected.push("release_failed");
        }
        assert_eq!(*h.log.borrow(), expected);
    }
}
