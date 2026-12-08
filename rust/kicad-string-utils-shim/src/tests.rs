// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use s::host::{Format, Host, Match, Regex};
fn w(text: &str) -> Result<WxString> {
    WxString::from_units(&text.chars().map(|c| c as i32).collect::<Vec<_>>())
        .map_err(|_| Error::Alloc)
}
#[test]
fn escapes_preserve_context_and_reached_recursion_bound() -> Result<()> {
    assert_eq!(
        e::escape_string(&w("a/\n\\\"b")?, e::EscapeContext(0))?.units(),
        w("a{slash}\\\"b")?.units()
    );
    assert_eq!(
        e::escape_string(&w("\n\u{e9}")?, e::EscapeContext(5))?.units(),
        w("\n\\u00E9")?.units()
    );
    assert_eq!(
        e::unescape_string(&w("${slash} {a{slash}b}")?)?.units(),
        w("${slash} {a/b}")?.units()
    );
    assert!(matches!(
        e::unescape_string(&w(&"{".repeat(260))?),
        Err(Error::Limit("unescape recursion limit"))
    ));
    assert_eq!(e::escaped_utf8(&w("x\r\ny")?)?, b"\"x\r\ny\"");
    Ok(())
}
#[test]
fn numeric_false_status_retains_source_mutations_and_unsigned_wrap() -> Result<()> {
    let mut host = c_host::CHost::default();
    let mut value = 17.0;
    assert!(!n::apply_modifier(&mut value, &w(" m")?, &mut host)?);
    assert_eq!(value, 17.0);
    let mut x = w(" 1.2,3.4 ")?;
    assert!(!n::convert_separators(&mut x, &mut host)?);
    assert_eq!(x.units(), w("1.2,3.4")?.units());
    let mut x = w("1200")?;
    n::strip_trailing_zeros(&mut x, 0, &mut host)?;
    assert_eq!(x.units(), w("12")?.units());
    assert_eq!(
        t::str_num_cmp(&w("a0")?, &w("a2147483600")?, false, &mut host),
        Err(Error::Undefined("numeric comparison overflow"))
    );
    assert_eq!(
        t::str_num_cmp(&w("a0")?, &w("b9999999999999")?, false, &mut host)?,
        -1
    );
    Ok(())
}
#[test]
fn overlapping_delimiters_and_pointer_offsets_observe_one_allocation() -> Result<()> {
    let mut buffer = b"\"abc\"\0........".to_vec();
    let consumed = e::read_delimited_in_buffer(&mut buffer, 0, 1, 5)?;
    assert!(consumed > 0);
    assert_eq!(buffer.get(1), Some(&97));
    assert_eq!(
        t::str_purge(Some(&mut [0]), 0),
        Err(Error::Undefined("purge before allocation"))
    );
    let mut empty_after_prefix = [88, 0];
    assert_eq!(t::str_purge(Some(&mut empty_after_prefix), 1)?, Some(1));
    let mut buffer = b"  abc \t\0tail".to_vec();
    assert_eq!(t::str_purge(Some(&mut buffer), 0)?, Some(2));
    assert_eq!(&buffer[..8], b"  abc\0\0\0");
    Ok(())
}
#[test]
fn get_line_keeps_comment_counts_file_position_and_eof() -> Result<()> {
    let mut r = Reader {
        data: b"#x\n\nabc\n#z".to_vec(),
        position: 0,
        buffer: vec![0xcc; 8],
    };
    let mut line = 9;
    let base = r.buffer.as_ptr();
    let result =
        t::get_line(&mut r, 8, Some(&mut line))?.ok_or(Error::Undefined("missing line"))?;
    assert_eq!(result.as_ptr(), base);
    assert_eq!(&result[..5], b"abc\0\0");
    assert_eq!(line, 12);
    assert_eq!(r.position, 8);
    assert!(t::get_line(&mut r, 8, Some(&mut line))?.is_none());
    assert_eq!(line, 13);
    assert_eq!(r.position, 10);
    assert!(matches!(
        t::get_line(&mut r, 1, None),
        Err(Error::Limit("non-advancing fgets size"))
    ));
    Ok(())
}

