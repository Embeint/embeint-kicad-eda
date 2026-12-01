// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/api_task_scheduler.h`: `API_TASK`, `API_TASK_SCHEDULER` and its private
//! `TASK_ENTRY`.
//!
//! Every `API_TASK_SCHEDULER` member is out-of-line in `common/api/api_task_scheduler.cpp`
//! (unit [`API_TASK_SCHEDULER_CPP_UNIT`]) and returns [`ApiError::Unported`] here. The
//! scheduler's `std::mutex` and its `wxEvtHandler` base (the `QueueEvent` pump) are host
//! execution, which this portable crate does not model: no timing-dependent behaviour is
//! claimed. `std::shared_ptr` is [`Rc`]; a null `shared_ptr` is `None`.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::marker::PhantomData;

use kicad_map_helpers::wx_string::WxString;

use crate::{ApiError, API_TASK_SCHEDULER_CPP_UNIT};

/// `API_TASK`, a long-running API operation.
///
/// `virtual ~API_TASK() = default` is the implementor's `Drop`: the last owner of a
/// `Rc<dyn ApiTask>` (the last `std::shared_ptr<API_TASK>`) runs the most derived destructor,
/// then the members, then the empty base destructor.
pub trait ApiTask {
    /// `kiapi::common::tasks::TaskStatusResponse`, a generated protobuf message.
    type Status: ?Sized;

    /// `virtual void Run() = 0`: the task runner, called on the main thread.
    fn run(&mut self);

    /// `virtual void FillStatus( TaskStatusResponse& aStatus ) const = 0`: called after
    /// [`ApiTask::run`] returns; fills in the result of the run.
    fn fill_status(&self, status: &mut Self::Status);
}

/// `API_TASK_SCHEDULER::MAX_FINISHED_TASKS`: how many finished results stay retrievable.
pub const MAX_FINISHED_TASKS: usize = 32;

/// `API_TASK_SCHEDULER::TASK_ENTRY`. `T` is the pointee of the entry's
/// `std::shared_ptr<API_TASK>`, chosen by the scheduler's owner.
#[derive(Debug)]
pub struct TaskEntry<T: ?Sized> {
    /// `std::string token`.
    pub token: Vec<u8>,
    /// `wxString description`.
    pub description: WxString,
    /// `std::shared_ptr<API_TASK> task`.
    pub task: Option<Rc<T>>,
    /// `bool finished = false`.
    pub finished: bool,
    /// `bool failed = false`.
    pub failed: bool,
    /// `std::string failureMessage`.
    pub failure_message: Vec<u8>,
}

impl<T: ?Sized> TaskEntry<T> {
    /// The implicit default constructor (`std::make_shared<TASK_ENTRY>()`): empty strings, a
    /// null task, and the default member initializers `finished = false`, `failed = false`.
    pub const fn new() -> Self {
        Self {
            token: Vec::new(),
            description: WxString::new(),
            task: None,
            finished: false,
            failed: false,
            failure_message: Vec::new(),
        }
    }
}

impl<T: ?Sized> Default for TaskEntry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// `API_TASK_SCHEDULER`'s members, in declaration order (the mutex is the host's).
///
/// `T` is the task pointee (see [`TaskEntry`]) and `S` the `TaskStatusResponse` type that
/// [`ApiTaskScheduler::get_status`] returns. The constructor is private and out-of-line
/// (`Instance()` builds the only object), so the owner unit fills these fields.
#[derive(Debug)]
pub struct ApiTaskScheduler<T: ?Sized, S> {
    /// `std::map<std::string, std::shared_ptr<TASK_ENTRY>> m_tasks`.
    pub tasks: BTreeMap<Vec<u8>, Rc<TaskEntry<T>>>,
    /// `std::deque<std::string> m_finishedTokens`.
    pub finished_tokens: VecDeque<Vec<u8>>,
    /// `uint64_t m_taskActivity = 0` (fork addition; see `TaskActivity`).
    pub task_activity: u64,
    /// The `TaskStatusResponse` type [`ApiTaskScheduler::get_status`] returns.
    pub status: PhantomData<fn() -> S>,
}

fn unported(upstream: &'static str) -> ApiError {
    // UNPORTED(common.api.application.ui.p004): the named API_TASK_SCHEDULER member.
    ApiError::Unported {
        upstream,
        unit: API_TASK_SCHEDULER_CPP_UNIT,
    }
}

impl<T: ?Sized, S> ApiTaskScheduler<T, S> {
    /// `static API_TASK_SCHEDULER& Instance()` (with the private `API_TASK_SCHEDULER()`).
    pub fn instance() -> Result<Self, ApiError> {
        Err(unported("API_TASK_SCHEDULER::Instance"))
    }

    /// `~API_TASK_SCHEDULER()`.
    pub fn destroy(self) -> Result<(), ApiError> {
        Err(unported("API_TASK_SCHEDULER::~API_TASK_SCHEDULER"))
    }

    /// `std::optional<std::string> StartTask( const std::shared_ptr<API_TASK>& aTask,
    /// const wxString& aDescription )`.
    pub fn start_task(
        &mut self,
        task: &Option<Rc<T>>,
        description: &WxString,
    ) -> Result<Option<Vec<u8>>, ApiError> {
        let _ = (task, description);
        Err(unported("API_TASK_SCHEDULER::StartTask"))
    }

    /// `std::optional<TaskStatusResponse> GetStatus( const std::string& aToken ) const`.
    pub fn get_status(&self, token: &[u8]) -> Result<Option<S>, ApiError> {
        let _ = token;
        Err(unported("API_TASK_SCHEDULER::GetStatus"))
    }

    /// `std::shared_ptr<API_TASK> GetFinishedTask( const std::string& aToken ) const`.
    pub fn get_finished_task(&self, token: &[u8]) -> Result<Option<Rc<T>>, ApiError> {
        let _ = token;
        Err(unported("API_TASK_SCHEDULER::GetFinishedTask"))
    }

    /// `bool AnyTaskRunning() const`.
    pub fn any_task_running(&self) -> Result<bool, ApiError> {
        Err(unported("API_TASK_SCHEDULER::AnyTaskRunning"))
    }

    /// `uint64_t TaskActivity() const` (fork addition).
    pub fn task_activity(&self) -> Result<u64, ApiError> {
        Err(unported("API_TASK_SCHEDULER::TaskActivity"))
    }

    /// `void Pump()`.
    pub fn pump(&mut self) -> Result<(), ApiError> {
        Err(unported("API_TASK_SCHEDULER::Pump"))
    }

    /// `void onTaskRunEvent( wxCommandEvent& aEvent )` (private), for the event carrying
    /// `aToken`.
    pub fn on_task_run_event(&mut self, token: &[u8]) -> Result<(), ApiError> {
        let _ = token;
        Err(unported("API_TASK_SCHEDULER::onTaskRunEvent"))
    }

    /// `void runTask( const std::string& aToken )` (private).
    pub fn run_task(&mut self, token: &[u8]) -> Result<(), ApiError> {
        let _ = token;
        Err(unported("API_TASK_SCHEDULER::runTask"))
    }
}
