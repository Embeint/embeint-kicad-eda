// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::api_enums::{from_proto_enum, to_proto_enum, FromProtoEnum, ToProtoEnum};
use crate::api_operation_log::{ApiOperationLog, CAPACITY, MAX_ID_LENGTH};
use crate::api_task_scheduler::{ApiTask, ApiTaskScheduler, TaskEntry, MAX_FINISHED_TASKS};
use crate::api_utils::ApiUtilsDeclaration;
use crate::cross_probe_client::CrossProbeClient;
use crate::plugin_action_scope::PluginActionScope;
use crate::serializable::Serializable;
use crate::{
    ApiError, API_COMMON_CPP_UNIT, API_OPERATION_LOG_CPP_UNIT, API_TASK_SCHEDULER_CPP_UNIT,
};

#[test]
fn plugin_action_scope_values_follow_the_declaration() {
    let names = [
        "INVALID",
        "PCB",
        "SCHEMATIC",
        "FOOTPRINT",
        "SYMBOL",
        "PROJECT_MANAGER",
        "FOOTPRINT_WIZARD",
    ];
    for (index, scope) in PluginActionScope::ENUMERATORS.iter().enumerate() {
        assert_eq!(scope.to_int(), index as i32);
        assert_eq!(scope.name(), names.get(index).copied());
        assert_eq!(PluginActionScope::from_int(index as i32), *scope);
    }
    for value in [i32::MIN, -1, 7, 8, i32::MAX] {
        let scope = PluginActionScope::from_int(value);
        assert_eq!(scope.to_int(), value);
        assert_eq!(scope.name(), None);
        assert!(!PluginActionScope::ENUMERATORS.contains(&scope));
    }
}

#[test]
fn plugin_action_scope_orders_by_the_underlying_int() {
    let values = [i32::MIN, -7, -1, 0, 1, 3, 6, 7, 1000, i32::MAX];
    for left in values {
        for right in values {
            let (a, b) = (
                PluginActionScope::from_int(left),
                PluginActionScope::from_int(right),
            );
            assert_eq!(a.cmp(&b), left.cmp(&right));
            assert_eq!(a.partial_cmp(&b), Some(left.cmp(&right)));
            assert_eq!(a == b, left == right);
        }
    }
    assert!(PluginActionScope::from_int(-1) < PluginActionScope::Invalid);
    assert!(PluginActionScope::FootprintWizard < PluginActionScope::from_int(7));
    let mut scopes: Vec<PluginActionScope> = [7, 0, -1, 6, i32::MIN, 3]
        .into_iter()
        .map(PluginActionScope::from_int)
        .collect();
    scopes.sort();
    let sorted: Vec<i32> = scopes.into_iter().map(PluginActionScope::to_int).collect();
    assert_eq!(sorted, vec![i32::MIN, -1, 0, 3, 6, 7]);
}

#[test]
fn operation_log_starts_empty_and_contains_compares_bytes() {
    let mut log: ApiOperationLog<u32> = ApiOperationLog::new();
    assert!(log.entries.is_empty() && log.order.is_empty());
    assert!(!log.contains(b""));
    log.entries.insert(b"op-1".to_vec(), 1);
    log.entries.insert(vec![0xff, 0x00], 2);
    log.entries.insert(Vec::new(), 3);
    assert!(log.contains(b"op-1"));
    assert!(log.contains(&[0xff, 0x00]));
    assert!(log.contains(b""));
    assert!(!log.contains(b"op-"));
    assert!(!log.contains(b"op-1\0"));
    assert!(!log.contains(&[0xff]));
    // Contains reads only the map, never the eviction order.
    log.order.push_back(b"elsewhere".to_vec());
    assert!(!log.contains(b"elsewhere"));
    assert_eq!(CAPACITY, 1024);
    assert_eq!(MAX_ID_LENGTH, 128);
    assert_eq!(ApiOperationLog::<u32>::default(), ApiOperationLog::new());
}

