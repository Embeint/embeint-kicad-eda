// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::vec::Vec;

use kicad_map_helpers::wx_string::WxString;
use kicad_math::vector::Vector2D;

use crate::logging::{LogHost, LogRecordInfoHandle, LogTargetHandle, WxLogTraceOnly};
use crate::page_info::*;
use crate::printout::PrintoutSettings;
use crate::{double_to_int, Error, Result, PAGE_INFO_CPP_UNIT};

fn page(width: f64, height: f64) -> PageInfo {
    PageInfo::from_members(PageInfoMembers {
        page_type: PageSizeType::A3,
        size: Vector2D::new(width, height),
        portrait: false,
        paper_id: WxPaperSize::NONE,
        description: WxString::default(),
    })
}

#[test]
fn conversion_domain() {
    assert_eq!(double_to_int(2_147_483_647.9), Ok(i32::MAX));
    assert_eq!(double_to_int(-2_147_483_648.9), Ok(i32::MIN));
    assert!(double_to_int(2_147_483_648.0).is_err());
    assert!(double_to_int(-2_147_483_649.0).is_err());
    assert!(double_to_int(f64::NAN).is_err());
    assert_eq!(double_to_int(-0.9), Ok(0));
}

#[test]
fn constants() {
    assert_eq!(MAX_PAGE_SIZE_PCBNEW_MM, 1219.2);
    assert_eq!(MAX_PAGE_SIZE_EESCHEMA_MM, 3048.0);
    assert_eq!(WxPaperSize::from_underlying(128), None);
    assert_eq!(
        WxPaperSize::from_underlying(127).map(WxPaperSize::underlying),
        Some(127)
    );
}

#[test]
fn page_accessors() {
    let p = page(16535.0, 11693.0);
    assert!(p.is_default());
    assert_eq!(p.get_wx_orientation(), WxPrintOrientation::Landscape);
    assert_eq!(p.get_width_iu(10.0), Ok(165_350));
    assert_eq!(p.clone_size_iu(), Ok(Vector2D::new(165_350.0, 116_930.0)));
    assert_eq!(
        PageInfo::new(PageSizeType::A4, true),
        Err(Error::Unported {
            upstream: "PAGE_INFO::PAGE_INFO(PAGE_SIZE_TYPE, bool)",
            unit: PAGE_INFO_CPP_UNIT
        })
    );
}

trait SizeIu {
    fn clone_size_iu(&self) -> Result<Vector2D>;
}
impl SizeIu for PageInfo {
    fn clone_size_iu(&self) -> Result<Vector2D> {
        self.get_size_iu(10.0)
    }
}

#[test]
fn printout_defaults() {
    let p = page(1.0, 2.0);
    let s = PrintoutSettings::new(&p);
    assert_eq!(s.scale, 1.0);
    assert!(!s.print_border_and_title_block());
    assert!(core::ptr::eq(s.page_info, &p));
}

struct Host(Vec<u64>);
impl LogHost for Host {
    fn log_interposer_temp_construct(&mut self) -> Result<LogTargetHandle> {
        Ok(LogTargetHandle(9))
    }
    fn log_interposer_temp_do_log_record(
        &mut self,
        _this: LogTargetHandle,
        level: u64,
        _msg: &WxString,
        _info: LogRecordInfoHandle,
    ) -> Result<()> {
        self.0.push(level);
        Ok(())
    }
}

#[test]
fn trace_only() {
    let mut host = Host(Vec::new());
    let logger = WxLogTraceOnly::new(&mut host);
    let logger = match logger {
        Ok(l) => l,
        Err(e) => return assert_eq!(Some(e), None),
    };
    for level in [0, 6, 7, 8, 7, u64::MAX] {
        let _ = logger.do_log_record(
            &mut host,
            level,
            &WxString::default(),
            LogRecordInfoHandle(0),
        );
    }
    assert_eq!(host.0, [7, 7]);
}
