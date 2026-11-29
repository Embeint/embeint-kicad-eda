// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::IO_BASE_CPP_UNIT;
use alloc::vec;

fn text(units: &[i32]) -> WxString {
    WxString::from_units(units).unwrap_or_default()
}

/// A plugin that keeps every default and returns a stored container descriptor.
struct Plain {
    base: IoBaseState,
    desc: IoFileDesc,
}

impl IoBase for Plain {
    fn io_base(&self) -> &IoBaseState {
        &self.base
    }
    fn io_base_mut(&mut self) -> &mut IoBaseState {
        &mut self.base
    }
    fn get_library_desc(&self) -> Result<IoFileDesc, IoError> {
        self.desc.try_clone()
    }
}

/// A plugin overriding the queries and the reporter setter, as SCH_IO_DATABASE and
/// CADSTAR do, to show the defaults are only defaults.
struct Overriding {
    base: IoBaseState,
    reports: Vec<Severity>,
}

impl IoBase for Overriding {
    fn io_base(&self) -> &IoBaseState {
        &self.base
    }
    fn io_base_mut(&mut self) -> &mut IoBaseState {
        &mut self.base
    }
    fn get_library_desc(&self) -> Result<IoFileDesc, IoError> {
        IoFileDesc::new(&text(&[0x41]), &[b"kicad_sym".to_vec()])
    }
    fn get_library_file_desc(&self) -> Result<IoFileDesc, IoError> {
        Ok(IoFileDesc::empty())
    }
    fn is_pcb_io(&self) -> bool {
        true
    }
    fn supports_configuration_dialog(&self) -> bool {
        true
    }
    fn set_reporter(&mut self, _reporter: Option<ReporterHandle>) {
        self.base.reporter = Some(ReporterHandle(99));
    }
    fn report(&self, _text: &WxString, _severity: Severity) -> Result<(), IoError> {
        Ok(())
    }
}

fn plain(name: &[i32]) -> Plain {
    Plain {
        base: IoBaseState::new(&text(name)).unwrap_or_else(|_| IoBaseState {
            name: WxString::new(),
            reporter: None,
            progress_reporter: None,
        }),
        desc: IoFileDesc::empty(),
    }
}

#[test]
fn file_desc_defaults_and_bool() {
    let empty = IoFileDesc::empty();
    assert_eq!(empty, IoFileDesc::default());
    assert!(empty.description.is_empty() && empty.file_extensions.is_empty());
    assert!(empty.extensions_in_dir.is_empty());
    assert!(empty.is_file && empty.can_read && empty.can_write);
    assert!(!empty.as_bool());

    let exts = vec![b"sch".to_vec(), vec![0, 0xFF]];
    let two = IoFileDesc::new(&text(&[0]), &exts);
    assert_eq!(
        two.as_ref()
            .map(|d| (d.as_bool(), d.is_file, d.can_read, d.can_write)),
        Ok((true, true, true, true))
    );
    assert_eq!(
        two.as_ref().map(|d| d.file_extensions.clone()),
        Ok(exts.clone())
    );

    let in_dir = [b"kicad_mod".to_vec()];
    let full = IoFileDesc::with_options(
        &WxString::new(),
        &[],
        FileDescOptions {
            extensions_in_dir: &in_dir,
            is_file: false,
            can_read: true,
            can_write: false,
        },
    );
    let full = full.unwrap_or_default();
    assert!(!full.as_bool());
    assert_eq!(full.extensions_in_dir, in_dir.to_vec());
    assert!(!full.is_file && full.can_read && !full.can_write);
    assert_eq!(full.try_clone(), Ok(full.try_clone().unwrap_or_default()));
}