#[test]
fn operation_log_out_of_line_members_defer_to_their_owner() {
    let mut log: ApiOperationLog<u32> = ApiOperationLog::new();
    let owner = |upstream| ApiError::Unported {
        upstream,
        unit: API_OPERATION_LOG_CPP_UNIT,
    };
    assert_eq!(
        ApiOperationLog::<u32>::instance(),
        Err(owner("API_OPERATION_LOG::Instance"))
    );
    assert_eq!(
        ApiOperationLog::<u32>::check_id(b"x"),
        Err(owner("API_OPERATION_LOG::CheckId"))
    );
    assert_eq!(log.record(&1), Err(owner("API_OPERATION_LOG::Record")));
    assert_eq!(
        log.resolve(b"x", 0u8, b"", b""),
        Err(owner("API_OPERATION_LOG::Resolve"))
    );
    assert_eq!(log.find(b"x"), Err(owner("API_OPERATION_LOG::Find")));
    assert_eq!(log.clear(), Err(owner("API_OPERATION_LOG::Clear")));
    assert!(log.entries.is_empty());
}

struct Recorded {
    tag: u8,
    log: Rc<RefCell<Vec<(u8, &'static str)>>>,
}

impl Drop for Recorded {
    fn drop(&mut self) {
        self.log.borrow_mut().push((self.tag, "destroyed"));
    }
}

impl ApiTask for Recorded {
    type Status = Vec<u8>;
    fn run(&mut self) {
        self.log.borrow_mut().push((self.tag, "run"));
    }
    fn fill_status(&self, status: &mut Vec<u8>) {
        status.push(self.tag);
    }
}

impl Serializable for Recorded {
    type Any = Vec<u8>;
}

#[test]
fn virtual_destructors_run_the_implementors_drop() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut task: Box<dyn ApiTask<Status = Vec<u8>>> = Box::new(Recorded {
        tag: 1,
        log: Rc::clone(&log),
    });
    task.run();
    let mut status = Vec::new();
    task.fill_status(&mut status);
    assert_eq!(status, vec![1]);
    drop(task);
    let shared: Rc<RefCell<dyn ApiTask<Status = Vec<u8>>>> = Rc::new(RefCell::new(Recorded {
        tag: 2,
        log: Rc::clone(&log),
    }));
    let second = Rc::clone(&shared);
    drop(shared);
    assert_eq!(log.borrow().len(), 2);
    drop(second);
    let object: Box<dyn Serializable<Any = Vec<u8>>> = Box::new(Recorded {
        tag: 3,
        log: Rc::clone(&log),
    });
    drop(object);
    assert_eq!(
        *log.borrow(),
        vec![
            (1, "run"),
            (1, "destroyed"),
            (2, "destroyed"),
            (3, "destroyed")
        ]
    );
}

#[test]
fn serializable_base_bodies_defer_to_their_owner() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut object = Recorded { tag: 4, log };
    let mut container = Vec::new();
    let owner = |upstream| ApiError::Unported {
        upstream,
        unit: API_COMMON_CPP_UNIT,
    };
    assert_eq!(
        object.serialize(&mut container),
        Err(owner("SERIALIZABLE::Serialize"))
    );
    assert_eq!(
        object.deserialize(&container),
        Err(owner("SERIALIZABLE::Deserialize"))
    );
}