struct Recording {
    inner: c_host::CHost,
    calls: Vec<String>,
    windows: bool,
}
macro_rules! forward {
    ($name:ident($($arg:ident:$ty:ty),*)->$out:ty)=>{
        fn $name(&mut self,$($arg:$ty),*)->Result<$out>{self.inner.$name($($arg),*)}
    };
}
impl Host for Recording {
    forward!(current_decode_null()->WxString);
    fn windows(&self) -> bool {
        self.windows
    }
    forward!(decimal_separator()->i32);
    forward!(upper(c: u32) -> u32);
    forward!(lower(c: u32) -> u32);
    forward!(digit(c: u32) -> bool);
    forward!(alpha(c: u32) -> bool);
    forward!(space(c: u32) -> bool);
    forward!(narrow_char(c: u32) -> i8);
    forward!(cmp_no_case(a: &WxString, b: &WxString) -> i32);
    forward!(forbidden_filename_chars()->WxString);
    fn unicode_extender(&mut self, c: u32) -> Result<bool> {
        self.calls.push(format!("extend:{c:x}"));
        Ok(c == 0x94d || c == 0x301)
    }
    fn unicode_virama(&mut self, c: u32) -> Result<bool> {
        self.calls.push(format!("virama:{c:x}"));
        Ok(c == 0x94d)
    }
    forward!(current_decode(bytes: &[u8]) -> WxString);
    forward!(regex_match(kind: Regex, text: &WxString) -> Option<Match>);
    forward!(regex_replace_all(kind: Regex, text: &WxString, replacement: &WxString) -> WxString);
    forward!(to_c_ulong(text: &WxString, radix: u32) -> u64);
    forward!(to_long(text: &WxString) -> i64);
    forward!(to_c_double(text: &WxString, value: &mut f64) -> bool);
    forward!(format(kind: Format, value: f64) -> WxString);
    fn check_uri_prefix(&mut self, _valid: bool) -> Result<()> {
        self.calls.push("assert".into());
        Ok(())
    }
    forward!(has_uri_scheme(text: &WxString) -> bool);
    fn resolve_uri_vars(&mut self, _path: &WxString, _project: usize) -> Result<WxString> {
        self.calls.push("resolve".into());
        w("sub\\file")
    }
    fn filename_absolute(&mut self, path: &WxString) -> Result<bool> {
        self.calls.push("absolute".into());
        Ok(path.units().get(1) == Some(&58))
    }
    fn project_path(&mut self, _project: usize) -> Result<WxString> {
        self.calls.push("project_path".into());
        w("C:\\project")
    }
    fn make_absolute(&mut self, _path: &WxString, base: Option<&WxString>) -> Result<WxString> {
        self.calls.push(
            if base.is_some() {
                "make_project"
            } else {
                "make_current"
            }
            .into(),
        );
        w("C:\\root")
    }
    fn file_exists(&mut self, _path: &WxString) -> Result<bool> {
        self.calls.push("file_exists".into());
        Ok(true)
    }
    fn dir_exists(&mut self, _path: &WxString) -> Result<bool> {
        self.calls.push("dir_exists".into());
        Ok(true)
    }
    fn now(&mut self) -> Result<u64> {
        self.calls.push("now".into());
        Ok(73)
    }
    fn format_iso_combined(&mut self, instant: u64, separator: i32) -> Result<WxString> {
        self.calls.push(format!("iso:{instant}:{separator}"));
        w("host supplied timestamp")
    }
}
fn recording(windows: bool) -> Recording {
    Recording {
        inner: c_host::CHost::default(),
        calls: vec![],
        windows,
    }
}
#[test]
fn grapheme_continuation_retains_virama_through_marks() -> Result<()> {
    let mut host = recording(false);
    let src = WxString::from_units(&[0x915, 0x94d, 0x301, 0x937, 0xfe0f, 65])
        .map_err(|_| Error::Alloc)?;
    let clusters = t::grapheme_clusters(&src, &mut host)?;
    assert_eq!(clusters.len(), 2);
    assert_eq!(clusters[0].units(), &src.units()[..5]);
    assert_eq!(
        host.calls,
        vec![
            "extend:94d",
            "virama:94d",
            "extend:301",
            "virama:301",
            "extend:937",
            "virama:937",
            "virama:fe0f",
            "extend:41"
        ]
    );
    Ok(())
}
#[test]
fn windows_project_and_clock_body_continue_after_real_host_boundaries() -> Result<()> {
    let mut host = recording(true);
    assert_eq!(
        u::path_to_file_uri(&w("/root")?, None, &mut host)?.units(),
        w("file:///C:/root")?.units()
    );
    assert_eq!(
        host.calls,
        vec!["absolute", "absolute", "make_current", "file_exists"]
    );
    host.calls.clear();
    assert_eq!(
        u::path_to_file_uri(&w("./file")?, Some(1), &mut host)?.units(),
        w("file://./file")?.units()
    );
    assert_eq!(
        host.calls,
        vec![
            "resolve",
            "absolute",
            "project_path",
            "project_path",
            "make_project",
            "absolute",
            "file_exists"
        ]
    );
    host.calls.clear();
    assert_eq!(
        t::current_iso_datetime(&mut host)?.units(),
        w("host supplied timestamp")?.units()
    );
    assert_eq!(host.calls, vec!["now", "iso:73:84"]);
    Ok(())
}