#[test]
fn base_constructor_and_setters() {
    let mut io = plain(&[0x4B, -1, 0x10FFFF + 1]);
    assert_eq!(io.get_name().units(), &[0x4B, -1, 0x110000]);
    assert_eq!(io.io_base().reporter, None);
    assert_eq!(io.io_base().progress_reporter, None);
    io.set_reporter(Some(ReporterHandle(3)));
    io.set_progress_reporter(Some(ProgressReporterHandle(1)));
    assert_eq!(io.io_base().reporter, Some(ReporterHandle(3)));
    io.set_reporter(None);
    assert_eq!(io.io_base().reporter, None);
    assert_eq!(
        io.io_base().progress_reporter,
        Some(ProgressReporterHandle(1))
    );
    io.cancel_load();
    io.resume_load();
    io.leak_cache_at_exit();
    io.stop_background_refresh();
    assert!(!io.is_pcb_io() && !io.uses_other_libraries());
    assert!(!io.supports_configuration_dialog());
    assert!(io
        .create_configuration_dialog(Some(WindowHandle(0)), &WxString::new())
        .is_none());
    assert_eq!(io.get_library_file_desc(), Ok(IoFileDesc::empty()));
}

#[test]
fn defaults_dispatch_through_the_object() {
    let mut boxed: Vec<Box<dyn IoBase>> = vec![
        Box::new(plain(&[])),
        Box::new(Overriding {
            base: IoBaseState::new(&WxString::new()).unwrap_or_else(|_| IoBaseState {
                name: WxString::new(),
                reporter: None,
                progress_reporter: None,
            }),
            reports: Vec::new(),
        }),
    ];
    let answers: Vec<_> = boxed
        .iter_mut()
        .map(|io| {
            io.set_reporter(Some(ReporterHandle(1)));
            (
                io.is_pcb_io(),
                io.supports_configuration_dialog(),
                io.io_base().reporter,
                io.get_library_file_desc().map(|d| d.as_bool()),
                io.report_default_severity(&WxString::new()),
            )
        })
        .collect();
    assert_eq!(
        answers,
        vec![
            (
                false,
                false,
                Some(ReporterHandle(1)),
                Ok(false),
                Err(IoError::Unported {
                    upstream: REPORT_UPSTREAM,
                    unit: IO_BASE_CPP_UNIT
                })
            ),
            (true, true, Some(ReporterHandle(99)), Ok(false), Ok(())),
        ]
    );
    let overriding = Overriding {
        base: IoBaseState::new(&WxString::new()).unwrap_or_else(|_| IoBaseState {
            name: WxString::new(),
            reporter: None,
            progress_reporter: None,
        }),
        reports: vec![Severity::UNDEFINED],
    };
    assert_eq!(overriding.reports, vec![Severity(1)]);
}

#[test]
fn out_of_line_members_defer_to_io_base_cpp() {
    let mut io = plain(&[0x41]);
    let path = text(&[0x2F]);
    let mut properties = LibraryProperties::new();
    let unported = |upstream| {
        Err::<(), _>(IoError::Unported {
            upstream,
            unit: IO_BASE_CPP_UNIT,
        })
    };
    assert_eq!(
        io.can_read_library(&path).map(|_| ()),
        unported(CAN_READ_LIBRARY_UPSTREAM)
    );
    assert_eq!(
        io.create_library(&path, None),
        unported(CREATE_LIBRARY_UPSTREAM)
    );
    assert_eq!(
        io.delete_library(&path, Some(&properties)).map(|_| ()),
        unported(DELETE_LIBRARY_UPSTREAM)
    );
    assert_eq!(
        io.is_library_writable(&path).map(|_| ()),
        unported(IS_LIBRARY_WRITABLE_UPSTREAM)
    );
    assert_eq!(
        io.get_library_options(Some(&mut properties)),
        unported(GET_LIBRARY_OPTIONS_UPSTREAM)
    );
    assert_eq!(io.report(&path, Severity::ERROR), unported(REPORT_UPSTREAM));
    assert_eq!(
        io.advance_progress_phase(),
        unported(ADVANCE_PROGRESS_PHASE_UPSTREAM)
    );
    assert_eq!(
        IoFileDesc::empty().file_filter().map(|_| ()),
        unported(FILE_FILTER_UPSTREAM)
    );
}

#[test]
fn severity_enumerators() {
    let all = [
        Severity::UNDEFINED,
        Severity::INFO,
        Severity::EXCLUSION,
        Severity::ACTION,
        Severity::WARNING,
        Severity::ERROR,
        Severity::IGNORE,
        Severity::DEBUG,
    ];
    let values: Vec<u8> = all.iter().map(|s| s.0).collect();
    assert_eq!(values, vec![1, 2, 4, 8, 16, 32, 64, 128]);
}