#[test]
fn task_entry_and_scheduler_layouts() {
    let entry: TaskEntry<Recorded> = TaskEntry::new();
    assert!(entry.token.is_empty() && entry.description.is_empty());
    assert!(entry.task.is_none() && !entry.finished && !entry.failed);
    assert!(entry.failure_message.is_empty());
    assert_eq!(MAX_FINISHED_TASKS, 32);
    let owner = |upstream| ApiError::Unported {
        upstream,
        unit: API_TASK_SCHEDULER_CPP_UNIT,
    };
    assert_eq!(
        ApiTaskScheduler::<Recorded, Vec<u8>>::instance().err(),
        Some(owner("API_TASK_SCHEDULER::Instance"))
    );
    let mut scheduler: ApiTaskScheduler<Recorded, Vec<u8>> = ApiTaskScheduler {
        tasks: Default::default(),
        finished_tokens: Default::default(),
        task_activity: 0,
        status: core::marker::PhantomData,
    };
    let description = kicad_map_helpers::wx_string::WxString::new();
    assert_eq!(
        scheduler.start_task(&None, &description),
        Err(owner("API_TASK_SCHEDULER::StartTask"))
    );
    assert_eq!(
        scheduler.get_status(b"t"),
        Err(owner("API_TASK_SCHEDULER::GetStatus"))
    );
    assert_eq!(
        scheduler.get_finished_task(b"t").err(),
        Some(owner("API_TASK_SCHEDULER::GetFinishedTask"))
    );
    assert_eq!(
        scheduler.any_task_running(),
        Err(owner("API_TASK_SCHEDULER::AnyTaskRunning"))
    );
    assert_eq!(
        scheduler.task_activity(),
        Err(owner("API_TASK_SCHEDULER::TaskActivity"))
    );
    assert_eq!(scheduler.pump(), Err(owner("API_TASK_SCHEDULER::Pump")));
    assert_eq!(
        scheduler.on_task_run_event(b"t"),
        Err(owner("API_TASK_SCHEDULER::onTaskRunEvent"))
    );
    assert_eq!(
        scheduler.run_task(b"t"),
        Err(owner("API_TASK_SCHEDULER::runTask"))
    );
    assert_eq!(
        scheduler.destroy(),
        Err(owner("API_TASK_SCHEDULER::~API_TASK_SCHEDULER"))
    );
}

#[test]
fn api_utils_declarations_defer_with_their_defaults() {
    assert_eq!(ApiUtilsDeclaration::ALL.len(), 34);
    let mut scaled = 0;
    for declaration in ApiUtilsDeclaration::ALL {
        assert_eq!(
            declaration.unported(),
            ApiError::Unported {
                upstream: declaration.upstream(),
                unit: API_COMMON_CPP_UNIT,
            }
        );
        if declaration.default_arguments() == [("aScale", "pcbIUScale")] {
            scaled += 1;
        }
    }
    assert_eq!(scaled, 16);
    assert_eq!(
        ApiUtilsDeclaration::MakeResponseStatus.default_arguments(),
        &[("aMessage", "\"\"")]
    );
    let variables = ApiUtilsDeclaration::ALL
        .iter()
        .filter(|d| d.is_variable())
        .count();
    assert_eq!(variables, 3);
}

#[test]
fn cross_probe_members_defer_to_their_owner() {
    let mut client: CrossProbeClient<u8> = CrossProbeClient {
        peers: Default::default(),
    };
    let owner = |upstream| ApiError::Unported {
        upstream,
        unit: API_COMMON_CPP_UNIT,
    };
    assert_eq!(
        CrossProbeClient::<u8>::define(),
        Err(owner("CROSS_PROBE_CLIENT::s_peers"))
    );
    assert_eq!(
        client.send_to_frame(1, &()),
        Err(owner("CROSS_PROBE_CLIENT::SendToFrame"))
    );
    assert_eq!(
        client.announce_to_primary(1),
        Err(owner("CROSS_PROBE_CLIENT::AnnounceToPrimary"))
    );
    assert_eq!(
        client.register_peer(1, b"/tmp/s"),
        Err(owner("CROSS_PROBE_CLIENT::RegisterPeer"))
    );
    assert_eq!(
        CrossProbeClient::<u8>::is_on_standard_socket_path(),
        Err(owner("CROSS_PROBE_CLIENT::IsOnStandardSocketPath"))
    );
    assert!(client.peers.is_empty());
}

#[derive(Debug, PartialEq)]
enum KiCadSide {
    A,
    B,
}

impl FromProtoEnum<i32> for KiCadSide {
    fn from_proto_enum(value: i32) -> Self {
        if value == 1 {
            Self::A
        } else {
            Self::B
        }
    }
}

impl ToProtoEnum<i32> for KiCadSide {
    fn to_proto_enum(self) -> i32 {
        match self {
            Self::A => 1,
            Self::B => 2,
        }
    }
}

#[test]
fn proto_enum_templates_dispatch_to_the_specialisation() {
    assert_eq!(from_proto_enum::<KiCadSide, i32>(1), KiCadSide::A);
    assert_eq!(from_proto_enum::<KiCadSide, i32>(5), KiCadSide::B);
    assert_eq!(to_proto_enum::<KiCadSide, i32>(KiCadSide::B), 2);
}
